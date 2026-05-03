<script setup lang="ts">
import { computed } from "vue";

type BleStatus = "scanning" | "connected" | "disconnected";

const props = defineProps<{
  status: BleStatus;
  countdown: number | null;
}>();

const label = computed(() => {
  switch (props.status) {
    case "scanning":
      return "Scanning";
    case "connected":
      return "Connected";
    case "disconnected":
      return props.countdown !== null
        ? `Reconnecting in ${props.countdown}s`
        : "Disconnected";
  }
});

const sublabel = computed(() => {
  switch (props.status) {
    case "scanning":
      return "Looking for an Elite SQUARE controller…";
    case "connected":
      return "Bridge active — keystrokes are being forwarded.";
    case "disconnected":
      return props.countdown !== null
        ? "Lost the link. Will retry shortly."
        : "Not connected to a controller.";
  }
});

const tone = computed(() => {
  switch (props.status) {
    case "connected":
      return {
        ring: "ring-emerald-200 dark:ring-emerald-900/60",
        bg: "bg-emerald-50 dark:bg-emerald-950/40",
        dot: "bg-emerald-500",
        pulse: "bg-emerald-500/40",
        text: "text-emerald-700 dark:text-emerald-300",
        border: "border-emerald-200 dark:border-emerald-900/60",
      };
    case "scanning":
      return {
        ring: "ring-blue-200 dark:ring-blue-900/60",
        bg: "bg-blue-50 dark:bg-blue-950/40",
        dot: "bg-blue-500",
        pulse: "bg-blue-500/40",
        text: "text-blue-700 dark:text-blue-300",
        border: "border-blue-200 dark:border-blue-900/60",
      };
    case "disconnected":
      return props.countdown !== null
        ? {
            ring: "ring-amber-200 dark:ring-amber-900/60",
            bg: "bg-amber-50 dark:bg-amber-950/40",
            dot: "bg-amber-500",
            pulse: "bg-amber-500/40",
            text: "text-amber-700 dark:text-amber-300",
            border: "border-amber-200 dark:border-amber-900/60",
          }
        : {
            ring: "ring-neutral-200 dark:ring-neutral-800",
            bg: "bg-neutral-50 dark:bg-neutral-900",
            dot: "bg-neutral-400",
            pulse: "bg-neutral-400/30",
            text: "text-neutral-600 dark:text-neutral-400",
            border: "border-neutral-200 dark:border-neutral-800",
          };
  }
});

const isLive = computed(
  () =>
    props.status === "scanning" ||
    (props.status === "disconnected" && props.countdown !== null),
);
</script>

<template>
  <div
    class="flex h-full items-center gap-4 rounded-xl border p-4 transition-colors"
    :class="[tone.bg, tone.border]"
  >
    <div class="relative flex h-12 w-12 shrink-0 items-center justify-center">
      <span
        v-if="isLive"
        class="absolute inset-0 animate-ping rounded-full"
        :class="tone.pulse"
      />
      <span
        class="relative flex h-12 w-12 items-center justify-center rounded-full ring-4"
        :class="[tone.ring, tone.bg]"
      >
        <svg
          v-if="status === 'connected'"
          class="h-6 w-6 text-emerald-500"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="3"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 13l4 4L19 7" />
        </svg>
        <span v-else class="h-4 w-4 rounded-full" :class="tone.dot" />
      </span>
    </div>
    <div class="min-w-0 flex-1">
      <p
        class="text-xs font-medium uppercase tracking-wider opacity-70"
        :class="tone.text"
      >
        Bluetooth
      </p>
      <p class="text-lg font-semibold leading-tight" :class="tone.text">
        {{ label }}
      </p>
      <p
        class="mt-0.5 truncate text-xs text-neutral-500 dark:text-neutral-400"
      >
        {{ sublabel }}
      </p>
    </div>
  </div>
</template>
