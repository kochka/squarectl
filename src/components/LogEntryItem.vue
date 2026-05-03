<script setup lang="ts">
import { computed } from "vue";
import ButtonChip from "./ButtonChip.vue";
import type { LogEntry } from "../types";

const props = defineProps<{ entry: LogEntry }>();

const duration = computed(() => {
  if (props.entry.kind !== "button" || props.entry.releasedAt === null) {
    return null;
  }
  return Math.round(props.entry.releasedAt - props.entry.pressedAt);
});

const isHeld = computed(
  () => props.entry.kind === "button" && props.entry.releasedAt === null,
);
</script>

<template>
  <div
    class="flex items-center gap-3 px-3 py-2 text-sm"
    :class="isHeld ? 'bg-blue-50/60 dark:bg-blue-950/20' : ''"
  >
    <span
      class="w-20 shrink-0 font-mono text-[11px] text-neutral-400 dark:text-neutral-500"
    >
      {{ entry.time }}
    </span>

    <template v-if="entry.kind === 'button'">
      <ButtonChip :button="entry.button" :pressed="isHeld" />
      <span class="text-neutral-400 dark:text-neutral-600">→</span>
      <span v-if="entry.key" class="font-mono text-neutral-700 dark:text-neutral-300">
        {{ entry.key }}
      </span>
      <span v-else class="italic text-neutral-400 dark:text-neutral-600">
        (unmapped)
      </span>
      <span
        v-if="duration !== null"
        class="ml-auto font-mono text-[11px] text-neutral-400 dark:text-neutral-500"
      >
        {{ duration }}ms
      </span>
      <span
        v-else
        class="ml-auto inline-flex items-center gap-1 text-[11px] font-medium text-blue-600 dark:text-blue-400"
      >
        <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-blue-500" />
        held
      </span>
    </template>

    <template v-else>
      <span
        class="inline-flex h-1.5 w-1.5 shrink-0 rounded-full bg-neutral-300 dark:bg-neutral-600"
      />
      <span class="text-neutral-600 dark:text-neutral-400">{{ entry.message }}</span>
    </template>
  </div>
</template>
