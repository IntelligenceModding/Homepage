<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue';

export interface SelectOption {
  value: string;
  label: string;
  avatar?: string;
}

const props = withDefaults(
  defineProps<{
    modelValue: string;
    options: SelectOption[];
    placeholder?: string;
    ariaLabel?: string;
    variant?: 'default' | 'compact' | 'pill';
    disabled?: boolean;
  }>(),
  {
    placeholder: 'Select...',
    ariaLabel: undefined,
    variant: 'default',
    disabled: false,
  },
);

const emit = defineEmits<{
  'update:modelValue': [value: string];
}>();

const triggerRef = ref<HTMLButtonElement | null>(null);
const menuRef = ref<HTMLDivElement | null>(null);
const isOpen = ref(false);
const highlightedIndex = ref(-1);
const menuStyle = ref<Record<string, string>>({});

const selectedOption = computed(
  () => props.options.find((opt) => opt.value === props.modelValue) ?? null,
);

const triggerClasses = computed(() => {
  if (props.variant === 'pill') {
    return [
      'inline-flex items-center justify-between gap-2 rounded-l-full bg-transparent py-1.5 pr-2.5 pl-3.5 text-xs font-semibold text-surface-200 transition-colors hover:text-surface-50 focus-visible:outline-none disabled:opacity-50 cursor-pointer',
      isOpen.value ? 'text-surface-50' : '',
    ];
  }
  if (props.variant === 'compact') {
    return [
      'flex w-full items-center justify-between gap-2 rounded-xl border bg-surface-900 px-2.5 py-1.5 text-xs text-surface-50 transition-colors focus-visible:outline-none disabled:opacity-50 cursor-pointer',
      isOpen.value
        ? 'border-violet-800 ring-1 ring-violet-800/40'
        : 'border-surface-700 hover:border-surface-500 focus-visible:border-violet-800',
    ];
  }
  return [
    'flex w-full items-center justify-between gap-2.5 rounded-2xl border bg-surface-900 px-3.5 py-2.5 text-sm text-surface-50 transition-colors focus-visible:outline-none disabled:opacity-50 cursor-pointer',
    isOpen.value
      ? 'border-violet-800 ring-1 ring-violet-800/40'
      : 'border-surface-700 hover:border-surface-500 focus-visible:border-violet-800',
  ];
});

function updateMenuPosition(): void {
  const trigger = triggerRef.value;
  if (!trigger) return;

  const rect = trigger.getBoundingClientRect();
  const minWidth = props.variant === 'pill' ? Math.max(rect.width + 24, 168) : Math.max(rect.width, 160);
  const maxMenuHeight = 264;
  const spaceBelow = window.innerHeight - rect.bottom - 12;
  const spaceAbove = rect.top - 12;
  const openUpward = spaceBelow < Math.min(maxMenuHeight, props.options.length * 40 + 16) && spaceAbove > spaceBelow;

  const left = Math.min(Math.max(8, rect.left), window.innerWidth - minWidth - 8);

  if (openUpward) {
    menuStyle.value = {
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 6}px`,
      width: `${minWidth}px`,
    };
  } else {
    menuStyle.value = {
      left: `${left}px`,
      top: `${rect.bottom + 6}px`,
      width: `${minWidth}px`,
    };
  }
}

function openMenu(): void {
  if (props.disabled) return;
  isOpen.value = true;
  const selectedIdx = props.options.findIndex((opt) => opt.value === props.modelValue);
  highlightedIndex.value = selectedIdx >= 0 ? selectedIdx : 0;
  updateMenuPosition();
  void nextTick(() => {
    updateMenuPosition();
    const activeEl = menuRef.value?.querySelector<HTMLElement>('[data-highlighted="true"]');
    activeEl?.scrollIntoView({ block: 'nearest' });
  });
}

function closeMenu(): void {
  isOpen.value = false;
  highlightedIndex.value = -1;
}

function toggleMenu(): void {
  if (isOpen.value) {
    closeMenu();
  } else {
    openMenu();
  }
}

function selectOption(option: SelectOption): void {
  emit('update:modelValue', option.value);
  closeMenu();
  triggerRef.value?.focus();
}

function handleKeydown(event: KeyboardEvent): void {
  if (props.disabled) return;

  if (!isOpen.value) {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp' || event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      openMenu();
    }
    return;
  }

  switch (event.key) {
    case 'Escape':
      event.preventDefault();
      closeMenu();
      triggerRef.value?.focus();
      break;
    case 'ArrowDown':
      event.preventDefault();
      if (props.options.length > 0) {
        highlightedIndex.value = (highlightedIndex.value + 1) % props.options.length;
      }
      break;
    case 'ArrowUp':
      event.preventDefault();
      if (props.options.length > 0) {
        highlightedIndex.value =
          highlightedIndex.value <= 0 ? props.options.length - 1 : highlightedIndex.value - 1;
      }
      break;
    case 'Home':
      event.preventDefault();
      if (props.options.length > 0) {
        highlightedIndex.value = 0;
      }
      break;
    case 'End':
      event.preventDefault();
      if (props.options.length > 0) {
        highlightedIndex.value = props.options.length - 1;
      }
      break;
    case 'Enter':
    case ' ': {
      event.preventDefault();
      const target = props.options[highlightedIndex.value];
      if (target) {
        selectOption(target);
      }
      break;
    }
    case 'Tab':
      closeMenu();
      break;
  }
}

function handleDocumentPointerDown(event: PointerEvent): void {
  const target = event.target as Node | null;
  if (!target) return;
  if (triggerRef.value?.contains(target) || menuRef.value?.contains(target)) {
    return;
  }
  closeMenu();
}

function handleAvatarError(event: Event): void {
  const img = event.target as HTMLImageElement | null;
  if (img && !img.src.endsWith('/intelligence_small.webp')) {
    img.src = '/intelligence_small.webp';
  }
}

watch(isOpen, (open) => {
  if (open) {
    document.addEventListener('pointerdown', handleDocumentPointerDown, true);
    window.addEventListener('resize', updateMenuPosition);
    window.addEventListener('scroll', updateMenuPosition, true);
  } else {
    document.removeEventListener('pointerdown', handleDocumentPointerDown, true);
    window.removeEventListener('resize', updateMenuPosition);
    window.removeEventListener('scroll', updateMenuPosition, true);
  }
});

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', handleDocumentPointerDown, true);
  window.removeEventListener('resize', updateMenuPosition);
  window.removeEventListener('scroll', updateMenuPosition, true);
});
</script>

<template>
  <button
    ref="triggerRef"
    type="button"
    role="combobox"
    :aria-label="ariaLabel"
    :aria-expanded="isOpen"
    aria-haspopup="listbox"
    :disabled="disabled"
    :class="triggerClasses"
    @click="toggleMenu"
    @keydown="handleKeydown"
  >
    <span class="flex min-w-0 items-center gap-2.5 truncate">
      <img
        v-if="selectedOption?.avatar"
        :src="selectedOption.avatar"
        :alt="selectedOption.label"
        width="22"
        height="22"
        decoding="async"
        class="size-5.5 shrink-0 rounded-full bg-surface-800 object-cover ring-1 ring-surface-700"
        @error="handleAvatarError"
      />
      <span class="truncate" :class="selectedOption ? 'text-inherit' : 'text-surface-500'">
        {{ selectedOption?.label ?? placeholder }}
      </span>
    </span>
    <i
      class="pi pi-chevron-down shrink-0 text-[11px] text-surface-400 transition-transform duration-150"
      :class="isOpen ? 'rotate-180 text-violet-400' : ''"
      aria-hidden="true"
    />
  </button>

  <Teleport to="body">
    <Transition
      enter-active-class="transition duration-120 ease-out"
      enter-from-class="opacity-0 scale-95 -translate-y-1"
      enter-to-class="opacity-100 scale-100 translate-y-0"
      leave-active-class="transition duration-90 ease-in"
      leave-from-class="opacity-100 scale-100 translate-y-0"
      leave-to-class="opacity-0 scale-95 -translate-y-1"
    >
      <div
        v-if="isOpen"
        ref="menuRef"
        role="listbox"
        :aria-label="ariaLabel"
        :style="menuStyle"
        class="fixed z-50 max-h-64 overflow-y-auto rounded-2xl border border-surface-700 bg-surface-900/98 p-1.5 shadow-2xl shadow-black/60 backdrop-blur-md themed-scrollbar"
      >
        <button
          v-for="(option, idx) in options"
          :key="option.value"
          type="button"
          role="option"
          :aria-selected="option.value === modelValue"
          :data-highlighted="idx === highlightedIndex ? 'true' : undefined"
          class="flex w-full items-center justify-between gap-2.5 rounded-xl px-3 py-2 text-left transition-colors cursor-pointer"
          :class="[
            variant === 'compact' ? 'text-xs' : 'text-sm',
            option.value === modelValue
              ? 'bg-violet-800/30 font-semibold text-white'
              : idx === highlightedIndex
                ? 'bg-surface-800 text-surface-50'
                : 'text-surface-200 hover:bg-surface-800 hover:text-surface-50',
          ]"
          @mouseenter="highlightedIndex = idx"
          @click="selectOption(option)"
        >
          <span class="flex min-w-0 items-center gap-2.5 truncate">
            <img
              v-if="option.avatar"
              :src="option.avatar"
              :alt="option.label"
              width="24"
              height="24"
              loading="lazy"
              decoding="async"
              class="size-6 shrink-0 rounded-full bg-surface-800 object-cover ring-1 ring-surface-700"
              @error="handleAvatarError"
            />
            <span class="truncate">{{ option.label }}</span>
          </span>
          <i
            v-if="option.value === modelValue"
            class="pi pi-check shrink-0 text-xs text-violet-400"
            aria-hidden="true"
          />
        </button>
      </div>
    </Transition>
  </Teleport>
</template>
