import { requestBackend } from '@/scripts/data';
import { useUserStore } from '@/stores/user';
import { stripMarkupForWordCount } from '@/utils/text';
import type {
  AuthorUser,
  BlogPost,
  BlogPostInput,
  LatestRelease,
  ModLoader,
  Project,
  ProjectInput,
  ProjectLink,
  ProjectType,
  SyncSource,
} from '@/types/models';

const LIKED_POSTS_STORAGE_KEY = 'intelligence:liked-posts';

function isJsonResponse(response: Response): boolean {
  const ct = response.headers.get('content-type') ?? '';
  return ct.toLowerCase().includes('application/json');
}

export function slugify(input: string): string {
  return input
    .toLowerCase()
    .trim()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

export function estimateReadTime(markdown: string): number {
  const words = stripMarkupForWordCount(markdown).split(/\s+/).filter(Boolean).length;
  return Math.max(1, Math.ceil(words / 210));
}

export function projectToMarkdown(project: Project): string {
  if (project.bodyMarkdown && project.bodyMarkdown.trim().length > 0) {
    return project.bodyMarkdown;
  }
  return project.longDescription.join('\n\n');
}

export function blogPostToMarkdown(post: BlogPost): string {
  return post.bodyMarkdown ?? '';
}

function getAuthToken(): string {
  const userStore = useUserStore();
  return userStore.token || localStorage.getItem('token') || '';
}

// ============================================================================
// Likes
// ============================================================================

function getStoredLikedPostIds(): Set<string> {
  try {
    const raw = localStorage.getItem(LIKED_POSTS_STORAGE_KEY);
    if (!raw) return new Set();
    return new Set(JSON.parse(raw) as string[]);
  } catch {
    return new Set();
  }
}

function saveLikedPostIds(ids: Set<string>): void {
  try {
    localStorage.setItem(LIKED_POSTS_STORAGE_KEY, JSON.stringify(Array.from(ids)));
  } catch {
    // Ignore storage quota errors in private browsing
  }
}

export function isPostLiked(postId: string): boolean {
  return getStoredLikedPostIds().has(postId);
}

export function togglePostLike(postId: string, slug?: string): boolean {
  const liked = getStoredLikedPostIds();
  const nextLiked = !liked.has(postId);
  if (nextLiked) {
    liked.add(postId);
  } else {
    liked.delete(postId);
  }
  saveLikedPostIds(liked);

  const key = slug ?? postId;
  void requestBackend('POST', `posts/${encodeURIComponent(key)}/like`, {
    delta: nextLiked ? 1 : -1,
  }).catch(() => {
    // Ignore transient network errors
  });

  return nextLiked;
}

// ============================================================================
// Projects API
// ============================================================================

export async function fetchProjects(): Promise<Project[]> {
  try {
    const response = await requestBackend('GET', 'projects');
    if (response.ok && isJsonResponse(response)) {
      return (await response.json()) as Project[];
    }
  } catch {
    // Backend unavailable
  }
  return [];
}

export async function fetchProjectBySlug(slug: string): Promise<Project | undefined> {
  try {
    const response = await requestBackend('GET', `projects/${encodeURIComponent(slug)}`);
    if (response.ok && isJsonResponse(response)) {
      return (await response.json()) as Project;
    }
  } catch {
    // Backend unavailable
  }
  return undefined;
}

export async function saveProject(
  input: ProjectInput,
  existingSlug?: string,
): Promise<Project> {
  const normalizedSlug = slugify(input.slug?.trim() || input.title);
  const payload: ProjectInput = {
    ...input,
    slug: normalizedSlug,
    updatedAt: input.updatedAt || new Date().toISOString().slice(0, 10),
  };

  const token = getAuthToken();
  const method = existingSlug ? 'PUT' : 'POST';
  const endpoint = existingSlug ? `projects/${encodeURIComponent(existingSlug)}` : 'projects';
  const response = await requestBackend(method, endpoint, payload, token);
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Failed to save project (HTTP ${response.status})`);
  }
  return (await response.json()) as Project;
}

export async function fetchAuthorUsers(): Promise<AuthorUser[]> {
  const token = getAuthToken();
  if (!token) return [];
  try {
    const response = await requestBackend('GET', 'users/authors', null, token);
    if (response.ok && isJsonResponse(response)) {
      return (await response.json()) as AuthorUser[];
    }
  } catch {
    // Backend unavailable
  }
  return [];
}

export async function updateProjectAuthor(
  slugOrId: string,
  authorId: string,
): Promise<Project> {
  const token = getAuthToken();
  const response = await requestBackend(
    'PATCH',
    `projects/${encodeURIComponent(slugOrId)}/author`,
    { authorId: authorId.trim() },
    token,
  );
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Failed to update project author (HTTP ${response.status})`);
  }
  return (await response.json()) as Project;
}

export async function deleteProject(slugOrId: string): Promise<void> {
  const token = getAuthToken();
  const response = await requestBackend(
    'DELETE',
    `projects/${encodeURIComponent(slugOrId)}`,
    null,
    token,
  );
  if (!response.ok) {
    throw new Error(`Failed to delete project (HTTP ${response.status})`);
  }
}

// ============================================================================
// Release & Download Sync
// ============================================================================

export interface SyncFields {
  description: boolean;
  titleAndSummary: boolean;
  releases: boolean;
  downloads: boolean;
  icon: boolean;
}

export interface SyncedReleaseResult {
  title?: string;
  shortDescription?: string;
  bodyMarkdown?: string;
  icon?: string;
  latestVersion: string;
  createdAt?: string;
  updatedAt: string;
  downloads?: string;
  minecraftVersions?: string[];
  displayVersion?: string;
  modLoaders?: ModLoader[];
  license?: string;
  latestRelease?: LatestRelease;
}

export async function syncAllProjects(
  source: SyncSource = 'auto',
): Promise<{ synced: number; skipped: number; failed: number }> {
  const token = getAuthToken();
  const response = await requestBackend(
    'POST',
    `projects/sync?source=${encodeURIComponent(source)}`,
    null,
    token,
  );
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Bulk sync failed (HTTP ${response.status})`);
  }
  return (await response.json()) as { synced: number; skipped: number; failed: number };
}

export async function syncProjectRelease(
  links: ProjectLink[],
  existingSlug?: string,
  source: SyncSource = 'auto',
  options?: { title?: string; curseforgeToken?: string; fields?: SyncFields },
): Promise<SyncedReleaseResult> {
  const token = getAuthToken();
  if (existingSlug) {
    const response = await requestBackend(
      'POST',
      `projects/${encodeURIComponent(existingSlug)}/sync?source=${encodeURIComponent(source)}`,
      {
        links,
        source,
        ...(options?.curseforgeToken ? { curseforgeToken: options.curseforgeToken } : {}),
        ...(options?.fields ? { fields: options.fields } : {}),
      },
      token,
    );
    if (!response.ok) {
      const errText = await response.text().catch(() => '');
      throw new Error(errText || `Sync failed (HTTP ${response.status})`);
    }
    const updated = (await response.json()) as Project;
    return {
      title: updated.title,
      shortDescription: updated.shortDescription,
      bodyMarkdown: updated.bodyMarkdown,
      icon: updated.icon,
      latestVersion: updated.latestVersion,
      createdAt: updated.createdAt,
      updatedAt: updated.updatedAt,
      downloads: updated.downloads,
      minecraftVersions: updated.minecraftVersions,
      displayVersion: updated.displayVersion,
      modLoaders: updated.modLoaders,
      license: updated.license,
      latestRelease: updated.latestRelease,
    };
  }

  const previewRes = await requestBackend(
    'POST',
    'projects/preview-sync',
    {
      title: options?.title,
      links,
      source,
      ...(options?.curseforgeToken ? { curseforgeToken: options.curseforgeToken } : {}),
      ...(options?.fields ? { fields: options.fields } : {}),
    },
    token,
  );
  if (!previewRes.ok) {
    const errText = await previewRes.text().catch(() => '');
    throw new Error(errText || `Sync failed (HTTP ${previewRes.status})`);
  }
  return (await previewRes.json()) as SyncedReleaseResult;
}

export interface ModrinthProjectImport {
  title: string;
  slug: string;
  shortDescription: string;
  bodyMarkdown: string;
  type: ProjectType;
  minecraftVersions: string[];
  displayVersion: string;
  modLoaders: ModLoader[];
  icon: string;
  iconImported: boolean;
  downloads: string;
  latestVersion: string;
  createdAt: string;
  updatedAt: string;
  license: string;
  links: ProjectLink[];
  latestRelease?: LatestRelease;
}

export async function importProjectFromModrinth(
  urlOrSlug: string,
): Promise<ModrinthProjectImport> {
  const token = getAuthToken();
  const response = await requestBackend(
    'POST',
    'projects/import/modrinth',
    { urlOrSlug: urlOrSlug.trim() },
    token,
  );
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Modrinth import failed (HTTP ${response.status})`);
  }
  return (await response.json()) as ModrinthProjectImport;
}

// ============================================================================
// Blog Posts API
// ============================================================================

export async function fetchBlogPosts(): Promise<BlogPost[]> {
  try {
    const response = await requestBackend('GET', 'posts');
    if (response.ok && isJsonResponse(response)) {
      return (await response.json()) as BlogPost[];
    }
  } catch {
    // Backend unavailable
  }
  return [];
}

export async function fetchBlogPostBySlug(slug: string): Promise<BlogPost | undefined> {
  try {
    const response = await requestBackend('GET', `posts/${encodeURIComponent(slug)}`);
    if (response.ok && isJsonResponse(response)) {
      return (await response.json()) as BlogPost;
    }
  } catch {
    // Backend unavailable
  }
  return undefined;
}

export async function saveBlogPost(
  input: BlogPostInput,
  existingSlug?: string,
): Promise<BlogPost> {
  const normalizedSlug = slugify(input.slug?.trim() || input.title);
  const readTimeMinutes =
    input.readTimeMinutes && input.readTimeMinutes > 0
      ? input.readTimeMinutes
      : estimateReadTime(input.bodyMarkdown);

  const payload: BlogPostInput = {
    ...input,
    slug: normalizedSlug,
    thumbnailImage: input.thumbnailImage || input.coverImage,
    publishedAt: input.publishedAt || new Date().toISOString().slice(0, 10),
    readTimeMinutes,
  };

  const token = getAuthToken();
  const method = existingSlug ? 'PUT' : 'POST';
  const endpoint = existingSlug ? `posts/${encodeURIComponent(existingSlug)}` : 'posts';
  const response = await requestBackend(method, endpoint, payload, token);
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Failed to save blog post (HTTP ${response.status})`);
  }
  return (await response.json()) as BlogPost;
}

export async function deleteBlogPost(slugOrId: string): Promise<void> {
  const token = getAuthToken();
  const response = await requestBackend(
    'DELETE',
    `posts/${encodeURIComponent(slugOrId)}`,
    null,
    token,
  );
  if (!response.ok) {
    throw new Error(`Failed to delete blog post (HTTP ${response.status})`);
  }
}

// ============================================================================
// Media Upload API
// ============================================================================

export async function uploadMediaFile(file: File): Promise<string> {
  const token = getAuthToken();
  const headers: Record<string, string> = {
    'Content-Type': file.type || 'image/png',
  };
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }
  const response = await fetch('/api/v1/media', {
    method: 'POST',
    headers,
    body: file,
  });
  if (!response.ok) {
    const errText = await response.text().catch(() => '');
    throw new Error(errText || `Upload failed (HTTP ${response.status})`);
  }
  const data = (await response.json()) as { url: string };
  return data.url;
}
