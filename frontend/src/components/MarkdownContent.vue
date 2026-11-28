<script setup lang="ts">
import { computed } from 'vue';
import { marked } from 'marked';
import DOMPurify from 'dompurify';

const props = withDefaults(
  defineProps<{
    source: string;
    variant?: 'article' | 'project';
  }>(),
  {
    variant: 'project',
  },
);

marked.setOptions({
  gfm: true,
  breaks: true,
});

const renderedHtml = computed(() => {
  const raw = props.source?.trim();
  if (!raw) return '';
  const html = marked.parse(raw, { async: false });
  return DOMPurify.sanitize(typeof html === 'string' ? html : '', {
    USE_PROFILES: { html: true },
  });
});
</script>

<template>
  <div
    class="endi-markdown"
    :class="variant === 'article' ? 'endi-markdown--article' : 'endi-markdown--project'"
    v-html="renderedHtml"
  />
</template>

<style scoped>
.endi-markdown {
  color: color-mix(in srgb, var(--p-surface-50, #f8fafc) 92%, transparent);
  line-height: 1.7;
  word-break: break-word;
}

.endi-markdown--project {
  font-size: 1.0625rem;
}

.endi-markdown--article {
  font-size: 1.25rem;
}

@media (min-width: 1024px) {
  .endi-markdown--article {
    font-size: 1.375rem;
  }
}

.endi-markdown :deep(> *:first-child) {
  margin-top: 0;
}

.endi-markdown :deep(> *:last-child) {
  margin-bottom: 0;
}

.endi-markdown :deep(p) {
  margin: 1rem 0;
}

.endi-markdown :deep(h1),
.endi-markdown :deep(h2),
.endi-markdown :deep(h3),
.endi-markdown :deep(h4) {
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
  line-height: 1.25;
  margin-top: 2rem;
  margin-bottom: 0.75rem;
}

.endi-markdown :deep(h1) {
  font-size: 2rem;
}

.endi-markdown :deep(h2) {
  font-size: 1.625rem;
}

.endi-markdown :deep(h3) {
  font-size: 1.3125rem;
}

.endi-markdown :deep(a) {
  color: var(--p-surface-50, #f8fafc);
  text-decoration: underline;
  text-decoration-color: var(--p-sky-800, #075985);
  text-underline-offset: 4px;
  transition: color 150ms ease;
}

.endi-markdown :deep(a:hover) {
  color: var(--p-surface-200, #e2e8f0);
}

.endi-markdown :deep(strong) {
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
}

.endi-markdown :deep(ul),
.endi-markdown :deep(ol) {
  margin: 1rem 0;
  padding-left: 1.5rem;
}

.endi-markdown :deep(ul) {
  list-style-type: disc;
}

.endi-markdown :deep(ol) {
  list-style-type: decimal;
}

.endi-markdown :deep(li) {
  margin: 0.375rem 0;
  color: var(--p-surface-200, #e2e8f0);
}

.endi-markdown :deep(blockquote) {
  margin: 1.5rem 0;
  border-left: 4px solid var(--p-violet-800, #5b21b6);
  border-radius: 0 1rem 1rem 0;
  background-color: var(--p-surface-800, #1e293b);
  padding: 1rem 1.25rem;
  color: var(--p-surface-200, #e2e8f0);
  font-style: italic;
}

.endi-markdown :deep(code) {
  border-radius: 0.375rem;
  background-color: var(--p-surface-900, #0f172a);
  border: 1px solid var(--p-surface-700, #334155);
  padding: 0.125rem 0.4rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.875em;
  color: var(--p-surface-200, #e2e8f0);
}

.endi-markdown :deep(pre) {
  margin: 1.5rem 0;
  overflow-x: auto;
  border-radius: 1rem;
  border: 1px solid var(--p-surface-700, #334155);
  background-color: var(--p-surface-900, #0f172a);
  padding: 1rem 1.25rem;
}

.endi-markdown :deep(pre code) {
  border: 0;
  background: transparent;
  padding: 0;
  font-size: 0.875rem;
  line-height: 1.6;
}

.endi-markdown :deep(hr) {
  margin: 2rem 0;
  border: 0;
  border-top: 1px solid var(--p-surface-700, #334155);
}

.endi-markdown :deep(img) {
  margin: 1.5rem 0;
  max-height: 36rem;
  width: 100%;
  border-radius: 1.5rem;
  object-fit: cover;
}

.endi-markdown :deep(table) {
  margin: 1.5rem 0;
  width: 100%;
  border-collapse: collapse;
  font-size: 0.95rem;
}

.endi-markdown :deep(th),
.endi-markdown :deep(td) {
  border: 1px solid var(--p-surface-700, #334155);
  padding: 0.625rem 0.875rem;
  text-align: left;
}

.endi-markdown :deep(th) {
  background-color: var(--p-surface-900, #0f172a);
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
}
</style>
