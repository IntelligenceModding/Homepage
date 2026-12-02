export function stripMarkupForWordCount(source: string): string {
  return source
    .replace(/<!--[\s\S]*?-->/g, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&nbsp;/gi, ' ')
    .replace(/&[a-z#0-9]+;/gi, ' ')
    .trim();
}

export function sizedAvatarUrl(src: string, size: number): string {
  if (!src.startsWith('https://avatars.githubusercontent.com/')) {
    return src;
  }
  try {
    const url = new URL(src);
    url.searchParams.set('s', String(size));
    return url.toString();
  } catch {
    return src;
  }
}
