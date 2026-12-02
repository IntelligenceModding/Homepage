import { Marked } from 'marked';
import DOMPurify from 'dompurify';

const HTML_TOKEN_RE =
  /(<!--[\s\S]*?-->|<\/?[a-zA-Z][a-zA-Z0-9-]*(?:\s+(?:[^"'<>]|"[^"]*"|'[^']*')*)?\/?>)/g;
const RAW_HTML_INLINE_SKIP_TAGS = new Set(['pre', 'code', 'script', 'style', 'a']);

const markdownParser = new Marked({
  gfm: true,
  breaks: true,
});

function renderHtmlBlockWithInlineMarkdown(html: string): string {
  const parts = html.split(HTML_TOKEN_RE);
  let skipDepth = 0;

  return parts
    .map((part, idx) => {
      if (!part) return '';

      if (idx % 2 === 1) {
        if (!part.startsWith('<!--')) {
          const closeMatch = /^<\/([a-zA-Z][a-zA-Z0-9-]*)/.exec(part);
          const openMatch = /^<([a-zA-Z][a-zA-Z0-9-]*)/.exec(part);
          if (closeMatch && RAW_HTML_INLINE_SKIP_TAGS.has(closeMatch[1]!.toLowerCase())) {
            skipDepth = Math.max(0, skipDepth - 1);
          } else if (
            openMatch &&
            !part.endsWith('/>') &&
            RAW_HTML_INLINE_SKIP_TAGS.has(openMatch[1]!.toLowerCase())
          ) {
            skipDepth += 1;
          }
        }
        return part;
      }

      if (skipDepth > 0 || /^\s*$/.test(part)) {
        return part;
      }

      const leading = /^\s*/.exec(part)?.[0] ?? '';
      const trailing = /\s*$/.exec(part)?.[0] ?? '';
      const core = part.slice(leading.length, part.length - trailing.length);
      if (!core) return part;

      const rendered = markdownParser.parseInline(core, { async: false });
      return `${leading}${typeof rendered === 'string' ? rendered : core}${trailing}`;
    })
    .join('');
}

markdownParser.use({
  renderer: {
    html(token) {
      if (!token.block) return token.text;
      return renderHtmlBlockWithInlineMarkdown(token.text);
    },
  },
});

const EXTRA_ALLOWED_TAGS = [
  'details',
  'summary',
  'center',
  'picture',
  'source',
  'figure',
  'figcaption',
  'video',
  'audio',
  'mark',
  'kbd',
  'sub',
  'sup',
  'del',
  'ins',
  'small',
  'abbr',
  'cite',
  'q',
  'dl',
  'dt',
  'dd',
  'colgroup',
  'col',
  'caption',
  'thead',
  'tbody',
  'tfoot',
  'section',
  'article',
  'aside',
  'header',
  'footer',
  'iframe',
];

const EXTRA_ALLOWED_ATTRS = [
  'align',
  'valign',
  'width',
  'height',
  'style',
  'class',
  'id',
  'title',
  'alt',
  'href',
  'src',
  'srcset',
  'sizes',
  'media',
  'target',
  'rel',
  'open',
  'colspan',
  'rowspan',
  'border',
  'cellpadding',
  'cellspacing',
  'start',
  'reversed',
  'type',
  'controls',
  'loop',
  'muted',
  'playsinline',
  'poster',
  'loading',
  'decoding',
  'dir',
  'lang',
  'allow',
  'allowfullscreen',
  'frameborder',
  'referrerpolicy',
];

const FORBIDDEN_TAGS = [
  'script',
  'style',
  'object',
  'embed',
  'form',
  'input',
  'textarea',
  'select',
  'button',
  'meta',
  'link',
  'base',
];

const YOUTUBE_EMBED_SRC_RE =
  /^https:\/\/(?:www\.)?(?:youtube\.com|youtube-nocookie\.com)\/embed\/([A-Za-z0-9_-]{6,32})(?:[?#].*)?$/;

const ALLOWED_STYLE_PROPERTIES = new Set([
  'align-content',
  'align-items',
  'align-self',
  'aspect-ratio',
  'background',
  'background-color',
  'border',
  'border-bottom',
  'border-collapse',
  'border-color',
  'border-left',
  'border-radius',
  'border-right',
  'border-spacing',
  'border-style',
  'border-top',
  'border-width',
  'box-shadow',
  'box-sizing',
  'clear',
  'color',
  'column-gap',
  'display',
  'flex',
  'flex-basis',
  'flex-direction',
  'flex-grow',
  'flex-shrink',
  'flex-wrap',
  'float',
  'font-family',
  'font-size',
  'font-style',
  'font-weight',
  'gap',
  'grid-column',
  'grid-row',
  'grid-template-columns',
  'grid-template-rows',
  'height',
  'justify-content',
  'justify-items',
  'justify-self',
  'letter-spacing',
  'line-height',
  'list-style',
  'list-style-type',
  'margin',
  'margin-block',
  'margin-bottom',
  'margin-inline',
  'margin-left',
  'margin-right',
  'margin-top',
  'max-height',
  'max-width',
  'min-height',
  'min-width',
  'object-fit',
  'object-position',
  'opacity',
  'overflow',
  'overflow-x',
  'overflow-y',
  'padding',
  'padding-block',
  'padding-bottom',
  'padding-inline',
  'padding-left',
  'padding-right',
  'padding-top',
  'place-items',
  'row-gap',
  'text-align',
  'text-decoration',
  'text-transform',
  'vertical-align',
  'white-space',
  'width',
  'word-break',
]);

const ALLOWED_DISPLAY_VALUES = new Set([
  'block',
  'inline',
  'inline-block',
  'flex',
  'inline-flex',
  'grid',
  'inline-grid',
  'table',
  'table-cell',
  'table-row',
  'none',
  'contents',
]);

const UNSAFE_CSS_VALUE_RE = /url\s*\(|expression\s*\(|javascript:|vbscript:|data:|@import|-moz-binding|behavior\s*:/i;

export function toCssDimension(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (/^\d+(\.\d+)?$/.test(trimmed)) {
    return `${trimmed}px`;
  }
  if (/^\d+(\.\d+)?(px|%|rem|em|vw|vh|ch)$/i.test(trimmed)) {
    return trimmed;
  }
  return null;
}

export function sanitizeInlineStyle(rawStyle: string): string {
  const safeDeclarations: string[] = [];

  for (const part of rawStyle.split(';')) {
    const colonIndex = part.indexOf(':');
    if (colonIndex === -1) continue;

    const prop = part.slice(0, colonIndex).trim().toLowerCase();
    const val = part.slice(colonIndex + 1).trim();

    if (!prop || !val) continue;
    if (!ALLOWED_STYLE_PROPERTIES.has(prop)) continue;
    if (UNSAFE_CSS_VALUE_RE.test(val)) continue;
    if (prop === 'display' && !ALLOWED_DISPLAY_VALUES.has(val.toLowerCase())) continue;

    safeDeclarations.push(`${prop}: ${val}`);
  }

  return safeDeclarations.join('; ');
}

function applyPostSanitizeAttributes(node: Element): void {
  if (!(node instanceof HTMLElement)) return;

  if (node.hasAttribute('style')) {
    const cleaned = sanitizeInlineStyle(node.getAttribute('style') ?? '');
    if (cleaned) {
      node.setAttribute('style', cleaned);
    } else {
      node.removeAttribute('style');
    }
  }

  const tag = node.tagName;

  if (tag === 'IMG' || tag === 'VIDEO') {
    const cssWidth = toCssDimension(node.getAttribute('width'));
    const cssHeight = toCssDimension(node.getAttribute('height'));

    if (cssWidth && !node.style.width) {
      node.style.width = cssWidth;
      if (!cssHeight && !node.style.height) {
        node.style.height = 'auto';
      }
    }

    if (cssHeight && !node.style.height) {
      node.style.height = cssHeight;
      if (!cssWidth && !node.style.width) {
        node.style.width = 'auto';
      }
      if (!node.style.objectFit) {
        node.style.objectFit = 'contain';
      }
    }

    if (tag === 'IMG' && !node.getAttribute('loading')) {
      node.setAttribute('loading', 'lazy');
    }
  }

  if (tag === 'IFRAME') {
    const rawSrc = node.getAttribute('src')?.trim() ?? '';
    const match = YOUTUBE_EMBED_SRC_RE.exec(rawSrc);
    if (!match) {
      node.remove();
      return;
    }

    node.setAttribute('src', `https://www.youtube-nocookie.com/embed/${match[1]}`);
    node.setAttribute('loading', 'lazy');
    node.setAttribute('referrerpolicy', 'strict-origin-when-cross-origin');
    node.setAttribute(
      'allow',
      'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share',
    );
    node.setAttribute('allowfullscreen', '');
    node.removeAttribute('frameborder');
    if (!node.getAttribute('title')) {
      node.setAttribute('title', 'YouTube video player');
    }
    return;
  }

  if (tag === 'A') {
    const href = node.getAttribute('href')?.trim() ?? '';
    const isExternal = /^https?:\/\//i.test(href);
    const currentTarget = node.getAttribute('target');

    if (isExternal && currentTarget !== '_self') {
      node.setAttribute('target', '_blank');
      node.setAttribute('rel', 'noopener noreferrer');
    } else if (currentTarget === '_blank') {
      node.setAttribute('rel', 'noopener noreferrer');
    }
  }
}

export function renderMarkdownHtml(source: string): string {
  const raw = source?.trim();
  if (!raw) return '';

  const parsed = markdownParser.parse(raw, { async: false });
  const html = typeof parsed === 'string' ? parsed : '';

  DOMPurify.addHook('afterSanitizeAttributes', applyPostSanitizeAttributes);
  try {
    return DOMPurify.sanitize(html, {
      USE_PROFILES: { html: true },
      ADD_TAGS: EXTRA_ALLOWED_TAGS,
      ADD_ATTR: EXTRA_ALLOWED_ATTRS,
      FORBID_TAGS: FORBIDDEN_TAGS,
      FORBID_ATTR: ['srcdoc'],
    });
  } finally {
    DOMPurify.removeHook('afterSanitizeAttributes');
  }
}

export { stripMarkupForWordCount } from '@/utils/text';

export interface HtmlImageConfig {
  src: string;
  alt: string;
  width: string;
  height: string;
  href: string;
  align: '' | 'center' | 'left' | 'right';
  style: string;
}

export interface DetectedHtmlImage {
  start: number;
  end: number;
  config: HtmlImageConfig;
}

function escapeHtmlAttr(value: string): string {
  return value.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

function extractAttr(tag: string, name: string): string {
  const regex = new RegExp(`\\b${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)'|([^\\s>]+))`, 'i');
  const match = tag.match(regex);
  return (match?.[1] ?? match?.[2] ?? match?.[3] ?? '').trim();
}

export function detectHtmlImageAtCursor(source: string, cursorPos: number): DetectedHtmlImage | null {
  const imgRegex = /<img\b[^>]*>/gi;
  let match: RegExpExecArray | null;

  while ((match = imgRegex.exec(source)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (cursorPos >= start && cursorPos <= end) {
      const tag = match[0];
      const alignRaw = extractAttr(tag, 'align').toLowerCase();
      const align: HtmlImageConfig['align'] =
        alignRaw === 'center' || alignRaw === 'left' || alignRaw === 'right' ? alignRaw : '';

      return {
        start,
        end,
        config: {
          src: extractAttr(tag, 'src'),
          alt: extractAttr(tag, 'alt'),
          width: extractAttr(tag, 'width'),
          height: extractAttr(tag, 'height'),
          href: '',
          align,
          style: extractAttr(tag, 'style'),
        },
      };
    }
  }

  return null;
}

export function buildHtmlImageMarkup(config: HtmlImageConfig, inlineOnly = false): string {
  const attrs: string[] = [];
  if (config.src.trim()) attrs.push(`src="${escapeHtmlAttr(config.src.trim())}"`);
  attrs.push(`alt="${escapeHtmlAttr(config.alt.trim())}"`);
  if (config.width.trim()) attrs.push(`width="${escapeHtmlAttr(config.width.trim())}"`);
  if (config.height.trim()) attrs.push(`height="${escapeHtmlAttr(config.height.trim())}"`);
  if (config.style.trim()) attrs.push(`style="${escapeHtmlAttr(config.style.trim())}"`);

  const imgTag = `<img ${attrs.join(' ')}>`;
  if (inlineOnly) {
    return imgTag;
  }

  const href = config.href.trim();
  const inner = href
    ? `<a href="${escapeHtmlAttr(href)}">\n    ${imgTag}\n  </a>`
    : imgTag;

  if (config.align) {
    if (href) {
      return `<p align="${config.align}">\n  ${inner}\n</p>`;
    }
    return `<p align="${config.align}">\n  ${imgTag}\n</p>`;
  }

  return href ? `<a href="${escapeHtmlAttr(href)}">\n  ${imgTag}\n</a>` : imgTag;
}
