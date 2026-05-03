<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";
import type { ProfileSummary } from "../types";

const props = defineProps<{
  profiles: ProfileSummary[];
  modelValue: string;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
  (e: "error", message: string): void;
}>();

const opening = ref(false);

function onChange(event: Event) {
  emit("update:modelValue", (event.target as HTMLSelectElement).value);
}

async function openInEditor() {
  if (!props.modelValue || opening.value) return;
  opening.value = true;
  try {
    await invoke<void>("open_profile_file", { id: props.modelValue });
  } catch (e) {
    emit("error", `Failed to open profile file: ${e}`);
  } finally {
    opening.value = false;
  }
}
</script>

<template>
  <div
    class="flex h-full flex-col rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
  >
    <p
      class="text-xs font-medium uppercase tracking-wider text-neutral-500 dark:text-neutral-400"
    >
      Active profile
    </p>
    <div class="mt-2 flex flex-1 items-center gap-2">
      <select
        :value="modelValue"
        @change="onChange"
        :disabled="profiles.length === 0"
        class="min-w-0 flex-1 rounded-md border border-neutral-300 bg-white px-3 py-2 text-base font-semibold shadow-sm focus:border-blue-500 focus:outline-none focus:ring-1 focus:ring-blue-500 disabled:opacity-50 dark:border-neutral-700 dark:bg-neutral-800"
      >
        <option v-if="profiles.length === 0" value="">(no profiles)</option>
        <option v-for="p in profiles" :key="p.id" :value="p.id">
          {{ p.name }}
        </option>
      </select>
      <button
        type="button"
        @click="openInEditor"
        :disabled="!modelValue || opening"
        title="Open profile file in default editor"
        aria-label="Open profile file in default editor"
        class="flex h-10 w-10 shrink-0 items-center justify-center rounded-md border border-neutral-300 bg-white text-neutral-600 shadow-sm transition-colors hover:bg-neutral-50 hover:text-neutral-900 focus:border-blue-500 focus:outline-none focus:ring-1 focus:ring-blue-500 disabled:opacity-40 disabled:hover:bg-white disabled:hover:text-neutral-600 dark:border-neutral-700 dark:bg-neutral-800 dark:text-neutral-300 dark:hover:bg-neutral-700 dark:hover:text-white dark:disabled:hover:bg-neutral-800 dark:disabled:hover:text-neutral-300"
      >
        <svg
          class="h-5 w-5"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M12 20h9" />
          <path d="M16.5 3.5a2.121 2.121 0 1 1 3 3L7 19l-4 1 1-4Z" />
        </svg>
      </button>
    </div>
  </div>
</template>
