interface McTuple {
  major: number;
  minor: number;
  patch: number;
}

const KNOWN_MAX_PATCH: Record<string, number> = {
  '1.21': 11,
  '1.20': 6,
  '1.19': 4,
  '1.18': 2,
  '1.17': 1,
  '1.16': 5,
  '1.15': 2,
  '1.14': 4,
  '1.13': 2,
  '1.12': 2,
  '26.1': 2,
};

function isValidMcMajorMinor(major: number, minor: number): boolean {
  return (major === 1 && minor >= 1) || (major >= 25 && major <= 40);
}

function parseStableMcTuple(raw: string): McTuple | null {
  const trimmed = raw.trim();
  const parts = trimmed.split('.');
  if (parts.length < 2 || parts.length > 3) return null;
  if (!parts.every((p) => /^\d+$/.test(p))) return null;

  const major = Number(parts[0]);
  const minor = Number(parts[1]);
  const patch = parts.length === 3 ? Number(parts[2]) : 0;

  if (!isValidMcMajorMinor(major, minor)) return null;
  return { major, minor, patch };
}

function parseWildcardFamily(raw: string): { major: number; minor: number } | null {
  const match = /^(\d+)\.(\d+)\.(?:x|X|\*)$/.exec(raw.trim());
  if (!match) return null;
  const major = Number(match[1]);
  const minor = Number(match[2]);
  if (!isValidMcMajorMinor(major, minor)) return null;
  return { major, minor };
}

function formatMcTuple(major: number, minor: number, patch: number): string {
  return patch === 0 ? `${major}.${minor}` : `${major}.${minor}.${patch}`;
}

function compareTuples(a: McTuple, b: McTuple): number {
  if (a.major !== b.major) return a.major - b.major;
  if (a.minor !== b.minor) return a.minor - b.minor;
  return a.patch - b.patch;
}

/**
 * Collapses a list of Minecraft versions into clean, newest-first display tags:
 * - Contiguous minor patches become ranges: `1.21.1, 1.21.2, 1.21.3, 1.21.4` -> `1.21.1-1.21.4`
 * - Complete release lines collapse to wildcards: `1.19..1.19.4` -> `1.19.x`
 * - Single versions stay exact: `1.20.1`, `26.3`
 * - Idempotent on already-collapsed tags and preserves any custom/unrecognized tags.
 */
export function formatMcVersionTags(versions: string[]): string[] {
  const families = new Map<string, { major: number; minor: number; patches: Set<number> }>();
  const wildcards = new Set<string>();
  const passthrough: string[] = [];

  const getFamily = (major: number, minor: number) => {
    const key = `${major}.${minor}`;
    let entry = families.get(key);
    if (!entry) {
      entry = { major, minor, patches: new Set<number>() };
      families.set(key, entry);
    }
    return entry;
  };

  for (const raw of versions) {
    const trimmed = raw.trim();
    if (!trimmed) continue;

    const wildcard = parseWildcardFamily(trimmed);
    if (wildcard) {
      const key = `${wildcard.major}.${wildcard.minor}`;
      wildcards.add(key);
      getFamily(wildcard.major, wildcard.minor);
      continue;
    }

    const dashIdx = trimmed.indexOf('-');
    if (dashIdx > 0) {
      const start = parseStableMcTuple(trimmed.slice(0, dashIdx));
      const end = parseStableMcTuple(trimmed.slice(dashIdx + 1));
      if (
        start &&
        end &&
        start.major === end.major &&
        start.minor === end.minor &&
        start.patch <= end.patch &&
        end.patch - start.patch <= 50
      ) {
        const entry = getFamily(start.major, start.minor);
        for (let p = start.patch; p <= end.patch; p += 1) {
          entry.patches.add(p);
        }
        continue;
      }
    }

    const tuple = parseStableMcTuple(trimmed);
    if (tuple) {
      getFamily(tuple.major, tuple.minor).patches.add(tuple.patch);
      continue;
    }

    if (!passthrough.includes(trimmed)) {
      passthrough.push(trimmed);
    }
  }

  const sortedFamilies = Array.from(families.entries()).sort(([, a], [, b]) => {
    if (a.major !== b.major) return b.major - a.major;
    return b.minor - a.minor;
  });

  const tags: string[] = [];

  for (const [key, family] of sortedFamilies) {
    const knownMax = KNOWN_MAX_PATCH[key];
    let isFullLine = wildcards.has(key);
    if (!isFullLine && knownMax !== undefined && knownMax >= 1 && family.patches.has(0)) {
      isFullLine = true;
      for (let p = 0; p <= knownMax; p += 1) {
        if (!family.patches.has(p)) {
          isFullLine = false;
          break;
        }
      }
    }

    if (isFullLine) {
      tags.push(`${family.major}.${family.minor}.x`);
      continue;
    }

    const sortedPatches = Array.from(family.patches).sort((a, b) => a - b);
    const runs: Array<[number, number]> = [];
    for (const p of sortedPatches) {
      const last = runs[runs.length - 1];
      if (last && p === last[1] + 1) {
        last[1] = p;
      } else {
        runs.push([p, p]);
      }
    }

    for (let i = runs.length - 1; i >= 0; i -= 1) {
      const [start, end] = runs[i]!;
      if (start === end) {
        tags.push(formatMcTuple(family.major, family.minor, start));
      } else {
        tags.push(
          `${formatMcTuple(family.major, family.minor, start)}-${formatMcTuple(family.major, family.minor, end)}`,
        );
      }
    }
  }

  return [...tags, ...passthrough];
}

/**
 * Checks whether a single stored version tag (e.g. `1.21.1-1.21.4`, `1.19.x`, `1.20.1`, `26.1.x`, `26.3`)
 * matches a sidebar filter value (e.g. `1.21`, `1.19`, `26.1`, `26`).
 */
export function versionTagMatchesFilter(tag: string, filterVersion: string): boolean {
  const cleanTag = tag.trim();
  const cleanFilter = filterVersion.trim();
  if (!cleanTag || !cleanFilter) return false;
  if (cleanTag === cleanFilter) return true;

  // Drop-year filter like "26" matches "26.x", "26.1", "26.1.x", "26.2", "26.3", etc.
  if (/^\d+$/.test(cleanFilter)) {
    const yearPrefix = `${cleanFilter}.`;
    if (cleanTag.startsWith(yearPrefix)) return true;
    const [startRaw, endRaw] = cleanTag.split('-').map((s) => s.trim());
    if (startRaw && endRaw) {
      const start = parseStableMcTuple(startRaw);
      const end = parseStableMcTuple(endRaw);
      const targetYear = Number(cleanFilter);
      if (start && end) {
        return start.major <= targetYear && targetYear <= end.major;
      }
    }
    return false;
  }

  // Standard major.minor filter like "1.21" or "26.1"
  const filterTuple = parseStableMcTuple(cleanFilter);
  if (!filterTuple) {
    return cleanTag.startsWith(`${cleanFilter}.`);
  }

  const wildcard = parseWildcardFamily(cleanTag);
  if (wildcard) {
    return wildcard.major === filterTuple.major && wildcard.minor === filterTuple.minor;
  }

  const dashIdx = cleanTag.indexOf('-');
  if (dashIdx > 0) {
    const start = parseStableMcTuple(cleanTag.slice(0, dashIdx));
    const end = parseStableMcTuple(cleanTag.slice(dashIdx + 1));
    if (start && end) {
      const startLine = start.major * 1000 + start.minor;
      const endLine = end.major * 1000 + end.minor;
      const filterLine = filterTuple.major * 1000 + filterTuple.minor;
      return startLine <= filterLine && filterLine <= endLine;
    }
  }

  const tagTuple = parseStableMcTuple(cleanTag);
  if (tagTuple) {
    return tagTuple.major === filterTuple.major && tagTuple.minor === filterTuple.minor;
  }

  return cleanTag.startsWith(`${cleanFilter}.`);
}

export function projectMatchesMcVersion(projectVersions: string[], filterVersion: string): boolean {
  return projectVersions.some((tag) => versionTagMatchesFilter(tag, filterVersion));
}

export function computeDisplayVersion(versions: string[]): string | null {
  const endpoints: McTuple[] = [];
  for (const raw of versions) {
    const trimmed = raw.trim();
    const wildcard = parseWildcardFamily(trimmed);
    if (wildcard) {
      const key = `${wildcard.major}.${wildcard.minor}`;
      endpoints.push({ major: wildcard.major, minor: wildcard.minor, patch: 0 });
      const knownMax = KNOWN_MAX_PATCH[key];
      if (knownMax !== undefined) {
        endpoints.push({ major: wildcard.major, minor: wildcard.minor, patch: knownMax });
      }
      continue;
    }
    const dashIdx = trimmed.indexOf('-');
    if (dashIdx > 0) {
      const start = parseStableMcTuple(trimmed.slice(0, dashIdx));
      const end = parseStableMcTuple(trimmed.slice(dashIdx + 1));
      if (start) endpoints.push(start);
      if (end) endpoints.push(end);
      continue;
    }
    const single = parseStableMcTuple(trimmed);
    if (single) endpoints.push(single);
  }

  if (endpoints.length === 0) return null;
  endpoints.sort(compareTuples);
  const first = endpoints[0]!;
  const last = endpoints[endpoints.length - 1]!;
  const firstLabel = formatMcTuple(first.major, first.minor, first.patch);
  const lastLabel = formatMcTuple(last.major, last.minor, last.patch);
  return firstLabel === lastLabel ? firstLabel : `${firstLabel} - ${lastLabel}`;
}
