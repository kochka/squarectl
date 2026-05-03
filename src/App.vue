<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import StatusCard from "./components/StatusCard.vue";
import ProfileSelector from "./components/ProfileSelector.vue";
import EventLog from "./components/EventLog.vue";
import type {
  BleSnapshot,
  BleStatus,
  ButtonEvent,
  LogEntry,
  ProfileSummary,
} from "./types";

const profiles = ref<ProfileSummary[]>([]);
const activeProfile = ref<string>("");
const status = ref<BleStatus>("disconnected");
const countdown = ref<number | null>(null);
const log = ref<LogEntry[]>([]);
const errorMsg = ref<string>("");

const MAX_LOG_ENTRIES = 200;
let logSeq = 0;
const unlisteners: UnlistenFn[] = [];

function nowLabel() {
  return new Date().toLocaleTimeString();
}

function pushSystem(message: string) {
  log.value.unshift({
    kind: "system",
    id: ++logSeq,
    time: nowLabel(),
    message,
  });
  trimLog();
}

function pushPress(button: string, key: string | null) {
  log.value.unshift({
    kind: "button",
    id: ++logSeq,
    time: nowLabel(),
    button,
    key,
    pressedAt: performance.now(),
    releasedAt: null,
  });
  trimLog();
}

function markRelease() {
  // The daemon only emits Release once everything is let go, so any
  // outstanding button entries (chord partners) are released together.
  const t = performance.now();
  for (const entry of log.value) {
    if (entry.kind === "button" && entry.releasedAt === null) {
      entry.releasedAt = t;
    }
  }
}

function trimLog() {
  if (log.value.length > MAX_LOG_ENTRIES) {
    log.value.length = MAX_LOG_ENTRIES;
  }
}

async function refreshProfiles() {
  try {
    const [list, active] = await Promise.all([
      invoke<ProfileSummary[]>("list_profiles"),
      invoke<string | null>("get_active_profile"),
    ]);
    profiles.value = list;
    if (active && list.some((p) => p.id === active)) {
      activeProfile.value = active;
    } else if (list.length > 0) {
      activeProfile.value = list[0].id;
    } else {
      activeProfile.value = "";
    }
  } catch (e) {
    errorMsg.value = `Failed to load profiles: ${e}`;
  }
}

async function onProfileChange(id: string) {
  try {
    await invoke<void>("set_active_profile", { id });
    activeProfile.value = id;
    const display = profiles.value.find((p) => p.id === id)?.name ?? id;
    pushSystem(`Active profile → ${display}`);
    errorMsg.value = "";
  } catch (e) {
    errorMsg.value = `Failed to set active profile: ${e}`;
  }
}

onMounted(async () => {
  unlisteners.push(
    await listen<BleStatus>("ble-status", (event) => {
      status.value = event.payload;
      if (event.payload !== "disconnected") {
        countdown.value = null;
      }
      pushSystem(`BLE: ${event.payload}`);
    }),
  );

  unlisteners.push(
    await listen<number>("ble-countdown", (event) => {
      countdown.value = event.payload;
    }),
  );

  unlisteners.push(
    await listen<ButtonEvent>("ble-button", (event) => {
      const p = event.payload;
      if (p.type === "release") {
        markRelease();
      } else {
        pushPress(p.button, p.key);
      }
    }),
  );

  unlisteners.push(
    await listen("profiles-changed", () => {
      refreshProfiles();
      pushSystem("Profiles reloaded from disk");
    }),
  );

  // Seed initial state from the daemon — listeners might have been
  // registered after the first emit otherwise.
  const snapshot = await invoke<BleSnapshot>("get_ble_status");
  status.value = snapshot.status;
  countdown.value = snapshot.countdown;

  await refreshProfiles();
});

onUnmounted(() => {
  for (const fn of unlisteners) fn();
});
</script>

<template>
  <main
    class="flex h-screen flex-col bg-neutral-50 text-neutral-900 dark:bg-neutral-900 dark:text-neutral-100"
  >
    <div class="mx-auto flex h-full w-full max-w-3xl flex-col gap-4 px-6 py-6">
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-[1fr_minmax(0,16rem)]">
        <StatusCard :status="status" :countdown="countdown" />
        <ProfileSelector
          :profiles="profiles"
          :model-value="activeProfile"
          @update:model-value="onProfileChange"
          @error="(msg) => (errorMsg = msg)"
        />
      </div>

      <p
        v-if="errorMsg"
        class="rounded-md border border-red-300 bg-red-50 px-3 py-2 text-sm text-red-700 dark:border-red-800 dark:bg-red-950 dark:text-red-300"
      >
        {{ errorMsg }}
      </p>

      <EventLog :entries="log" @clear="log = []" />
    </div>
  </main>
</template>
