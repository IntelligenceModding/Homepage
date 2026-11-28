<script setup lang="ts">
import { computed, ref } from 'vue';
import MarkdownContent from '@/components/MarkdownContent.vue';
import { estimateReadTime, uploadMediaFile } from '@/services/contentService';

const props = withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    previewVariant?: 'article' | 'project';
    minRows?: number;
  }>(),
  {
    placeholder: 'Write in Markdown...',
    previewVariant: 'article',
    minRows: 16,
  },
);

const emit = defineEmits<{
  'update:modelValue': [value: string];
  uploadError: [message: string];
}>();

const viewMode = ref<'write' | 'split' | 'preview'>('split');
const textareaRef = ref<HTMLTextAreaElement | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);
const isUploading = ref(false);

const wordCount = computed(() => {
  const words = props.modelValue.trim().split(/\s+/).filter(Boolean);
  return words.length;
});

const readMinutes = computed(() => estimateReadTime(props.modelValue));

function updateValue(next: string): void {
  emit('update:modelValue', next);
}

function wrapSelection(prefix: string, suffix = '', fallback = 'text'): void {
  const el = textareaRef.value;
  const current = props.modelValue;
  if (!el) {
    updateValue(`${current}${prefix}${fallback}${suffix}`);
    return;
  }

  const start = el.selectionStart ?? current.length;
  const end = el.selectionEnd ?? current.length;
  const selected = current.slice(start, end) || fallback;
  const next = `${current.slice(0, start)}${prefix}${selected}${suffix}${current.slice(end)}`;
  updateValue(next);

  requestAnimationFrame(() => {
    el.focus();
    const cursorStart = start + prefix.length;
    el.setSelectionRange(cursorStart, cursorStart + selected.length);
  });
}

function insertBlock(snippet: string): void {
  const el = textareaRef.value;
  const current = props.modelValue;
  if (!el) {
    const sep = current.endsWith('\n') || current.length === 0 ? '' : '\n\n';
    updateValue(`${current}${sep}${snippet}`);
    return;
  }

  const start = el.selectionStart ?? current.length;
  const end = el.selectionEnd ?? current.length;
  const before = current.slice(0, start);
  const after = current.slice(end);
  const leading = before.length === 0 || before.endsWith('\n\n') ? '' : before.endsWith('\n') ? '\n' : '\n\n';
  const trailing = after.length === 0 || after.startsWith('\n') ? '' : '\n\n';
  const next = `${before}${leading}${snippet}${trailing}${after}`;
  updateValue(next);

  requestAnimationFrame(() => {
    el.focus();
    const pos = before.length + leading.length + snippet.length;
    el.setSelectionRange(pos, pos);
  });
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'Tab') {
    event.preventDefault();
    const el = textareaRef.value;
    if (!el) return;
    const start = el.selectionStart ?? 0;
    const end = el.selectionEnd ?? 0;
    const next = `${props.modelValue.slice(0, start)}  ${props.modelValue.slice(end)}`;
    updateValue(next);
    requestAnimationFrame(() => {
      el.setSelectionRange(start + 2, start + 2);
    });
  }
}

function triggerImagePicker(): void {
  fileInputRef.value?.click();
}

async function handleImageSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  isUploading.value = true;
  try {
    const url = await uploadMediaFile(file);
    const alt = file.name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ');
    insertBlock(`![${alt}](${url})`);
  } catch (err) {
    emit('uploadError', err instanceof Error ? err.message : 'Image upload failed');
  } finally {
    isUploading.value = false;
    input.value = '';
  }
}

async function handleDrop(event: DragEvent): Promise<void> {
  const file = event.dataTransfer?.files?.[0];
  if (!file || !file.type.startsWith('image/')) return;
  event.preventDefault();
  isUploading.value = true;
  try {
    const url = await uploadMediaFile(file);
    const alt = file.name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ');
    insertBlock(`![${alt}](${url})`);
  } catch (err) {
    emit('uploadError', err instanceof Error ? err.message : 'Image upload failed');
  } finally {
    isUploading.value = false;
  }
}
</script>

<template>
  <div class="overflow-hidden rounded-3xl border border-surface-700 bg-surface-900">
    <!-- Toolbar -->
    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-surface-700 bg-surface-800 px-3 py-2.5">
      <div class="flex flex-wrap items-center gap-1">
        <button
          type="button"
          title="Heading 2"
          class="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="insertBlock('## Heading')"
        >
          H2
        </button>
        <button
          type="button"
          title="Heading 3"
          class="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="insertBlock('### Subheading')"
        >
          H3
        </button>
        <span class="mx-1 h-4 w-px bg-surface-700" aria-hidden="true" />
        <button
          type="button"
          title="Bold"
          class="rounded-lg px-2.5 py-1.5 text-xs font-bold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="wrapSelection('**', '**', 'bold text')"
        >
          B
        </button>
        <button
          type="button"
          title="Italic"
          class="rounded-lg px-2.5 py-1.5 text-xs italic font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="wrapSelection('*', '*', 'italic text')"
        >
          I
        </button>
        <button
          type="button"
          title="Inline code"
          class="rounded-lg px-2.5 py-1.5 font-mono text-xs text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="wrapSelection('`', '`', 'code')"
        >
          &lt;/&gt;
        </button>
        <button
          type="button"
          title="Code block"
          class="rounded-lg px-2.5 py-1.5 font-mono text-xs text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="insertBlock('```lua\n-- code snippet\n```')"
        >
          ```
        </button>
        <span class="mx-1 h-4 w-px bg-surface-700" aria-hidden="true" />
        <button
          type="button"
          title="Quote"
          class="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="insertBlock('> Quote text')"
        >
          Quote
        </button>
        <button
          type="button"
          title="Bullet list"
          class="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="insertBlock('- List item 1\n- List item 2')"
        >
          List
        </button>
        <button
          type="button"
          title="Insert link"
          class="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
          @click="wrapSelection('[', '](https://)', 'link text')"
        >
          Link
        </button>
        <button
          type="button"
          title="Upload and insert image"
          :disabled="isUploading"
          class="inline-flex items-center gap-1.5 rounded-lg bg-surface-700 px-2.5 py-1.5 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 disabled:opacity-60 cursor-pointer"
          @click="triggerImagePicker"
        >
          <i class="pi pi-image text-xs" aria-hidden="true" />
          <span>{{ isUploading ? 'Uploading...' : 'Image' }}</span>
        </button>
        <input
          ref="fileInputRef"
          type="file"
          accept="image/png,image/jpeg,image/webp,image/gif,image/svg+xml"
          class="hidden"
          @change="handleImageSelected"
        />
      </div>

      <!-- Write / Split / Preview Switch -->
      <div class="inline-flex rounded-full bg-surface-900 p-1">
        <button
          v-for="mode in (['write', 'split', 'preview'] as const)"
          :key="mode"
          type="button"
          class="rounded-full px-3 py-1 text-xs font-semibold capitalize transition-colors cursor-pointer"
          :class="
            viewMode === mode
              ? 'bg-violet-800 text-white'
              : 'text-surface-400 hover:text-surface-50'
          "
          @click="viewMode = mode"
        >
          {{ mode }}
        </button>
      </div>
    </div>

    <!-- Editor / Preview Body -->
    <div
      class="grid"
      :class="viewMode === 'split' ? 'grid-cols-1 xl:grid-cols-2 divide-y xl:divide-y-0 xl:divide-x divide-surface-700' : 'grid-cols-1'"
    >
      <!-- Markdown Input -->
      <div v-show="viewMode === 'write' || viewMode === 'split'" class="min-w-0">
        <textarea
          ref="textareaRef"
          :value="modelValue"
          :rows="minRows"
          :placeholder="placeholder"
          class="block min-h-96 w-full resize-y bg-surface-900 p-5 font-mono text-sm leading-relaxed text-surface-50 placeholder:text-surface-500 outline-none"
          @input="updateValue(($event.target as HTMLTextAreaElement).value)"
          @keydown="handleKeydown"
          @drop="handleDrop"
        />
      </div>

      <!-- Live Preview -->
      <div
        v-show="viewMode === 'preview' || viewMode === 'split'"
        class="min-h-96 min-w-0 overflow-y-auto bg-surface-800/50 p-5"
      >
        <MarkdownContent
          v-if="modelValue.trim().length > 0"
          :source="modelValue"
          :variant="previewVariant"
        />
        <p v-else class="text-sm text-surface-500">
          Markdown preview will appear here as you type...
        </p>
      </div>
    </div>

    <!-- Footer Status -->
    <div class="flex items-center justify-between gap-4 border-t border-surface-700 bg-surface-800 px-4 py-2 text-xs text-surface-400">
      <span>Markdown supported &middot; Drop an image onto the editor to upload</span>
      <span>{{ wordCount }} words &middot; {{ readMinutes }} min read</span>
    </div>
  </div>
</template>
