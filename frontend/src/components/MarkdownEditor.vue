<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue';
import MarkdownContent from '@/components/MarkdownContent.vue';
import ThemedSelect, { type SelectOption } from '@/components/ThemedSelect.vue';
import { estimateReadTime, uploadMediaFile } from '@/services/contentService';
import {
  buildHtmlImageMarkup,
  detectHtmlImageAtCursor,
  stripMarkupForWordCount,
  type DetectedHtmlImage,
  type HtmlImageConfig,
} from '@/utils/markdown';

const props = withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    previewVariant?: 'article' | 'project';
    minRows?: number;
    allowHtml?: boolean;
  }>(),
  {
    placeholder: 'Write in Markdown or HTML...',
    previewVariant: 'article',
    minRows: 16,
    allowHtml: true,
  },
);

const emit = defineEmits<{
  'update:modelValue': [value: string];
  uploadError: [message: string];
}>();

const viewMode = ref<'write' | 'split' | 'preview'>('split');
const textareaRef = ref<HTMLTextAreaElement | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);
const htmlImgFileInputRef = ref<HTMLInputElement | null>(null);
const isUploading = ref(false);
const isUploadingHtmlImg = ref(false);

const alignOptions: SelectOption[] = [
  { value: 'center', label: 'Center' },
  { value: '', label: 'Inline' },
  { value: 'left', label: 'Left' },
  { value: 'right', label: 'Right' },
];

const showHtmlBar = ref(props.allowHtml && props.previewVariant === 'project');
const showHtmlImagePanel = ref(false);
const detectedImageAtCursor = ref<DetectedHtmlImage | null>(null);
const editingImageRange = ref<{ start: number; end: number } | null>(null);

const htmlImageForm = reactive<HtmlImageConfig>({
  src: '',
  alt: '',
  width: '',
  height: '',
  href: '',
  align: 'center',
  style: '',
});

watch(
  () => props.previewVariant,
  (variant) => {
    if (props.allowHtml && variant === 'project') {
      showHtmlBar.value = true;
    }
  },
);

const wordCount = computed(() => {
  const words = stripMarkupForWordCount(props.modelValue).split(/\s+/).filter(Boolean);
  return words.length;
});

const readMinutes = computed(() => estimateReadTime(props.modelValue));

function updateValue(next: string): void {
  emit('update:modelValue', next);
}

function syncCursorDetection(): void {
  if (!props.allowHtml) {
    detectedImageAtCursor.value = null;
    return;
  }
  const el = textareaRef.value;
  if (!el) {
    detectedImageAtCursor.value = null;
    return;
  }
  const pos = el.selectionStart ?? 0;
  detectedImageAtCursor.value = detectHtmlImageAtCursor(props.modelValue, pos);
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
    syncCursorDetection();
  });
}

function insertInline(snippet: string): void {
  const el = textareaRef.value;
  const current = props.modelValue;
  if (!el) {
    updateValue(`${current}${snippet}`);
    return;
  }

  const start = el.selectionStart ?? current.length;
  const end = el.selectionEnd ?? current.length;
  const next = `${current.slice(0, start)}${snippet}${current.slice(end)}`;
  updateValue(next);

  requestAnimationFrame(() => {
    el.focus();
    const pos = start + snippet.length;
    el.setSelectionRange(pos, pos);
    syncCursorDetection();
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
    syncCursorDetection();
  });
}

function openHtmlImagePanel(): void {
  syncCursorDetection();
  const detected = detectedImageAtCursor.value;
  if (detected) {
    editingImageRange.value = { start: detected.start, end: detected.end };
    htmlImageForm.src = detected.config.src;
    htmlImageForm.alt = detected.config.alt;
    htmlImageForm.width = detected.config.width;
    htmlImageForm.height = detected.config.height;
    htmlImageForm.href = detected.config.href;
    htmlImageForm.align = detected.config.align;
    htmlImageForm.style = detected.config.style;
  } else {
    editingImageRange.value = null;
    htmlImageForm.src = '';
    htmlImageForm.alt = '';
    htmlImageForm.width = '82%';
    htmlImageForm.height = '';
    htmlImageForm.href = '';
    htmlImageForm.align = 'center';
    htmlImageForm.style = '';
  }
  showHtmlImagePanel.value = true;
}

function closeHtmlImagePanel(): void {
  showHtmlImagePanel.value = false;
  editingImageRange.value = null;
}

function applyHtmlImage(): void {
  if (!htmlImageForm.src.trim()) return;

  if (editingImageRange.value) {
    const { start, end } = editingImageRange.value;
    const replacement = buildHtmlImageMarkup(htmlImageForm, true);
    const current = props.modelValue;
    const next = `${current.slice(0, start)}${replacement}${current.slice(end)}`;
    updateValue(next);

    const el = textareaRef.value;
    closeHtmlImagePanel();
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(start, start + replacement.length);
      syncCursorDetection();
    });
    return;
  }

  const markup = buildHtmlImageMarkup(htmlImageForm, false);
  closeHtmlImagePanel();
  if (htmlImageForm.align) {
    insertBlock(markup);
  } else {
    insertInline(markup);
  }
}

async function handleHtmlImgFileSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  isUploadingHtmlImg.value = true;
  try {
    const url = await uploadMediaFile(file);
    htmlImageForm.src = url;
    if (!htmlImageForm.alt.trim()) {
      htmlImageForm.alt = file.name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ');
    }
  } catch (err) {
    emit('uploadError', err instanceof Error ? err.message : 'Image upload failed');
  } finally {
    isUploadingHtmlImg.value = false;
    input.value = '';
  }
}

function insertCenterDiv(): void {
  wrapSelection('<div align="center">\n\n', '\n\n</div>', 'Centered content');
}

function insertCenterParagraph(): void {
  wrapSelection('<p align="center">', '</p>', 'Centered paragraph');
}

function insertDetailsBlock(): void {
  insertBlock(
    '<details>\n<summary><strong>Section Title</strong></summary>\n\n<p>\n  Collapsible details content.\n</p>\n\n</details>',
  );
}

function insertHtmlTable(): void {
  insertBlock(
    '<table align="center">\n  <tr>\n    <td align="center"><strong>Feature</strong></td>\n    <td align="center">Description of what it adds.</td>\n  </tr>\n  <tr>\n    <td align="center"><strong>Feature 2</strong></td>\n    <td align="center">Another helpful detail.</td>\n  </tr>\n</table>',
  );
}

function insertBadgeSnippet(): void {
  insertInline(
    '<a href="https://example.com">\n  <img src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Badge">\n</a>',
  );
}

function insertStyledSpan(): void {
  wrapSelection('<span style="color: #c4b5fd;">', '</span>', 'styled text');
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
      syncCursorDetection();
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
    <!-- Primary Toolbar -->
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
          title="Upload and insert Markdown image"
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

        <template v-if="allowHtml">
          <span class="mx-1 h-4 w-px bg-surface-700" aria-hidden="true" />
          <button
            type="button"
            title="Toggle HTML elements toolbar"
            :aria-expanded="showHtmlBar"
            class="inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 font-mono text-xs font-semibold transition-colors cursor-pointer"
            :class="
              showHtmlBar
                ? 'border-violet-800 bg-violet-800/30 text-surface-50'
                : 'border-surface-700 bg-surface-900 text-surface-300 hover:border-surface-600 hover:text-surface-50'
            "
            @click="showHtmlBar = !showHtmlBar"
          >
            <span>HTML</span>
            <i
              class="pi text-[10px]"
              :class="showHtmlBar ? 'pi-chevron-up' : 'pi-chevron-down'"
              aria-hidden="true"
            />
          </button>
        </template>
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

    <!-- HTML Elements Toolbar -->
    <div
      v-if="allowHtml && showHtmlBar"
      class="flex flex-wrap items-center gap-1.5 border-b border-surface-700 bg-surface-900/75 px-3 py-2"
    >
      <span class="mr-1 text-[11px] font-semibold uppercase tracking-wider text-surface-400">
        HTML
      </span>

      <button
        type="button"
        title="Wrap selection in centered <div>"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 text-xs font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertCenterDiv"
      >
        Center &lt;div&gt;
      </button>

      <button
        type="button"
        title="Wrap selection in centered <p>"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 text-xs font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertCenterParagraph"
      >
        Center &lt;p&gt;
      </button>

      <button
        type="button"
        :title="
          detectedImageAtCursor
            ? 'Edit the HTML <img> attributes at your cursor'
            : 'Insert a sized/aligned HTML <img> element'
        "
        class="inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-semibold transition-colors cursor-pointer"
        :class="
          detectedImageAtCursor || showHtmlImagePanel
            ? 'border-violet-800 bg-violet-800 text-white'
            : 'border-surface-700 bg-surface-800 text-surface-100 hover:border-violet-800 hover:text-white'
        "
        @click="openHtmlImagePanel"
      >
        <i class="pi pi-sliders-h text-[11px]" aria-hidden="true" />
        <span>{{ detectedImageAtCursor ? 'Edit <img>' : 'Sized <img>' }}</span>
      </button>

      <button
        type="button"
        title="Insert collapsible <details> section"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 text-xs font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertDetailsBlock"
      >
        &lt;details&gt;
      </button>

      <button
        type="button"
        title="Insert centered HTML <table>"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 text-xs font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertHtmlTable"
      >
        &lt;table&gt;
      </button>

      <button
        type="button"
        title="Insert linked shields.io badge"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 text-xs font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertBadgeSnippet"
      >
        Badge
      </button>

      <button
        type="button"
        title="Wrap selection in <sub> caption"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 font-mono text-xs text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="wrapSelection('<sub>', '</sub>', 'Caption text')"
      >
        &lt;sub&gt;
      </button>

      <button
        type="button"
        title="Wrap selection in inline styled <span>"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 font-mono text-xs text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertStyledSpan"
      >
        &lt;span&gt;
      </button>

      <button
        type="button"
        title="Insert line break <br>"
        class="rounded-lg border border-surface-700 bg-surface-800 px-2.5 py-1 font-mono text-xs text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
        @click="insertInline('<br>')"
      >
        &lt;br&gt;
      </button>
    </div>

    <!-- Inline HTML <img> Builder / Editor Panel -->
    <div
      v-if="allowHtml && showHtmlImagePanel"
      class="border-b border-surface-700 bg-surface-800/80 px-4 py-3.5"
    >
      <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
        <span class="text-xs font-semibold uppercase tracking-wider text-surface-200">
          {{ editingImageRange ? 'Edit HTML <img> Attributes' : 'Insert HTML <img> Element' }}
        </span>
        <button
          type="button"
          class="text-xs font-semibold text-surface-400 hover:text-surface-50 cursor-pointer"
          @click="closeHtmlImagePanel"
        >
          Cancel
        </button>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-12">
        <div class="sm:col-span-7">
          <label class="mb-1 block text-xs font-medium text-surface-300">Image URL (src) *</label>
          <div class="flex gap-2">
            <input
              v-model="htmlImageForm.src"
              type="text"
              placeholder="https://... or /api/v1/media/..."
              class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
            />
            <button
              type="button"
              :disabled="isUploadingHtmlImg"
              class="shrink-0 rounded-xl bg-surface-700 px-3 py-1.5 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 disabled:opacity-60 cursor-pointer"
              @click="htmlImgFileInputRef?.click()"
            >
              {{ isUploadingHtmlImg ? 'Uploading...' : 'Upload' }}
            </button>
            <input
              ref="htmlImgFileInputRef"
              type="file"
              accept="image/png,image/jpeg,image/webp,image/gif,image/svg+xml"
              class="hidden"
              @change="handleHtmlImgFileSelected"
            />
          </div>
        </div>

        <div class="sm:col-span-5">
          <label class="mb-1 block text-xs font-medium text-surface-300">Alt Text</label>
          <input
            v-model="htmlImageForm.alt"
            type="text"
            placeholder="Image description"
            class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />
        </div>

        <div class="sm:col-span-2">
          <label class="mb-1 block text-xs font-medium text-surface-300">Width</label>
          <input
            v-model="htmlImageForm.width"
            type="text"
            placeholder="900 or 82%"
            class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />
        </div>

        <div class="sm:col-span-2">
          <label class="mb-1 block text-xs font-medium text-surface-300">Height</label>
          <input
            v-model="htmlImageForm.height"
            type="text"
            placeholder="75"
            class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />
        </div>

        <div v-if="!editingImageRange" class="sm:col-span-2">
          <span class="mb-1 block text-xs font-medium text-surface-300">Alignment</span>
          <ThemedSelect
            :model-value="htmlImageForm.align"
            :options="alignOptions"
            aria-label="Image alignment"
            variant="compact"
            @update:model-value="htmlImageForm.align = $event as HtmlImageConfig['align']"
          />
        </div>

        <div v-if="!editingImageRange" class="sm:col-span-3">
          <label class="mb-1 block text-xs font-medium text-surface-300">Link URL (optional)</label>
          <input
            v-model="htmlImageForm.href"
            type="text"
            placeholder="https://... (clickable)"
            class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />
        </div>

        <div :class="editingImageRange ? 'sm:col-span-8' : 'sm:col-span-3'">
          <label class="mb-1 block text-xs font-medium text-surface-300">Inline CSS (optional)</label>
          <input
            v-model="htmlImageForm.style"
            type="text"
            placeholder="border-radius: 12px;"
            class="w-full rounded-xl border border-surface-700 bg-surface-900 px-3 py-1.5 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />
        </div>
      </div>

      <div class="mt-3 flex items-center justify-end gap-2">
        <button
          type="button"
          class="rounded-full border border-surface-700 bg-surface-900 px-3.5 py-1.5 text-xs font-semibold text-surface-300 hover:text-surface-50 cursor-pointer"
          @click="closeHtmlImagePanel"
        >
          Cancel
        </button>
        <button
          type="button"
          :disabled="!htmlImageForm.src.trim()"
          class="rounded-full bg-violet-800 px-4 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-violet-900 disabled:opacity-50 cursor-pointer"
          @click="applyHtmlImage"
        >
          {{ editingImageRange ? 'Update <img>' : 'Insert <img>' }}
        </button>
      </div>
    </div>

    <!-- Editor / Preview Body -->
    <div
      class="grid"
      :class="viewMode === 'split' ? 'grid-cols-1 xl:grid-cols-2 divide-y xl:divide-y-0 xl:divide-x divide-surface-700' : 'grid-cols-1'"
    >
      <!-- Markdown / HTML Input -->
      <div v-show="viewMode === 'write' || viewMode === 'split'" class="min-w-0">
        <textarea
          ref="textareaRef"
          :value="modelValue"
          :rows="minRows"
          :placeholder="placeholder"
          class="themed-scrollbar block min-h-96 w-full resize-y bg-surface-900 p-5 font-mono text-sm leading-relaxed text-surface-50 placeholder:text-surface-500 outline-none"
          :class="viewMode === 'split' ? 'xl:h-[40rem]' : ''"
          @input="
            updateValue(($event.target as HTMLTextAreaElement).value);
            syncCursorDetection();
          "
          @click="syncCursorDetection"
          @keyup="syncCursorDetection"
          @select="syncCursorDetection"
          @keydown="handleKeydown"
          @drop="handleDrop"
        />
      </div>

      <!-- Live Preview -->
      <div
        v-show="viewMode === 'preview' || viewMode === 'split'"
        class="themed-scrollbar min-h-96 min-w-0 overflow-x-auto overflow-y-auto bg-surface-800/50 p-5"
        :class="viewMode === 'split' ? 'xl:max-h-[40rem]' : ''"
      >
        <MarkdownContent
          v-if="modelValue.trim().length > 0"
          :source="modelValue"
          :variant="previewVariant"
        />
        <p v-else class="text-sm text-surface-500">
          Live preview will appear here as you type...
        </p>
      </div>
    </div>

    <!-- Footer Status -->
    <div class="flex flex-wrap items-center justify-between gap-4 border-t border-surface-700 bg-surface-800 px-4 py-2 text-xs text-surface-400">
      <span>
        {{ allowHtml ? 'Markdown & HTML supported' : 'Markdown supported' }}
        &middot; Drop an image onto the editor to upload
      </span>
      <span>{{ wordCount }} words &middot; {{ readMinutes }} min read</span>
    </div>
  </div>
</template>
