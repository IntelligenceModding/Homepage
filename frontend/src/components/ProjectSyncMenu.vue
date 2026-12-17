<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue';
import ThemedSelect, { type SelectOption } from '@/components/ThemedSelect.vue';
import type { SyncFields } from '@/services/contentService';
import type { SyncSource } from '@/types/models';

const props = defineProps<{
  source: SyncSource;
  sourceOptions: SelectOption[];
  fields: SyncFields;
  isSyncing: boolean;
}>();

const emit = defineEmits<{
  'update:source': [value: SyncSource];
  'update:fields': [value: SyncFields];
  sync: [];
}>();

interface SyncFieldOption {
  key: keyof SyncFields;
  label: string;
  hint: string;
}

const fieldOptions: SyncFieldOption[] = [
  {
    key: 'releases',
    label: 'Releases',
    hint: 'Latest version, MC versions, loaders & dates',
  },
  {
    key: 'downloads',
    label: 'Downloads',
    hint: 'Combined download counter',
  },
  {
    key: 'titleAndSummary',
    label: 'Title & Short Description',
    hint: 'Project name and short summary',
  },
  {
    key: 'description',
    label: 'Description',
    hint: 'Full Markdown / HTML body',
  },
  {
    key: 'icon',
    label: 'Title Picture',
    hint: 'Project icon (auto-converted to WebP)',
  },
];

const toggleBtnRef = ref<HTMLButtonElement | null>(null);
const menuRef = ref<HTMLDivElement | null>(null);
const isOpen = ref(false);
const menuStyle = ref<Record<string, string>>({});

const selectedCount = computed(
  () => fieldOptions.filter((opt) => props.fields[opt.key]).length,
);

const isDefaultSelection = computed(
  () =>
    props.fields.releases &&
    props.fields.downloads &&
    !props.fields.description &&
    !props.fields.titleAndSummary &&
    !props.fields.icon,
);

function updateMenuPosition(): void {
  const trigger = toggleBtnRef.value;
  if (!trigger) return;

  const rect = trigger.getBoundingClientRect();
  const width = 304;
  const maxMenuHeight = 360;
  const spaceBelow = window.innerHeight - rect.bottom - 12;
  const spaceAbove = rect.top - 12;
  const openUpward = spaceBelow < maxMenuHeight && spaceAbove > spaceBelow;
  const left = Math.min(Math.max(8, rect.right - width), window.innerWidth - width - 8);

  if (openUpward) {
    menuStyle.value = {
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 8}px`,
      width: `${width}px`,
    };
  } else {
    menuStyle.value = {
      left: `${left}px`,
      top: `${rect.bottom + 8}px`,
      width: `${width}px`,
    };
  }
}

function toggleOpen(): void {
  isOpen.value = !isOpen.value;
  if (isOpen.value) {
    updateMenuPosition();
    void nextTick(updateMenuPosition);
  }
}

function closeMenu(): void {
  isOpen.value = false;
}

function toggleField(key: keyof SyncFields): void {
  emit('update:fields', {
    ...props.fields,
    [key]: !props.fields[key],
  });
}

function selectAll(): void {
  emit('update:fields', {
    description: true,
    titleAndSummary: true,
    releases: true,
    downloads: true,
    icon: true,
  });
}

function resetDefaults(): void {
  emit('update:fields', {
    description: false,
    titleAndSummary: false,
    releases: true,
    downloads: true,
    icon: false,
  });
}

function triggerSync(): void {
  if (props.isSyncing || selectedCount.value === 0) return;
  closeMenu();
  emit('sync');
}

function handleDocumentPointerDown(event: PointerEvent): void {
  const target = event.target as Node | null;
  if (!target) return;
  if (toggleBtnRef.value?.contains(target) || menuRef.value?.contains(target)) {
    return;
  }
  closeMenu();
}

function handleDocumentKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    closeMenu();
    toggleBtnRef.value?.focus();
  }
}

watch(isOpen, (open) => {
  if (open) {
    document.addEventListener('pointerdown', handleDocumentPointerDown, true);
    document.addEventListener('keydown', handleDocumentKeydown);
    window.addEventListener('resize', updateMenuPosition);
    window.addEventListener('scroll', updateMenuPosition, true);
  } else {
    document.removeEventListener('pointerdown', handleDocumentPointerDown, true);
    document.removeEventListener('keydown', handleDocumentKeydown);
    window.removeEventListener('resize', updateMenuPosition);
    window.removeEventListener('scroll', updateMenuPosition, true);
  }
});

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', handleDocumentPointerDown, true);
  document.removeEventListener('keydown', handleDocumentKeydown);
  window.removeEventListener('resize', updateMenuPosition);
  window.removeEventListener('scroll', updateMenuPosition, true);
});
</script>

<template>
  <div class="inline-flex items-center rounded-full border border-sky-800 bg-surface-900 p-0.5">
    <ThemedSelect
      :model-value="source"
      :options="sourceOptions"
      aria-label="Sync source"
      variant="pill"
      @update:model-value="emit('update:source', $event as SyncSource)"
    />

    <button
      type="button"
      :disabled="isSyncing || selectedCount === 0"
      class="inline-flex h-8.5 items-center justify-center gap-1.5 rounded-l-full bg-sky-900 pr-3 pl-3.5 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 disabled:opacity-60 cursor-pointer"
      @click="triggerSync"
    >
      <i
        class="pi text-xs"
        :class="isSyncing ? 'pi-spin pi-spinner' : 'pi-sync'"
        aria-hidden="true"
      />
      <span>
        {{ isSyncing ? 'Syncing...' : isDefaultSelection ? 'Sync' : `Sync (${selectedCount})` }}
      </span>
    </button>

    <button
      ref="toggleBtnRef"
      type="button"
      :aria-expanded="isOpen"
      aria-haspopup="dialog"
      aria-label="Choose fields to sync"
      class="inline-flex h-8.5 items-center justify-center rounded-r-full border-l border-sky-800/80 bg-sky-900 px-2.5 text-surface-200 transition-colors hover:bg-violet-800 hover:text-white cursor-pointer"
      :class="isOpen ? 'bg-violet-800 text-white' : ''"
      @click="toggleOpen"
    >
      <i
        class="pi pi-chevron-down text-[10px] transition-transform duration-150"
        :class="isOpen ? 'rotate-180' : ''"
        aria-hidden="true"
      />
    </button>
  </div>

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
        role="dialog"
        aria-label="Select fields to sync"
        :style="menuStyle"
        class="fixed z-50 rounded-2xl border border-surface-700 bg-surface-900/98 p-3.5 shadow-2xl shadow-black/60 backdrop-blur-md"
      >
        <div class="mb-2.5 flex items-center justify-between gap-2">
          <span class="text-xs font-semibold uppercase tracking-wider text-surface-300">
            Fields to Sync
          </span>
          <div class="flex items-center gap-2 text-xs">
            <button
              type="button"
              class="font-medium text-surface-400 transition-colors hover:text-surface-50 cursor-pointer"
              @click="selectAll"
            >
              All
            </button>
            <span class="text-surface-600">·</span>
            <button
              type="button"
              class="font-medium text-surface-400 transition-colors hover:text-surface-50 cursor-pointer"
              @click="resetDefaults"
            >
              Defaults
            </button>
          </div>
        </div>

        <div class="space-y-1">
          <button
            v-for="opt in fieldOptions"
            :key="opt.key"
            type="button"
            role="checkbox"
            :aria-checked="fields[opt.key]"
            class="flex w-full items-start gap-2.5 rounded-xl px-2.5 py-2 text-left transition-colors cursor-pointer"
            :class="
              fields[opt.key]
                ? 'bg-violet-800/20 text-surface-50'
                : 'text-surface-300 hover:bg-surface-800 hover:text-surface-50'
            "
            @click="toggleField(opt.key)"
          >
            <span
              class="mt-0.5 inline-flex size-4 shrink-0 items-center justify-center rounded border transition-colors"
              :class="
                fields[opt.key]
                  ? 'border-violet-700 bg-violet-800 text-white'
                  : 'border-surface-600 bg-surface-900'
              "
              aria-hidden="true"
            >
              <i v-if="fields[opt.key]" class="pi pi-check text-[9px]" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-xs font-semibold leading-tight">{{ opt.label }}</span>
              <span class="mt-0.5 block text-[11px] leading-snug text-surface-400">
                {{ opt.hint }}
              </span>
            </span>
          </button>
        </div>

        <div class="mt-3 border-t border-surface-800 pt-2.5">
          <button
            type="button"
            :disabled="isSyncing || selectedCount === 0"
            class="inline-flex h-9 w-full items-center justify-center gap-2 rounded-full bg-violet-800 px-4 text-xs font-semibold text-white transition-colors hover:bg-violet-900 disabled:opacity-50 cursor-pointer"
            @click="triggerSync"
          >
            <i
              class="pi text-xs"
              :class="isSyncing ? 'pi-spin pi-spinner' : 'pi-sync'"
              aria-hidden="true"
            />
            <span>
              {{
                selectedCount === 0
                  ? 'Select at least 1 field'
                  : `Sync Selected (${selectedCount})`
              }}
            </span>
          </button>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
