<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  button: string;
  pressed?: boolean;
}>();

interface IconSpec {
  label: string;
  glyph?: string;
}

const SPECS: Record<string, IconSpec> = {
  Up: { label: "Up", glyph: "▲" },
  Down: { label: "Down", glyph: "▼" },
  Left: { label: "Left", glyph: "◀" },
  Right: { label: "Right", glyph: "▶" },
  Triangle: { label: "Triangle", glyph: "△" },
  Square: { label: "Square", glyph: "□" },
  Circle: { label: "Circle", glyph: "○" },
  X: { label: "X", glyph: "✕" },
  A: { label: "A" },
  B: { label: "B" },
  Y: { label: "Y" },
  Z: { label: "Z" },
  LeftShift1: { label: "L Shift 1" },
  LeftShift2: { label: "L Shift 2" },
  LeftCampagnolo: { label: "L Campy" },
  LeftBrake: { label: "L Brake" },
  RightShift1: { label: "R Shift 1" },
  RightShift2: { label: "R Shift 2" },
  RightCampagnolo: { label: "R Campy" },
  RightBrake: { label: "R Brake" },
};

const spec = computed<IconSpec>(
  () => SPECS[props.button] ?? { label: props.button },
);
</script>

<template>
  <span
    class="inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 font-medium tabular-nums transition-all duration-200"
    :class="
      pressed
        ? 'border-blue-500 bg-blue-500 text-white shadow-[0_0_0_3px_rgba(59,130,246,0.25)] scale-[1.02]'
        : 'border-neutral-300 bg-white text-neutral-700 dark:border-neutral-600 dark:bg-neutral-800 dark:text-neutral-300'
    "
  >
    <span v-if="spec.glyph" class="text-[0.7rem] leading-none">{{
      spec.glyph
    }}</span>
    <span>{{ spec.label }}</span>
  </span>
</template>
