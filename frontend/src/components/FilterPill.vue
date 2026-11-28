<script setup lang="ts">
defineProps<{
  label: string;
  active?: boolean;
}>();

defineEmits<{
  click: [];
}>();
</script>

<template>
  <button
    type="button"
    :aria-pressed="active"
    class="inline-flex h-13 shrink-0 items-center justify-center rounded-full border-4 bg-surface-800 px-5 text-lg xl:text-xl font-semibold leading-none text-surface-50 transition-all duration-150 cursor-pointer"
    :class="
      active
        ? 'border-violet-800 violet-glow'
        : 'border-transparent hover:border-violet-800/45'
    "
    @click="$emit('click')"
  >
    <span class="whitespace-nowrap">{{ label }}</span>
  </button>
</template>
