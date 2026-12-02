<script setup lang="ts">
import { computed } from 'vue';
import { renderMarkdownHtml } from '@/utils/markdown';

const props = withDefaults(
  defineProps<{
    source: string;
    variant?: 'article' | 'project';
  }>(),
  {
    variant: 'project',
  },
);

const renderedHtml = computed(() => renderMarkdownHtml(props.source));
</script>

<template>
  <div
    class="markdown-content"
    :class="variant === 'article' ? 'markdown-content--article' : 'markdown-content--project'"
    v-html="renderedHtml"
  />
</template>

<style scoped>
.markdown-content {
  color: color-mix(in srgb, var(--p-surface-50, #f8fafc) 92%, transparent);
  line-height: 1.7;
  word-break: break-word;
}

.markdown-content--project {
  font-size: 1.0625rem;
}

.markdown-content--article {
  font-size: 1.25rem;
}

@media (min-width: 1024px) {
  .markdown-content--article {
    font-size: 1.375rem;
  }
}

.markdown-content :deep(> *:first-child) {
  margin-top: 0;
}

.markdown-content :deep(> *:last-child) {
  margin-bottom: 0;
}

/* Alignment helpers for HTML align attribute and <center> */
.markdown-content :deep([align='center']),
.markdown-content :deep(center) {
  text-align: center;
}

.markdown-content :deep([align='right']) {
  text-align: right;
}

.markdown-content :deep([align='left']) {
  text-align: left;
}

.markdown-content :deep([align='justify']) {
  text-align: justify;
}

.markdown-content :deep([valign='top']) {
  vertical-align: top;
}

.markdown-content :deep([valign='middle']) {
  vertical-align: middle;
}

.markdown-content :deep([valign='bottom']) {
  vertical-align: bottom;
}

.markdown-content :deep(p) {
  margin: 1rem 0;
}

.markdown-content :deep(h1),
.markdown-content :deep(h2),
.markdown-content :deep(h3),
.markdown-content :deep(h4),
.markdown-content :deep(h5),
.markdown-content :deep(h6) {
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
  line-height: 1.25;
  margin-top: 2rem;
  margin-bottom: 0.75rem;
}

.markdown-content :deep(h1) {
  font-size: 2rem;
}

.markdown-content :deep(h2) {
  font-size: 1.625rem;
}

.markdown-content :deep(h3) {
  font-size: 1.3125rem;
}

.markdown-content :deep(h4) {
  font-size: 1.125rem;
}

.markdown-content :deep(h5) {
  font-size: 1rem;
}

.markdown-content :deep(h6) {
  font-size: 0.9375rem;
  color: var(--p-surface-300, #cbd5e1);
}

.markdown-content :deep(a) {
  color: var(--p-surface-50, #f8fafc);
  text-decoration: underline;
  text-decoration-color: var(--p-sky-800, #075985);
  text-underline-offset: 4px;
  transition: color 150ms ease, opacity 150ms ease;
}

.markdown-content :deep(a:hover) {
  color: var(--p-surface-200, #e2e8f0);
}

.markdown-content :deep(a:has(> img)) {
  display: inline-block;
  text-decoration: none;
  vertical-align: middle;
}

.markdown-content :deep(a:has(> img):hover) {
  opacity: 0.9;
}

.markdown-content :deep(strong),
.markdown-content :deep(b) {
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
}

.markdown-content :deep(u) {
  text-decoration: underline;
  text-underline-offset: 3px;
}

.markdown-content :deep(del),
.markdown-content :deep(s) {
  text-decoration: line-through;
  opacity: 0.75;
}

.markdown-content :deep(small) {
  font-size: 0.875em;
  color: var(--p-surface-300, #cbd5e1);
}

.markdown-content :deep(sub),
.markdown-content :deep(sup) {
  font-size: 0.82em;
  line-height: 0;
  position: relative;
  vertical-align: baseline;
}

.markdown-content :deep(sub) {
  bottom: -0.22em;
}

.markdown-content :deep(sup) {
  top: -0.45em;
}

/* Standalone <sub> captions commonly used under images */
.markdown-content :deep(p > sub:only-child) {
  display: inline-block;
  bottom: 0;
  line-height: 1.5;
  font-size: 0.875em;
  color: var(--p-surface-400, #94a3b8);
}

.markdown-content :deep(mark) {
  border-radius: 0.25rem;
  background-color: color-mix(in srgb, var(--p-violet-800, #5b21b6) 45%, transparent);
  padding: 0.05em 0.35em;
  color: var(--p-surface-50, #f8fafc);
}

.markdown-content :deep(kbd) {
  border-radius: 0.375rem;
  border: 1px solid var(--p-surface-600, #475569);
  border-bottom-width: 2px;
  background-color: var(--p-surface-900, #0f172a);
  padding: 0.1rem 0.45rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.82em;
  color: var(--p-surface-100, #f1f5f9);
}

.markdown-content :deep(ul),
.markdown-content :deep(ol) {
  margin: 1rem 0;
  padding-left: 1.5rem;
}

.markdown-content :deep([align='center'] ul),
.markdown-content :deep([align='center'] ol),
.markdown-content :deep(center ul),
.markdown-content :deep(center ol) {
  display: inline-block;
  text-align: left;
}

.markdown-content :deep(ul) {
  list-style-type: disc;
}

.markdown-content :deep(ol) {
  list-style-type: decimal;
}

.markdown-content :deep(li) {
  margin: 0.375rem 0;
  color: var(--p-surface-200, #e2e8f0);
}

.markdown-content :deep(dl) {
  margin: 1rem 0;
}

.markdown-content :deep(dt) {
  font-weight: 600;
  color: var(--p-surface-50, #f8fafc);
  margin-top: 0.75rem;
}

.markdown-content :deep(dd) {
  margin-left: 1.25rem;
  color: var(--p-surface-200, #e2e8f0);
}

.markdown-content :deep(blockquote) {
  margin: 1.5rem 0;
  border-left: 4px solid var(--p-violet-800, #5b21b6);
  border-radius: 0 1rem 1rem 0;
  background-color: var(--p-surface-800, #1e293b);
  padding: 1rem 1.25rem;
  color: var(--p-surface-200, #e2e8f0);
  font-style: italic;
  text-align: left;
}

.markdown-content :deep(code) {
  border-radius: 0.375rem;
  background-color: var(--p-surface-900, #0f172a);
  border: 1px solid var(--p-surface-700, #334155);
  padding: 0.125rem 0.4rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.875em;
  color: var(--p-surface-200, #e2e8f0);
}

.markdown-content :deep(pre) {
  margin: 1.5rem 0;
  overflow-x: auto;
  border-radius: 1rem;
  border: 1px solid var(--p-surface-700, #334155);
  background-color: var(--p-surface-900, #0f172a);
  padding: 1rem 1.25rem;
  text-align: left;
}

.markdown-content :deep(pre code) {
  border: 0;
  background: transparent;
  padding: 0;
  font-size: 0.875rem;
  line-height: 1.6;
}

.markdown-content :deep(hr) {
  margin: 2rem 0;
  border: 0;
  border-top: 1px solid var(--p-surface-700, #334155);
}

/* Images: preserve HTML width/height/alignment and inline badges */
.markdown-content :deep(img) {
  display: inline-block;
  max-width: 100%;
  height: auto;
  vertical-align: middle;
}

.markdown-content--project :deep(img) {
  margin: 0.25rem 0;
}

/* Preserve full-bleed editorial image look for plain Markdown images in blog articles */
.markdown-content--article :deep(p > img:only-child:not([width]):not([height]):not([style])) {
  display: block;
  margin: 1.5rem 0;
  max-height: 36rem;
  width: 100%;
  border-radius: 1.5rem;
  object-fit: cover;
}

.markdown-content :deep(figure) {
  margin: 1.5rem 0;
}

.markdown-content :deep(figcaption) {
  margin-top: 0.5rem;
  font-size: 0.875rem;
  color: var(--p-surface-400, #94a3b8);
}

.markdown-content :deep(video),
.markdown-content :deep(audio) {
  display: inline-block;
  max-width: 100%;
  margin: 1rem 0;
  border-radius: 1rem;
}

.markdown-content :deep(iframe) {
  display: block;
  width: min(100%, 42rem);
  aspect-ratio: 16 / 9;
  height: auto;
  margin: 1rem auto;
  border: 1px solid var(--p-surface-700, #334155);
  border-radius: 1rem;
  background-color: var(--p-surface-900, #0f172a);
}

/* Tables with HTML align support */
.markdown-content :deep(table) {
  margin: 1.5rem 0;
  width: 100%;
  max-width: 100%;
  border-collapse: collapse;
  font-size: 0.95rem;
  overflow-x: auto;
}

.markdown-content :deep(table[align='center']),
.markdown-content :deep([align='center'] > table),
.markdown-content :deep(center > table) {
  margin-left: auto;
  margin-right: auto;
  width: auto;
  max-width: 100%;
}

.markdown-content :deep(table[align='right']) {
  margin-left: auto;
  width: auto;
  max-width: 100%;
}

.markdown-content :deep(th),
.markdown-content :deep(td) {
  border: 1px solid var(--p-surface-700, #334155);
  padding: 0.625rem 0.875rem;
  text-align: left;
}

.markdown-content :deep(th[align='center']),
.markdown-content :deep(td[align='center']),
.markdown-content :deep(tr[align='center'] > th),
.markdown-content :deep(tr[align='center'] > td) {
  text-align: center;
}

.markdown-content :deep(th[align='right']),
.markdown-content :deep(td[align='right']),
.markdown-content :deep(tr[align='right'] > th),
.markdown-content :deep(tr[align='right'] > td) {
  text-align: right;
}

.markdown-content :deep(th[align='left']),
.markdown-content :deep(td[align='left']),
.markdown-content :deep(tr[align='left'] > th),
.markdown-content :deep(tr[align='left'] > td) {
  text-align: left;
}

.markdown-content :deep(th) {
  background-color: var(--p-surface-900, #0f172a);
  color: var(--p-surface-50, #f8fafc);
  font-weight: 600;
}

/* Collapsible <details> / <summary> sections */
.markdown-content :deep(details) {
  margin: 1rem 0;
  border-radius: 1rem;
  border: 1px solid var(--p-surface-700, #334155);
  background-color: color-mix(in srgb, var(--p-surface-900, #0f172a) 72%, transparent);
  padding: 0.875rem 1.25rem;
  transition: border-color 150ms ease;
}

.markdown-content :deep(details[open]) {
  border-color: color-mix(in srgb, var(--p-violet-800, #5b21b6) 75%, var(--p-surface-700, #334155));
  padding-bottom: 1.125rem;
}

.markdown-content :deep(summary) {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: pointer;
  font-weight: 600;
  color: var(--p-surface-50, #f8fafc);
  list-style: none;
  user-select: none;
}

.markdown-content :deep([align='center'] details > summary),
.markdown-content :deep(center details > summary) {
  justify-content: center;
}

.markdown-content :deep(summary::-webkit-details-marker) {
  display: none;
}

.markdown-content :deep(summary::before) {
  content: '▸';
  display: inline-block;
  font-size: 0.85em;
  color: var(--p-surface-400, #94a3b8);
  transition: transform 150ms ease, color 150ms ease;
}

.markdown-content :deep(details[open] > summary::before) {
  transform: rotate(90deg);
  color: var(--p-violet-400, #a78bfa);
}

.markdown-content :deep(details[open] > summary) {
  margin-bottom: 0.75rem;
  padding-bottom: 0.75rem;
  border-bottom: 1px solid var(--p-surface-700, #334155);
}

.markdown-content :deep(details > summary + br) {
  display: none;
}
</style>
