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

type KeyDisplay =
  | { type: "key"; text: string }
  | { type: "scroll"; arrow: string; label: string };

const SCROLL_ARROWS: Record<string, { arrow: string; label: string }> = {
  scroll_up: { arrow: "↑", label: "scroll up" },
  scroll_down: { arrow: "↓", label: "scroll down" },
  scroll_left: { arrow: "←", label: "scroll left" },
  scroll_right: { arrow: "→", label: "scroll right" },
};

const keyDisplay = computed<KeyDisplay | null>(() => {
  if (props.entry.kind !== "button" || !props.entry.key) return null;
  const k = props.entry.key;
  if (k in SCROLL_ARROWS) return { type: "scroll", ...SCROLL_ARROWS[k] };
  return { type: "key", text: k };
});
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

      <span
        v-if="keyDisplay?.type === 'key'"
        class="font-mono text-neutral-700 dark:text-neutral-300"
      >
        {{ keyDisplay.text }}
      </span>

      <span
        v-else-if="keyDisplay?.type === 'scroll'"
        class="inline-flex items-center gap-1.5 rounded-md border border-violet-300 bg-violet-50 px-2 py-0.5 text-xs font-medium text-violet-700 dark:border-violet-800 dark:bg-violet-950/40 dark:text-violet-300"
        :title="keyDisplay.label"
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 16 16"
          class="h-3.5 w-3.5"
          fill="none"
          stroke="currentColor"
          stroke-width="1.25"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <rect x="4" y="2" width="8" height="12" rx="4" />
          <line x1="8" y1="2" x2="8" y2="7" />
        </svg>
        <span class="font-mono text-sm leading-none">{{ keyDisplay.arrow }}</span>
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
