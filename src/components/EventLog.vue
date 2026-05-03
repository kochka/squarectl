<script setup lang="ts">
import LogEntryItem from "./LogEntryItem.vue";
import type { LogEntry } from "../types";

defineProps<{ entries: LogEntry[] }>();
defineEmits<{ clear: [] }>();
</script>

<template>
  <section
    class="flex min-h-0 flex-1 flex-col rounded-xl border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-neutral-900"
  >
    <header
      class="flex items-center justify-between border-b border-neutral-200 px-4 py-2.5 dark:border-neutral-800"
    >
      <h2 class="text-xs font-medium uppercase tracking-wider text-neutral-500 dark:text-neutral-400">
        Activity
      </h2>
      <div class="flex items-center gap-3">
        <span class="text-[11px] text-neutral-400 dark:text-neutral-500">
          {{ entries.length }} {{ entries.length === 1 ? "event" : "events" }}
        </span>
        <button
          type="button"
          :disabled="entries.length === 0"
          class="rounded-md border border-neutral-200 bg-white px-2 py-0.5 text-[11px] font-medium text-neutral-600 transition-colors hover:border-neutral-300 hover:bg-neutral-50 disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-white dark:border-neutral-700 dark:bg-neutral-800 dark:text-neutral-300 dark:hover:border-neutral-600 dark:hover:bg-neutral-700 dark:disabled:hover:bg-neutral-800"
          @click="$emit('clear')"
        >
          Clear
        </button>
      </div>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto">
      <p
        v-if="entries.length === 0"
        class="px-4 py-8 text-center text-sm text-neutral-400 dark:text-neutral-500"
      >
        Waiting for events…
      </p>
      <ul v-else class="divide-y divide-neutral-100 dark:divide-neutral-800">
        <li v-for="entry in entries" :key="entry.id">
          <LogEntryItem :entry="entry" />
        </li>
      </ul>
    </div>
  </section>
</template>
