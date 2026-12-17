<script setup lang="ts">
import {computed, onMounted, reactive, ref, watch} from 'vue';
import {useRoute, useRouter} from 'vue-router';
import {useToast} from 'primevue/usetoast';
import SiteNavbar from '@/components/SiteNavbar.vue';
import MarkdownEditor from '@/components/MarkdownEditor.vue';
import ProjectSyncMenu from '@/components/ProjectSyncMenu.vue';
import ThemedSelect, {type SelectOption} from '@/components/ThemedSelect.vue';
import {
  BLOG_CATEGORIES,
  MC_VERSIONS,
  MOD_LOADERS,
  PROJECT_TYPE_OPTIONS,
} from '@/data/catalogConstants';
import {computeDisplayVersion, formatMcVersionTags} from '@/utils/mcVersions';
import {sizedAvatarUrl} from '@/utils/text';
import {
  blogPostToMarkdown,
  deleteBlogPost,
  deleteProject,
  fetchAuthorUsers,
  fetchBlogPosts,
  fetchProjects,
  importProjectFromModrinth,
  projectToMarkdown,
  saveBlogPost,
  saveProject,
  slugify,
  syncAllProjects,
  syncProjectRelease,
  type SyncFields,
  updateProjectAuthor,
  uploadMediaFile,
} from '@/services/contentService';
import {useUserStore} from '@/stores/user';
import type {
  AuthorUser,
  BlogCategory,
  BlogPost,
  LatestRelease,
  ModLoader,
  Project,
  ProjectLink,
  ProjectType,
  SyncSource,
} from '@/types/models';

defineOptions({name: 'ContentStudioPage'});

const route = useRoute();
const router = useRouter();
const toast = useToast();
const userStore = useUserStore();

const activeTab = ref<'projects' | 'posts'>('projects');
const isLoading = ref(true);
const isSaving = ref(false);
const isSavingAuthor = ref(false);
const isSyncingRelease = ref(false);
const isSyncingAll = ref(false);
const showModrinthImport = ref(false);
const modrinthImportInput = ref('');
const isImportingModrinth = ref(false);
const showProjectTokenInput = ref(false);
const syncSource = ref<SyncSource>('auto');
const syncFields = ref<SyncFields>({
  description: false,
  titleAndSummary: false,
  releases: true,
  downloads: true,
  icon: false,
});
const isDeleting = ref(false);
const confirmDelete = ref(false);
const listSearch = ref('');

const projects = ref<Project[]>([]);
const posts = ref<BlogPost[]>([]);
const authors = ref<AuthorUser[]>([]);

const editingProjectSlug = ref<string | null>(null);
const editingPostSlug = ref<string | null>(null);
const slugTouched = ref(false);

const mcVersionPresets: string[] = MC_VERSIONS.filter((v) => v.includes('.')).map((v) =>
  v.startsWith('1.') || v === '26.1' ? `${v}.x` : v,
);
const modLoaders = MOD_LOADERS;
const customMcVersionInput = ref('');

function addCustomMcVersions(): void {
  const entries = customMcVersionInput.value
    .split(/[,;\n]+/)
    .map((s) => s.trim().replace(/\s*-\s*/g, '-'))
    .filter(Boolean);
  if (entries.length === 0) return;

  projectForm.minecraftVersions = formatMcVersionTags([
    ...projectForm.minecraftVersions,
    ...entries,
  ]);
  customMcVersionInput.value = '';
  const computedDisplay = computeDisplayVersion(projectForm.minecraftVersions);
  if (computedDisplay && !projectForm.displayVersion.trim()) {
    projectForm.displayVersion = computedDisplay;
  }
}

function toggleMcVersionTag(tag: string): void {
  const idx = projectForm.minecraftVersions.indexOf(tag);
  if (idx !== -1) {
    projectForm.minecraftVersions.splice(idx, 1);
  } else {
    projectForm.minecraftVersions = formatMcVersionTags([...projectForm.minecraftVersions, tag]);
  }
}

function removeMcVersionTag(tag: string): void {
  projectForm.minecraftVersions = projectForm.minecraftVersions.filter((v) => v !== tag);
}

const syncSourceOptions: SelectOption[] = [
  {value: 'auto', label: 'Auto (Newest)'},
  {value: 'curseforge', label: 'CurseForge'},
  {value: 'modrinth', label: 'Modrinth'},
  {value: 'github', label: 'GitHub'},
];
const projectTypeSelectOptions: SelectOption[] = PROJECT_TYPE_OPTIONS.map((opt) => ({
  value: opt.value,
  label: opt.label,
}));
const linkPlatformOptions: SelectOption[] = [
  {value: 'curseforge', label: 'CurseForge'},
  {value: 'modrinth', label: 'Modrinth'},
  {value: 'github', label: 'GitHub'},
  {value: 'wiki', label: 'Wiki'},
  {value: 'website', label: 'Website'},
];

const iconUploadRef = ref<HTMLInputElement | null>(null);
const coverUploadRef = ref<HTMLInputElement | null>(null);
const isUploadingImage = ref(false);

const projectForm = reactive({
  title: '',
  slug: '',
  shortDescription: '',
  bodyMarkdown: '',
  type: 'mod' as ProjectType,
  minecraftVersions: ['1.21'] as string[],
  displayVersion: '1.21.1',
  modLoaders: ['NeoForge'] as ModLoader[],
  icon: '/intelligence_small.webp',
  downloads: '0',
  latestVersion: 'v1.0.0',
  createdAt: new Date().toISOString().slice(0, 10),
  updatedAt: new Date().toISOString().slice(0, 10),
  license: 'MIT',
  featured: false,
  sortOrder: 100,
  links: [{label: 'Modrinth', url: '', platform: 'modrinth'}] as ProjectLink[],
  curseforgeToken: '',
  hasCurseforgeToken: false,
  curseforgeTokenHint: undefined as string | undefined,
  clearCurseforgeToken: false,
  latestRelease: undefined as LatestRelease | undefined,
  authorId: '',
});

const postForm = reactive({
  title: '',
  slug: '',
  excerpt: '',
  bodyMarkdown: '',
  coverImage: '/backgrounds/bg-shrine-overlook.jpg',
  thumbnailImage: '/backgrounds/bg-shrine-overlook.jpg',
  authorId: '',
  publishedAt: new Date().toISOString().slice(0, 10),
  categories: ['Coding'] as BlogCategory[],
  featured: false,
});

const needsAdminLogin = computed(() => !userStore.user?.admin);

const authorOptions = computed<AuthorUser[]>(() => {
  const map = new Map<string, AuthorUser>();
  for (const author of authors.value) {
    if (author.id) map.set(author.id, author);
  }
  if (userStore.user?.id && !map.has(userStore.user.id)) {
    map.set(userStore.user.id, {
      id: userStore.user.id,
      name: userStore.user.name,
      avatar: userStore.user.avatar || '/intelligence_small.webp',
    });
  }
  for (const project of projects.value) {
    if (project.author?.id && !map.has(project.author.id)) {
      map.set(project.author.id, project.author);
    }
  }
  for (const post of posts.value) {
    if (post.author?.id && !map.has(post.author.id)) {
      map.set(post.author.id, post.author);
    }
  }
  return Array.from(map.values()).sort((a, b) => a.name.localeCompare(b.name));
});

const projectAuthorSelectOptions = computed<SelectOption[]>(() => [
  {
    value: '',
    label: 'Intelligence Team (Default)',
    avatar: '/intelligence_small.webp',
  },
  ...authorOptions.value.map((author) => ({
    value: author.id,
    label: author.name,
    avatar: sizedAvatarUrl(author.avatar || '/intelligence_small.webp', 48),
  })),
]);

const postAuthorSelectOptions = computed<SelectOption[]>(() => {
  if (authorOptions.value.length === 0) {
    return [{value: '', label: 'Current User', avatar: '/intelligence_small.webp'}];
  }
  return authorOptions.value.map((author) => ({
    value: author.id,
    label: author.name,
    avatar: sizedAvatarUrl(author.avatar || '/intelligence_small.webp', 48),
  }));
});

const filteredProjects = computed(() => {
  const q = listSearch.value.trim().toLowerCase();
  if (!q) return projects.value;
  return projects.value.filter(
    (p) => p.title.toLowerCase().includes(q) || p.slug.toLowerCase().includes(q),
  );
});

const filteredPosts = computed(() => {
  const q = listSearch.value.trim().toLowerCase();
  if (!q) return posts.value;
  return posts.value.filter(
    (p) => p.title.toLowerCase().includes(q) || p.slug.toLowerCase().includes(q),
  );
});

watch(
  () => projectForm.title,
  (nextTitle) => {
    if (!editingProjectSlug.value && !slugTouched.value) {
      projectForm.slug = slugify(nextTitle);
    }
  },
);

watch(
  () => postForm.title,
  (nextTitle) => {
    if (!editingPostSlug.value && !slugTouched.value) {
      postForm.slug = slugify(nextTitle);
    }
  },
);

function resetProjectForm(): void {
  editingProjectSlug.value = null;
  slugTouched.value = false;
  confirmDelete.value = false;
  projectForm.title = '';
  projectForm.slug = '';
  projectForm.shortDescription = '';
  projectForm.bodyMarkdown =
    '## Overview\n\nDescribe what this project adds to Minecraft.\n\n## Getting Started\n\nAdd installation notes, crafting recipes, or configuration tips here.';
  projectForm.type = 'mod';
  projectForm.minecraftVersions = ['1.21'];
  projectForm.displayVersion = '1.21.1';
  projectForm.modLoaders = ['NeoForge'];
  projectForm.icon = '/intelligence_small.webp';
  projectForm.downloads = '0';
  projectForm.latestVersion = 'v1.0.0';
  projectForm.createdAt = new Date().toISOString().slice(0, 10);
  projectForm.updatedAt = new Date().toISOString().slice(0, 10);
  projectForm.license = 'MIT';
  projectForm.featured = false;
  projectForm.sortOrder = projects.value.length + 1;
  projectForm.links = [{label: 'Modrinth', url: '', platform: 'modrinth'}];
  projectForm.curseforgeToken = '';
  projectForm.hasCurseforgeToken = false;
  projectForm.curseforgeTokenHint = undefined;
  projectForm.clearCurseforgeToken = false;
  projectForm.latestRelease = undefined;
  projectForm.authorId = userStore.user?.id ?? '';
}

function loadProjectIntoForm(project: Project): void {
  editingProjectSlug.value = project.slug;
  slugTouched.value = true;
  confirmDelete.value = false;
  projectForm.title = project.title;
  projectForm.slug = project.slug;
  projectForm.shortDescription = project.shortDescription;
  projectForm.bodyMarkdown = projectToMarkdown(project);
  projectForm.type = project.type;
  projectForm.minecraftVersions = [...project.minecraftVersions];
  projectForm.displayVersion = project.displayVersion;
  projectForm.modLoaders = [...project.modLoaders];
  projectForm.icon = project.icon;
  projectForm.downloads = project.downloads;
  projectForm.latestVersion = project.latestVersion;
  projectForm.createdAt = project.createdAt ?? '';
  projectForm.updatedAt = project.updatedAt;
  projectForm.license = project.license;
  projectForm.featured = Boolean(project.featured);
  projectForm.sortOrder = project.sortOrder ?? 100;
  projectForm.links =
    project.links.length > 0
      ? project.links.map((l) => ({...l}))
      : [{label: 'Modrinth', url: '', platform: 'modrinth'}];
  projectForm.curseforgeToken = '';
  projectForm.hasCurseforgeToken = Boolean(project.hasCurseforgeToken);
  projectForm.curseforgeTokenHint = project.curseforgeTokenHint;
  projectForm.clearCurseforgeToken = false;
  projectForm.latestRelease = project.latestRelease ? {...project.latestRelease} : undefined;
  projectForm.authorId = project.authorId ?? project.author?.id ?? '';
}

function resetPostForm(): void {
  editingPostSlug.value = null;
  slugTouched.value = false;
  confirmDelete.value = false;
  postForm.title = '';
  postForm.slug = '';
  postForm.excerpt = '';
  postForm.bodyMarkdown =
    'Write your introduction paragraph here.\n\n## Section Heading\n\nShare development insights, benchmarks, or release notes in **Markdown**.';
  postForm.coverImage = '/backgrounds/bg-shrine-overlook.jpg';
  postForm.thumbnailImage = '/backgrounds/bg-shrine-overlook.jpg';
  postForm.authorId = userStore.user?.id ?? authorOptions.value[0]?.id ?? '';
  postForm.publishedAt = new Date().toISOString().slice(0, 10);
  postForm.categories = ['Coding'];
  postForm.featured = false;
}

function loadPostIntoForm(post: BlogPost): void {
  editingPostSlug.value = post.slug;
  slugTouched.value = true;
  confirmDelete.value = false;
  postForm.title = post.title;
  postForm.slug = post.slug;
  postForm.excerpt = post.excerpt;
  postForm.bodyMarkdown = blogPostToMarkdown(post);
  postForm.coverImage = post.coverImage;
  postForm.thumbnailImage = post.thumbnailImage;
  postForm.authorId = post.authorId ?? post.author?.id ?? '';
  postForm.publishedAt = post.publishedAt;
  postForm.categories = [...post.categories];
  postForm.featured = Boolean(post.featured);
}

function toggleArrayValue<T>(list: T[], value: T): void {
  const idx = list.indexOf(value);
  if (idx === -1) {
    list.push(value);
  } else {
    list.splice(idx, 1);
  }
}

function addLinkRow(): void {
  projectForm.links.push({label: '', url: '', platform: 'github'});
}

function removeLinkRow(index: number): void {
  projectForm.links.splice(index, 1);
}

function selectTab(tab: 'projects' | 'posts'): void {
  activeTab.value = tab;
  confirmDelete.value = false;
  if (tab === 'projects') {
    if (projects.value.length > 0 && !editingProjectSlug.value && !projectForm.title) {
      loadProjectIntoForm(projects.value[0]!);
    }
    void router.replace({path: '/studio/projects'});
  } else {
    if (posts.value.length > 0 && !editingPostSlug.value && !postForm.title) {
      loadPostIntoForm(posts.value[0]!);
    }
    void router.replace({path: '/studio/posts'});
  }
}

function selectProject(project: Project): void {
  activeTab.value = 'projects';
  loadProjectIntoForm(project);
  void router.replace({path: `/studio/projects/${project.slug}`});
}

function selectPost(post: BlogPost): void {
  activeTab.value = 'posts';
  loadPostIntoForm(post);
  void router.replace({path: `/studio/posts/${post.slug}`});
}

function startNewItem(): void {
  if (activeTab.value === 'projects') {
    resetProjectForm();
    void router.replace({path: '/studio/projects/new'});
  } else {
    resetPostForm();
    void router.replace({path: '/studio/posts/new'});
  }
}

async function handleImageUpload(event: Event, target: 'icon' | 'cover'): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  isUploadingImage.value = true;
  try {
    const url = await uploadMediaFile(file);
    if (target === 'icon') {
      projectForm.icon = url;
    } else {
      postForm.coverImage = url;
      postForm.thumbnailImage = url;
    }
    toast.add({
      severity: 'success',
      summary: 'Image uploaded',
      detail: 'Asset URL updated in the form',
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Upload failed',
      detail: err instanceof Error ? err.message : 'Could not upload image',
      life: 3500,
    });
  } finally {
    isUploadingImage.value = false;
    input.value = '';
  }
}

async function handleSave(): Promise<void> {
  if (needsAdminLogin.value) {
    toast.add({
      severity: 'warn',
      summary: 'Admin sign-in required',
      detail: 'Sign in with an admin account to publish changes to the backend.',
      life: 3500,
    });
    return;
  }

  isSaving.value = true;
  try {
    if (activeTab.value === 'projects') {
      if (!projectForm.title.trim()) {
        toast.add({
          severity: 'warn',
          summary: 'Title required',
          detail: 'Please enter a project title before saving.',
          life: 2500,
        });
        return;
      }

      const cleanLinks = projectForm.links
        .filter((l) => l.label.trim() && l.url.trim())
        .map((l) => ({
          label: l.label.trim(),
          url: l.url.trim(),
          platform: l.platform,
        }));

      const trimmedCfToken = projectForm.curseforgeToken.trim();
      const curseforgeTokenPayload = projectForm.clearCurseforgeToken
        ? ''
        : trimmedCfToken.length > 0
          ? trimmedCfToken
          : undefined;

      if (customMcVersionInput.value.trim()) {
        addCustomMcVersions();
      }
      const normalizedMcVersions = formatMcVersionTags(projectForm.minecraftVersions);

      const project = await saveProject(
        {
          title: projectForm.title.trim(),
          slug: projectForm.slug.trim() || slugify(projectForm.title),
          shortDescription: projectForm.shortDescription.trim(),
          bodyMarkdown: projectForm.bodyMarkdown,
          type: projectForm.type,
          minecraftVersions: normalizedMcVersions,
          displayVersion: projectForm.displayVersion.trim(),
          modLoaders: projectForm.type === 'resource-pack' ? [] : [...projectForm.modLoaders],
          icon: projectForm.icon.trim() || '/intelligence_small.webp',
          downloads: projectForm.downloads.trim() || '0',
          latestVersion: projectForm.latestVersion.trim() || 'v1.0.0',
          createdAt: projectForm.createdAt || undefined,
          updatedAt: projectForm.updatedAt,
          license: projectForm.license.trim() || 'MIT',
          links: cleanLinks,
          curseforgeToken: curseforgeTokenPayload,
          latestRelease: projectForm.latestRelease,
          authorId: projectForm.authorId,
          featured: projectForm.featured,
          sortOrder: Number(projectForm.sortOrder) || 100,
        },
        editingProjectSlug.value ?? undefined,
      );

      projects.value = await fetchProjects();
      loadProjectIntoForm(project);
      void router.replace({path: `/studio/projects/${project.slug}`});

      toast.add({
        severity: 'success',
        summary: 'Project saved',
        detail: `"${project.title}" saved.`,
        life: 3000,
      });
    } else {
      if (!postForm.title.trim()) {
        toast.add({
          severity: 'warn',
          summary: 'Title required',
          detail: 'Please enter an article title before saving.',
          life: 2500,
        });
        return;
      }

      const post = await saveBlogPost(
        {
          title: postForm.title.trim(),
          slug: postForm.slug.trim() || slugify(postForm.title),
          excerpt: postForm.excerpt.trim(),
          bodyMarkdown: postForm.bodyMarkdown,
          coverImage: postForm.coverImage.trim() || '/backgrounds/bg-shrine-overlook.jpg',
          thumbnailImage:
            postForm.thumbnailImage.trim() ||
            postForm.coverImage.trim() ||
            '/backgrounds/bg-shrine-overlook.jpg',
          authorId: postForm.authorId || undefined,
          publishedAt: postForm.publishedAt,
          categories: postForm.categories.length > 0 ? [...postForm.categories] : ['Coding'],
          featured: postForm.featured,
        },
        editingPostSlug.value ?? undefined,
      );

      posts.value = await fetchBlogPosts();
      loadPostIntoForm(post);
      void router.replace({path: `/studio/posts/${post.slug}`});

      toast.add({
        severity: 'success',
        summary: 'Article saved',
        detail: `"${post.title}" saved.`,
        life: 3000,
      });
    }
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Save failed',
      detail: err instanceof Error ? err.message : 'Unexpected error saving changes',
      life: 4000,
    });
  } finally {
    isSaving.value = false;
  }
}

function formatSyncSourceLabel(source: string): string {
  if (source === 'curseforge') return 'CurseForge';
  if (source === 'modrinth') return 'Modrinth';
  if (source === 'github') return 'GitHub';
  return source;
}

async function handleSaveProjectAuthor(): Promise<void> {
  if (!userStore.isLoggedIn || !editingProjectSlug.value) {
    toast.add({
      severity: 'warn',
      summary: 'Sign-in required',
      detail: 'Sign in to change a project author.',
      life: 3000,
    });
    return;
  }

  isSavingAuthor.value = true;
  try {
    const updated = await updateProjectAuthor(editingProjectSlug.value, projectForm.authorId);
    projects.value = await fetchProjects();
    loadProjectIntoForm(updated);
    toast.add({
      severity: 'success',
      summary: 'Author updated',
      detail: updated.authorId && updated.author
        ? `Author set to ${updated.author.name}.`
        : 'Author set to Intelligence Team.',
      life: 2500,
    });
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Author update failed',
      detail: err instanceof Error ? err.message : 'Could not update project author',
      life: 3500,
    });
  } finally {
    isSavingAuthor.value = false;
  }
}

async function handleSyncAllProjects(): Promise<void> {
  if (needsAdminLogin.value) {
    toast.add({
      severity: 'warn',
      summary: 'Admin sign-in required',
      detail: 'Sign in with an admin account to run release sync.',
      life: 3500,
    });
    return;
  }

  isSyncingAll.value = true;
  try {
    const summary = await syncAllProjects(syncSource.value);
    projects.value = await fetchProjects();
    if (editingProjectSlug.value) {
      const refreshed = projects.value.find((p) => p.slug === editingProjectSlug.value);
      if (refreshed) loadProjectIntoForm(refreshed);
    }
    toast.add({
      severity: 'success',
      summary: 'Catalog synced',
      detail: `Synced ${summary.synced} project(s), skipped ${summary.skipped}, failed ${summary.failed}.`,
      life: 3500,
    });
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Bulk sync failed',
      detail: err instanceof Error ? err.message : 'Could not sync projects',
      life: 4000,
    });
  } finally {
    isSyncingAll.value = false;
  }
}

async function handleSyncRelease(): Promise<void> {
  if (needsAdminLogin.value) {
    toast.add({
      severity: 'warn',
      summary: 'Admin sign-in required',
      detail: 'Sign in with an admin account to sync project data.',
      life: 3500,
    });
    return;
  }

  const fields: SyncFields = { ...syncFields.value };
  if (
    !fields.description &&
    !fields.titleAndSummary &&
    !fields.releases &&
    !fields.downloads &&
    !fields.icon
  ) {
    toast.add({
      severity: 'warn',
      summary: 'No fields selected',
      detail: 'Choose at least one field to sync.',
      life: 3000,
    });
    return;
  }

  isSyncingRelease.value = true;
  try {
    const cleanLinks = projectForm.links.filter((l) => l.url.trim().length > 0);
    const result = await syncProjectRelease(
      cleanLinks,
      editingProjectSlug.value ?? undefined,
      syncSource.value,
      {
        title: projectForm.title.trim() || undefined,
        curseforgeToken: projectForm.curseforgeToken.trim() || undefined,
        fields,
      },
    );

    const syncedLabels: string[] = [];

    if (fields.titleAndSummary) {
      if (result.title) {
        projectForm.title = result.title;
        if (!editingProjectSlug.value && !slugTouched.value) {
          projectForm.slug = slugify(result.title);
        }
      }
      if (result.shortDescription) {
        projectForm.shortDescription = result.shortDescription;
      }
      syncedLabels.push('title & short description');
    }

    if (fields.description) {
      if (result.bodyMarkdown) {
        projectForm.bodyMarkdown = result.bodyMarkdown;
      }
      syncedLabels.push('description');
    }

    if (fields.icon) {
      if (result.icon) {
        projectForm.icon = result.icon;
      }
      syncedLabels.push('title picture');
    }

    if (fields.releases) {
      projectForm.latestVersion = result.latestVersion;
      if (result.createdAt && !projectForm.createdAt) projectForm.createdAt = result.createdAt;
      projectForm.updatedAt = result.updatedAt;
      if (result.minecraftVersions && result.minecraftVersions.length > 0) {
        projectForm.minecraftVersions = result.minecraftVersions;
      }
      if (result.displayVersion) projectForm.displayVersion = result.displayVersion;
      if (projectForm.type !== 'resource-pack' && result.modLoaders && result.modLoaders.length > 0) {
        projectForm.modLoaders = result.modLoaders;
      }
      if (result.license) projectForm.license = result.license;
      if (result.latestRelease) projectForm.latestRelease = result.latestRelease;
      syncedLabels.push('releases');
    }

    if (fields.downloads) {
      if (result.downloads) projectForm.downloads = result.downloads;
      syncedLabels.push('downloads');
    }

    if (editingProjectSlug.value) {
      projects.value = await fetchProjects();
    }

    const sourceName = result.latestRelease?.source
      ? formatSyncSourceLabel(result.latestRelease.source)
      : formatSyncSourceLabel(syncSource.value);

    toast.add({
      severity: 'success',
      summary: `Synced from ${sourceName}`,
      detail: `Updated ${syncedLabels.join(', ')}.`,
      life: 3500,
    });
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Sync failed',
      detail: err instanceof Error ? err.message : 'Could not sync project data',
      life: 4000,
    });
  } finally {
    isSyncingRelease.value = false;
  }
}

async function handleDelete(): Promise<void> {
  if (!confirmDelete.value) {
    confirmDelete.value = true;
    return;
  }

  isDeleting.value = true;
  try {
    if (activeTab.value === 'projects' && editingProjectSlug.value) {
      await deleteProject(editingProjectSlug.value);
      projects.value = await fetchProjects();
      if (projects.value.length > 0) {
        loadProjectIntoForm(projects.value[0]!);
      } else {
        resetProjectForm();
      }
      toast.add({
        severity: 'success',
        summary: 'Project deleted',
        detail: 'Removed project from catalog.',
        life: 2500,
      });
    } else if (activeTab.value === 'posts' && editingPostSlug.value) {
      await deleteBlogPost(editingPostSlug.value);
      posts.value = await fetchBlogPosts();
      if (posts.value.length > 0) {
        loadPostIntoForm(posts.value[0]!);
      } else {
        resetPostForm();
      }
      toast.add({
        severity: 'success',
        summary: 'Article deleted',
        detail: 'Removed blog post.',
        life: 2500,
      });
    }
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Delete failed',
      detail: err instanceof Error ? err.message : 'Could not delete entry',
      life: 3500,
    });
  } finally {
    isDeleting.value = false;
    confirmDelete.value = false;
  }
}

function openModrinthImport(): void {
  activeTab.value = 'projects';
  showModrinthImport.value = true;
}

async function handleImportFromModrinth(): Promise<void> {
  const raw = modrinthImportInput.value.trim();
  if (!raw) {
    toast.add({
      severity: 'warn',
      summary: 'Modrinth URL or slug required',
      detail: 'Paste a Modrinth project URL or slug to import.',
      life: 2500,
    });
    return;
  }

  isImportingModrinth.value = true;
  try {
    const imported = await importProjectFromModrinth(raw);
    resetProjectForm();
    slugTouched.value = true;
    projectForm.title = imported.title;
    projectForm.slug = imported.slug;
    projectForm.shortDescription = imported.shortDescription;
    projectForm.bodyMarkdown = imported.bodyMarkdown;
    projectForm.type = imported.type;
    projectForm.minecraftVersions = formatMcVersionTags(imported.minecraftVersions);
    projectForm.displayVersion =
      imported.displayVersion || computeDisplayVersion(projectForm.minecraftVersions) || '';
    projectForm.modLoaders =
      imported.type === 'resource-pack' ? [] : [...imported.modLoaders];
    projectForm.icon = imported.icon || '/intelligence_small.webp';
    projectForm.downloads = imported.downloads || '0';
    projectForm.latestVersion = imported.latestVersion || 'v1.0.0';
    projectForm.createdAt = imported.createdAt;
    projectForm.updatedAt = imported.updatedAt;
    projectForm.license = imported.license || 'MIT';
    projectForm.links =
      imported.links.length > 0
        ? imported.links.map((l) => ({ ...l }))
        : [{ label: 'Modrinth', url: '', platform: 'modrinth' }];
    projectForm.latestRelease = imported.latestRelease
      ? { ...imported.latestRelease }
      : undefined;

    const duplicate = projects.value.some((p) => p.slug === imported.slug);
    showModrinthImport.value = false;
    modrinthImportInput.value = '';
    void router.replace({ path: '/studio/projects/new' });

    toast.add({
      severity: duplicate ? 'warn' : 'success',
      summary: `Imported "${imported.title}"`,
      detail: duplicate
        ? `Loaded into form (slug "${imported.slug}" already exists — adjust the slug before saving).`
        : `${imported.iconImported ? 'Icon saved to media, ' : ''}Markdown, links & release loaded. Review and click Save Project.`,
      life: 4500,
    });
  } catch (err) {
    toast.add({
      severity: 'error',
      summary: 'Modrinth import failed',
      detail: err instanceof Error ? err.message : 'Could not import project from Modrinth',
      life: 4000,
    });
  } finally {
    isImportingModrinth.value = false;
  }
}

function handleEditorUploadError(message: string): void {
  toast.add({
    severity: 'error',
    summary: 'Image upload failed',
    detail: message,
    life: 3500,
  });
}

async function syncFromRoute(): Promise<void> {
  const path = route.path;
  const slugParam = typeof route.params.slug === 'string' ? route.params.slug : undefined;

  if (path.startsWith('/studio/posts')) {
    activeTab.value = 'posts';
    if (slugParam === 'new') {
      resetPostForm();
    } else if (slugParam) {
      const found = posts.value.find((p) => p.slug === slugParam || p.id === slugParam);
      if (found) loadPostIntoForm(found);
      else resetPostForm();
    } else if (posts.value.length > 0) {
      loadPostIntoForm(posts.value[0]!);
    } else {
      resetPostForm();
    }
  } else {
    activeTab.value = 'projects';
    if (slugParam === 'new') {
      resetProjectForm();
    } else if (slugParam) {
      const found = projects.value.find((p) => p.slug === slugParam || p.id === slugParam);
      if (found) loadProjectIntoForm(found);
      else resetProjectForm();
    } else if (projects.value.length > 0) {
      loadProjectIntoForm(projects.value[0]!);
    } else {
      resetProjectForm();
    }
  }
}

onMounted(async () => {
  isLoading.value = true;
  try {
    const [loadedProjects, loadedPosts, loadedAuthors] = await Promise.all([
      fetchProjects(),
      fetchBlogPosts(),
      fetchAuthorUsers(),
    ]);
    projects.value = loadedProjects;
    posts.value = loadedPosts;
    authors.value = loadedAuthors;
    await syncFromRoute();
  } finally {
    isLoading.value = false;
  }
});
</script>

<template>
  <div>
    <!-- Compact Top Header -->
    <header class="relative flex min-h-36 w-full flex-col justify-center overflow-hidden">
      <img
        src="/background.webp"
        srcset="/background.webp 1920w, /background-4k.webp 3840w"
        sizes="100vw"
        alt=""
        aria-hidden="true"
        decoding="async"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div class="absolute inset-0 bg-surface-800/70" aria-hidden="true"/>
      <SiteNavbar/>
    </header>

    <section class="mx-auto w-full max-w-6xl px-6 pt-10 pb-24">
      <!-- Top Studio Controls -->
      <div class="flex flex-wrap items-center justify-between gap-4">
        <div class="flex flex-wrap items-center gap-3">
          <h1 class="text-3xl font-semibold text-surface-50">Content Editor</h1>

          <div class="inline-flex rounded-full bg-surface-800 p-1">
            <button
              type="button"
              class="rounded-full px-5 py-2 text-base font-semibold transition-colors cursor-pointer"
              :class="
                activeTab === 'projects'
                  ? 'bg-violet-800 text-white violet-glow'
                  : 'text-surface-200 hover:text-surface-50'
              "
              @click="selectTab('projects')"
            >
              Projects ({{ projects.length }})
            </button>
            <button
              type="button"
              class="rounded-full px-5 py-2 text-base font-semibold transition-colors cursor-pointer"
              :class="
                activeTab === 'posts'
                  ? 'bg-violet-800 text-white violet-glow'
                  : 'text-surface-200 hover:text-surface-50'
              "
              @click="selectTab('posts')"
            >
              Blog Posts ({{ posts.length }})
            </button>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-3">
          <button
            v-if="activeTab === 'projects' && !needsAdminLogin"
            type="button"
            :disabled="isSyncingAll"
            class="inline-flex h-8 items-center justify-center gap-1.5 rounded-full border border-sky-800 bg-sky-900 px-3.5 text-xs font-semibold text-surface-50 transition-colors hover:border-violet-800 hover:bg-violet-800 disabled:opacity-60 cursor-pointer"
            @click="handleSyncAllProjects"
          >
            <i
              class="pi text-[11px]"
              :class="isSyncingAll ? 'pi-spin pi-spinner' : 'pi-sync'"
              aria-hidden="true"
            />
            <span>{{ isSyncingAll ? 'Syncing All...' : 'Sync All' }}</span>
          </button>

          <router-link
            v-if="!userStore.isLoggedIn"
            :to="{ name: 'Login', query: { redirect: route.fullPath } }"
            class="rounded-full border border-surface-700 bg-surface-800 px-4 py-2 text-sm font-semibold text-surface-50 transition-colors hover:border-violet-800"
          >
            Sign In
          </router-link>
        </div>
      </div>

      <!-- Auth Notice -->
      <div
        v-if="needsAdminLogin"
        class="mt-6 flex flex-wrap items-center justify-between gap-4 rounded-3xl border border-sky-800 bg-surface-800 px-6 py-4 text-sm text-surface-200"
      >
        <span>
          {{
            userStore.isLoggedIn
              ? 'Admin privileges are required to create or edit entries. You can still update a project’s author below.'
              : 'Sign in with an admin account to create, edit, or delete entries.'
          }}
        </span>
        <router-link
          v-if="!userStore.isLoggedIn"
          :to="{ name: 'Login', query: { redirect: route.fullPath } }"
          class="inline-flex h-10 items-center justify-center rounded-full bg-violet-800 px-5 text-sm font-semibold text-white violet-glow hover:bg-violet-900"
        >
          Sign In as Admin
        </router-link>
      </div>

      <!-- Main Studio Split Layout -->
      <div class="mt-8 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
        <!-- Left Sidebar: Existing Entries List -->
        <aside
          class="rounded-4xl bg-surface-800 p-5 lg:col-span-4 xl:col-span-3 lg:sticky lg:top-8">
          <button
            type="button"
            class="inline-flex h-11 w-full items-center justify-center gap-2 rounded-full bg-violet-800 px-5 text-base font-semibold text-white violet-glow transition-colors hover:bg-violet-900 cursor-pointer"
            @click="startNewItem"
          >
            <i class="pi pi-plus text-xs" aria-hidden="true"/>
            <span>{{ activeTab === 'projects' ? 'New Project' : 'New Blog Post' }}</span>
          </button>

          <button
            v-if="activeTab === 'projects' && !needsAdminLogin"
            type="button"
            class="mt-2.5 inline-flex h-10 w-full items-center justify-center gap-2 rounded-full border border-sky-800 bg-sky-900 px-4 text-sm font-semibold text-surface-50 transition-colors hover:border-violet-800 hover:bg-violet-800 cursor-pointer"
            @click="openModrinthImport"
          >
            <i class="pi pi-download text-xs" aria-hidden="true"/>
            <span>Import from Modrinth</span>
          </button>

          <input
            v-model="listSearch"
            type="search"
            :placeholder="activeTab === 'projects' ? 'Filter projects...' : 'Filter posts...'"
            class="mt-4 w-full rounded-full border border-surface-700 bg-surface-900 px-4 py-2 text-sm text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
          />

          <div v-if="isLoading" class="mt-4 space-y-2">
            <div v-for="n in 5" :key="n" class="h-12 animate-pulse rounded-2xl bg-surface-900/70"/>
          </div>

          <!-- Projects List -->
          <ul
            v-else-if="activeTab === 'projects'"
            class="themed-scrollbar mt-4 max-h-144 space-y-2 overflow-y-auto pr-2"
          >
            <li v-for="project in filteredProjects" :key="project.id">
              <button
                type="button"
                class="flex w-full items-center gap-3 rounded-2xl border p-2.5 text-left transition-colors cursor-pointer"
                :class="
                  editingProjectSlug === project.slug
                    ? 'border-violet-800 bg-surface-900 text-surface-50'
                    : 'border-transparent bg-surface-900/50 text-surface-200 hover:bg-surface-700/60'
                "
                @click="selectProject(project)"
              >
                <img
                  :src="project.icon"
                  :alt="project.title"
                  width="36"
                  height="36"
                  class="size-9 shrink-0 rounded-lg object-cover drop-shadow-md"
                />
                <div class="min-w-0 flex-1">
                  <p class="truncate text-sm font-semibold text-surface-50">{{ project.title }}</p>
                  <p class="truncate text-xs text-surface-400">{{ project.slug }}</p>
                </div>
              </button>
            </li>
          </ul>

          <!-- Posts List -->
          <ul v-else class="themed-scrollbar mt-4 max-h-144 space-y-2 overflow-y-auto pr-2">
            <li v-for="post in filteredPosts" :key="post.id">
              <button
                type="button"
                class="flex w-full items-center gap-3 rounded-2xl border p-2.5 text-left transition-colors cursor-pointer"
                :class="
                  editingPostSlug === post.slug
                    ? 'border-violet-800 bg-surface-900 text-surface-50'
                    : 'border-transparent bg-surface-900/50 text-surface-200 hover:bg-surface-700/60'
                "
                @click="selectPost(post)"
              >
                <img
                  :src="post.thumbnailImage"
                  :alt="post.title"
                  width="36"
                  height="36"
                  class="size-9 shrink-0 rounded-lg object-cover"
                />
                <div class="min-w-0 flex-1">
                  <p class="truncate text-sm font-semibold text-surface-50">{{ post.title }}</p>
                  <p class="truncate text-xs text-surface-400">{{ post.publishedAt }}</p>
                </div>
              </button>
            </li>
          </ul>
        </aside>

        <!-- Right Column: Active Form + Markdown Editor -->
        <div class="min-w-0 lg:col-span-8 xl:col-span-9">
          <!-- ==================== PROJECT EDITOR ==================== -->
          <form
            v-if="activeTab === 'projects'"
            class="space-y-6 rounded-4xl bg-surface-800 p-6 sm:p-8"
            @submit.prevent="handleSave"
          >
            <div
              class="flex flex-wrap items-center justify-between gap-4 border-b border-surface-700 pb-5">
              <div>
                <h2 class="text-2xl font-semibold text-surface-50">
                  {{ editingProjectSlug ? 'Edit Project' : 'Create New Project' }}
                </h2>
                <p class="mt-0.5 text-sm text-surface-400">
                  {{
                    editingProjectSlug ? `/projects/${editingProjectSlug}` : 'Fill in project metadata and write the description in Markdown or HTML.'
                  }}
                </p>
              </div>

              <div class="flex flex-wrap items-center gap-2.5">
                <ProjectSyncMenu
                  v-model:source="syncSource"
                  v-model:fields="syncFields"
                  :source-options="syncSourceOptions"
                  :is-syncing="isSyncingRelease"
                  @sync="handleSyncRelease"
                />

                <router-link
                  v-if="editingProjectSlug"
                  :to="{ name: 'ProjectDetail', params: { slug: editingProjectSlug } }"
                  class="inline-flex h-10 items-center justify-center rounded-full border border-surface-700 bg-surface-900 px-4 text-sm font-semibold text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50"
                >
                  View Page
                </router-link>

                <button
                  v-if="editingProjectSlug"
                  type="button"
                  :disabled="isDeleting"
                  class="inline-flex h-10 items-center justify-center rounded-full border border-surface-700 bg-surface-900 px-4 text-sm font-semibold text-surface-200 transition-colors hover:border-sky-800 hover:bg-sky-900 hover:text-surface-50 cursor-pointer"
                  @click="handleDelete"
                >
                  {{ confirmDelete ? 'Confirm Delete' : 'Delete' }}
                </button>

                <button
                  type="submit"
                  :disabled="isSaving"
                  class="inline-flex h-10 items-center justify-center rounded-full bg-violet-800 px-6 text-sm font-semibold text-white violet-glow transition-colors hover:bg-violet-900 disabled:opacity-60 cursor-pointer"
                >
                  {{ isSaving ? 'Saving...' : 'Save Project' }}
                </button>
              </div>
            </div>

            <!-- One-Time Modrinth Project Import Bar -->
            <div
              v-if="showModrinthImport"
              class="rounded-3xl border border-sky-800 bg-surface-900 p-5"
            >
              <div class="flex items-start justify-between gap-3">
                <div>
                  <h3 class="text-base font-semibold text-surface-50">
                    Import Project from Modrinth
                  </h3>
                  <p class="mt-0.5 text-xs text-surface-400">
                    One-time import of title, Markdown description, icon (saved to media), versions,
                    loaders, external links, and latest release.
                  </p>
                </div>
                <button
                  type="button"
                  aria-label="Close Modrinth import"
                  class="inline-flex size-8 shrink-0 items-center justify-center rounded-full bg-surface-800 text-surface-400 transition-colors hover:text-surface-50 cursor-pointer"
                  @click="showModrinthImport = false"
                >
                  <i class="pi pi-times text-xs" aria-hidden="true"/>
                </button>
              </div>

              <div class="mt-4 flex flex-col sm:flex-row gap-2.5">
                <input
                  v-model="modrinthImportInput"
                  type="text"
                  placeholder="https://modrinth.com/mod/advancedperipherals or slug"
                  class="w-full rounded-full border border-surface-700 bg-surface-800 px-4 py-2 text-sm text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                  @keydown.enter.prevent="handleImportFromModrinth"
                />
                <button
                  type="button"
                  :disabled="isImportingModrinth"
                  class="inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-full bg-violet-800 px-5 text-sm font-semibold text-white violet-glow transition-colors hover:bg-violet-900 disabled:opacity-60 cursor-pointer"
                  @click="handleImportFromModrinth"
                >
                  <i
                    class="pi text-xs"
                    :class="isImportingModrinth ? 'pi-spin pi-spinner' : 'pi-download'"
                    aria-hidden="true"
                  />
                  <span>{{ isImportingModrinth ? 'Importing...' : 'Import' }}</span>
                </button>
              </div>
            </div>

            <!-- Synced Latest Release Summary -->
            <div
              v-if="projectForm.latestRelease"
              class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-surface-700 bg-surface-900 px-4 py-3 text-sm"
            >
              <div class="min-w-0">
                <p class="font-semibold text-surface-50">
                  Latest release: {{ projectForm.latestRelease.versionNumber }}
                  <span
                    class="ml-2 rounded-md bg-surface-700 px-2 py-0.5 text-xs font-medium text-surface-200">
                    {{ formatSyncSourceLabel(projectForm.latestRelease.source) }}
                  </span>
                </p>
                <p class="mt-0.5 truncate text-xs text-surface-400">
                  {{ projectForm.latestRelease.fileName }} &middot;
                  {{ projectForm.latestRelease.publishedAt }}
                </p>
              </div>
              <a
                :href="projectForm.latestRelease.downloadUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="shrink-0 text-xs font-semibold text-surface-200 underline decoration-sky-800 underline-offset-4 hover:text-surface-50"
              >
                Direct file link
              </a>
            </div>

            <!-- Title & Slug -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              <label class="block">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Title *</span>
                <input
                  v-model="projectForm.title"
                  type="text"
                  required
                  placeholder="e.g. Advanced Peripherals"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-base text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Slug</span>
                <input
                  v-model="projectForm.slug"
                  type="text"
                  placeholder="advanced-peripherals"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 font-mono text-sm text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                  @input="slugTouched = true"
                />
              </label>
            </div>

            <!-- Short Description -->
            <label class="block">
              <span class="mb-1.5 block text-sm font-semibold text-surface-200">
                Short Description (shown on project cards)
              </span>
              <textarea
                v-model="projectForm.shortDescription"
                rows="2"
                placeholder="One or two sentences summarizing the project..."
                class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-base text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
              />
            </label>

            <!-- Type, Version, Release, Downloads, License -->
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
              <div class="block">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">Project Type</span>
                <ThemedSelect
                  :model-value="projectForm.type"
                  :options="projectTypeSelectOptions"
                  aria-label="Project Type"
                  @update:model-value="projectForm.type = $event as ProjectType"
                />
              </div>

              <label class="block">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">MC Display Version</span>
                <input
                  v-model="projectForm.displayVersion"
                  type="text"
                  placeholder="1.20.1 - 1.21.1"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">Latest Release</span>
                <input
                  v-model="projectForm.latestVersion"
                  type="text"
                  placeholder="v1.0.0"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">License</span>
                <input
                  v-model="projectForm.license"
                  type="text"
                  placeholder="MIT"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>
            </div>

            <!-- Icon & Downloads / Dates -->
            <div class="grid grid-cols-1 md:grid-cols-12 gap-4 items-end">
              <div class="flex items-center gap-4 md:col-span-5">
                <img
                  :src="projectForm.icon || '/intelligence_small.webp'"
                  alt="Project icon preview"
                  width="64"
                  height="64"
                  class="size-16 shrink-0 rounded-2xl object-cover drop-shadow-lg drop-shadow-black/35"
                />
                <div class="min-w-0 flex-1">
                  <span
                    class="mb-1.5 block text-sm font-semibold text-surface-200">Project Icon URL</span>
                  <div class="flex gap-2">
                    <input
                      v-model="projectForm.icon"
                      type="text"
                      placeholder="/projects/my-mod.webp"
                      class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                    />
                    <button
                      type="button"
                      :disabled="isUploadingImage"
                      class="shrink-0 rounded-2xl bg-surface-700 px-3.5 py-2 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 cursor-pointer"
                      @click="iconUploadRef?.click()"
                    >
                      Upload
                    </button>
                    <input
                      ref="iconUploadRef"
                      type="file"
                      accept="image/*"
                      class="hidden"
                      @change="handleImageUpload($event, 'icon')"
                    />
                  </div>
                </div>
              </div>

              <label class="block md:col-span-2">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Downloads</span>
                <input
                  v-model="projectForm.downloads"
                  type="text"
                  placeholder="10K+"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block md:col-span-2">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Created</span>
                <input
                  v-model="projectForm.createdAt"
                  type="date"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block md:col-span-3">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">Last Updated</span>
                <input
                  v-model="projectForm.updatedAt"
                  type="date"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>
            </div>

            <!-- Optional Project Author -->
            <div class="flex flex-wrap items-end gap-3">
              <div class="min-w-60 flex-1 max-w-md">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">
                  Author (Optional)
                </span>
                <ThemedSelect
                  v-model="projectForm.authorId"
                  :options="projectAuthorSelectOptions"
                  aria-label="Project author"
                />
              </div>

              <button
                v-if="userStore.isLoggedIn && needsAdminLogin && editingProjectSlug"
                type="button"
                :disabled="isSavingAuthor"
                class="inline-flex h-10 items-center justify-center rounded-full bg-violet-800 px-5 text-sm font-semibold text-white violet-glow transition-colors hover:bg-violet-900 disabled:opacity-60 cursor-pointer"
                @click="handleSaveProjectAuthor"
              >
                {{ isSavingAuthor ? 'Updating...' : 'Update Author' }}
              </button>
            </div>

            <!-- Versions & Loaders Toggle Chips -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-5">
              <div>
                <span
                  class="mb-2 block text-sm font-semibold text-surface-200">Minecraft Versions</span>

                <!-- Active version/range tags -->
                <div v-if="projectForm.minecraftVersions.length > 0" class="mb-2.5 flex flex-wrap gap-1.5">
                  <span
                    v-for="ver in projectForm.minecraftVersions"
                    :key="ver"
                    class="inline-flex items-center gap-1.5 rounded-full border border-violet-800 bg-violet-800/20 py-1 pr-2 pl-3 text-xs font-semibold text-surface-50"
                  >
                    <span>{{ ver }}</span>
                    <button
                      type="button"
                      :aria-label="`Remove ${ver}`"
                      class="inline-flex size-4 items-center justify-center rounded-full text-surface-300 transition-colors hover:bg-violet-800 hover:text-white cursor-pointer"
                      @click="removeMcVersionTag(ver)"
                    >
                      <i class="pi pi-times text-[9px]" aria-hidden="true" />
                    </button>
                  </span>
                </div>

                <!-- Custom version / range input -->
                <div class="mb-2.5 flex gap-2">
                  <input
                    v-model="customMcVersionInput"
                    type="text"
                    placeholder="e.g. 1.21.1-1.21.4, 1.20.1, 1.19.x"
                    class="min-w-0 flex-1 rounded-2xl border border-surface-700 bg-surface-900 px-3.5 py-1.5 text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                    @keydown.enter.prevent="addCustomMcVersions"
                  />
                  <button
                    type="button"
                    class="shrink-0 rounded-2xl border border-surface-700 bg-surface-900 px-3.5 py-1.5 text-xs font-semibold text-surface-200 transition-colors hover:border-violet-800 hover:text-white cursor-pointer"
                    @click="addCustomMcVersions"
                  >
                    Add
                  </button>
                </div>

                <!-- Quick preset toggles -->
                <div class="flex flex-wrap gap-1.5">
                  <button
                    v-for="ver in mcVersionPresets"
                    :key="ver"
                    type="button"
                    class="rounded-full border px-3 py-0.5 text-xs font-semibold transition-colors cursor-pointer"
                    :class="
                      projectForm.minecraftVersions.includes(ver)
                        ? 'border-violet-800 bg-surface-900 text-surface-50'
                        : 'border-surface-700 bg-surface-900/50 text-surface-400 hover:text-surface-200'
                    "
                    @click="toggleMcVersionTag(ver)"
                  >
                    {{ ver }}
                  </button>
                </div>
              </div>

              <div v-if="projectForm.type !== 'resource-pack'">
                <span class="mb-2 block text-sm font-semibold text-surface-200">Mod Loaders</span>
                <div class="flex flex-wrap gap-2">
                  <button
                    v-for="loader in modLoaders"
                    :key="loader"
                    type="button"
                    class="rounded-full border-2 px-4 py-1 text-sm font-semibold transition-colors cursor-pointer"
                    :class="
                      projectForm.modLoaders.includes(loader)
                        ? 'border-violet-800 bg-surface-900 text-surface-50'
                        : 'border-surface-700 bg-surface-900/50 text-surface-400 hover:text-surface-200'
                    "
                    @click="toggleArrayValue(projectForm.modLoaders, loader)"
                  >
                    {{ loader }}
                  </button>
                </div>
              </div>
            </div>

            <!-- Markdown / HTML Description -->
            <div>
              <span class="mb-2 block text-sm font-semibold text-surface-200">
                Project Description (Markdown &amp; HTML)
              </span>
              <MarkdownEditor
                v-model="projectForm.bodyMarkdown"
                preview-variant="project"
                :allow-html="true"
                placeholder="Write detailed documentation, installation steps, and showcase notes in Markdown or HTML..."
                @upload-error="handleEditorUploadError"
              />
            </div>

            <!-- External Links -->
            <div>
              <div class="mb-2 flex items-center justify-between">
                <span class="text-sm font-semibold text-surface-200">External Links</span>
                <button
                  type="button"
                  class="rounded-md bg-surface-700 px-3 py-1 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 cursor-pointer"
                  @click="addLinkRow"
                >
                  + Add Link
                </button>
              </div>
              <div class="space-y-2">
                <div
                  v-for="(link, idx) in projectForm.links"
                  :key="idx"
                  class="grid grid-cols-1 sm:grid-cols-12 gap-2"
                >
                  <input
                    v-model="link.label"
                    type="text"
                    placeholder="Label (e.g. Modrinth)"
                    class="sm:col-span-3 rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                  />
                  <div class="sm:col-span-3">
                    <ThemedSelect
                      :model-value="link.platform"
                      :options="linkPlatformOptions"
                      aria-label="Link platform"
                      @update:model-value="link.platform = $event as ProjectLink['platform']"
                    />
                  </div>
                  <input
                    v-model="link.url"
                    type="url"
                    placeholder="https://..."
                    class="sm:col-span-5 rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                  />
                  <button
                    type="button"
                    aria-label="Remove link"
                    class="sm:col-span-1 inline-flex h-10 items-center justify-center rounded-xl bg-surface-900 text-surface-400 transition-colors hover:bg-surface-700 hover:text-surface-50 cursor-pointer"
                    @click="removeLinkRow(idx)"
                  >
                    <i class="pi pi-times text-xs"/>
                  </button>
                </div>
              </div>
            </div>

            <!-- Per-Project CurseForge Author Token -->
            <div class="rounded-3xl border border-surface-700 bg-surface-900/60 p-4">
              <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="text-sm font-semibold text-surface-200">
                    CurseForge Author Token
                  </span>
                  <span
                    v-if="projectForm.hasCurseforgeToken && !projectForm.clearCurseforgeToken"
                    class="rounded-md border border-sky-800 bg-sky-900 px-2 py-0.5 font-mono text-xs text-surface-50"
                  >
                    Saved ({{ projectForm.curseforgeTokenHint ?? 'configured' }})
                  </span>
                  <span
                    v-else-if="projectForm.clearCurseforgeToken"
                    class="rounded-md border border-surface-700 bg-surface-800 px-2 py-0.5 text-xs text-surface-400"
                  >
                    Will clear on save
                  </span>
                </div>

                <button
                  v-if="projectForm.hasCurseforgeToken && !projectForm.clearCurseforgeToken"
                  type="button"
                  class="text-xs font-semibold text-surface-400 hover:text-surface-50 cursor-pointer"
                  @click="
                    projectForm.clearCurseforgeToken = true;
                    projectForm.curseforgeToken = '';
                  "
                >
                  Clear saved token
                </button>
              </div>

              <div class="relative">
                <input
                  v-model="projectForm.curseforgeToken"
                  :type="showProjectTokenInput ? 'text' : 'password'"
                  autocomplete="off"
                  placeholder="Paste CurseForge author API token (UUID)..."
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 py-2 pr-10 pl-4 font-mono text-xs text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                  @input="
                    projectForm.clearCurseforgeToken = projectForm.curseforgeToken.trim()
                      ? false
                      : projectForm.clearCurseforgeToken
                  "
                />
                <button
                  type="button"
                  :aria-label="showProjectTokenInput ? 'Hide project token' : 'Show project token'"
                  class="absolute inset-y-0 right-3 inline-flex items-center text-surface-400 hover:text-surface-200 cursor-pointer"
                  @click="showProjectTokenInput = !showProjectTokenInput"
                >
                  <i class="pi text-xs" :class="showProjectTokenInput ? 'pi-eye-slash' : 'pi-eye'"/>
                </button>
              </div>
            </div>
          </form>

          <!-- ==================== BLOG POST EDITOR ==================== -->
          <form
            v-else
            class="space-y-6 rounded-4xl bg-surface-800 p-6 sm:p-8"
            @submit.prevent="handleSave"
          >
            <div
              class="flex flex-wrap items-center justify-between gap-4 border-b border-surface-700 pb-5">
              <div>
                <h2 class="text-2xl font-semibold text-surface-50">
                  {{ editingPostSlug ? 'Edit Blog Post' : 'Create New Blog Post' }}
                </h2>
                <p class="mt-0.5 text-sm text-surface-400">
                  {{
                    editingPostSlug ? `/blog/${editingPostSlug}` : 'Write your blog post in Markdown with live preview.'
                  }}
                </p>
              </div>

              <div class="flex flex-wrap items-center gap-2.5">
                <router-link
                  v-if="editingPostSlug"
                  :to="{ name: 'BlogDetail', params: { slug: editingPostSlug } }"
                  class="inline-flex h-10 items-center justify-center rounded-full border border-surface-700 bg-surface-900 px-4 text-sm font-semibold text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50"
                >
                  View Article
                </router-link>

                <button
                  v-if="editingPostSlug"
                  type="button"
                  :disabled="isDeleting"
                  class="inline-flex h-10 items-center justify-center rounded-full border border-surface-700 bg-surface-900 px-4 text-sm font-semibold text-surface-200 transition-colors hover:border-sky-800 hover:bg-sky-900 hover:text-surface-50 cursor-pointer"
                  @click="handleDelete"
                >
                  {{ confirmDelete ? 'Confirm Delete' : 'Delete' }}
                </button>

                <button
                  type="submit"
                  :disabled="isSaving"
                  class="inline-flex h-10 items-center justify-center rounded-full bg-violet-800 px-6 text-sm font-semibold text-white violet-glow transition-colors hover:bg-violet-900 disabled:opacity-60 cursor-pointer"
                >
                  {{ isSaving ? 'Saving...' : 'Save Post' }}
                </button>
              </div>
            </div>

            <!-- Title & Slug -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              <label class="block">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">Article Title *</span>
                <input
                  v-model="postForm.title"
                  type="text"
                  required
                  placeholder="e.g. Advanced Peripherals 0.8 Devlog"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-base text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                />
              </label>

              <label class="block">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Slug</span>
                <input
                  v-model="postForm.slug"
                  type="text"
                  placeholder="advanced-peripherals-0-8-devlog"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 font-mono text-sm text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
                  @input="slugTouched = true"
                />
              </label>
            </div>

            <!-- Excerpt -->
            <label class="block">
              <span class="mb-1.5 block text-sm font-semibold text-surface-200">
                Excerpt (summary shown on the Blog overview)
              </span>
              <textarea
                v-model="postForm.excerpt"
                rows="2"
                placeholder="Short summary of the article..."
                class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2.5 text-base text-surface-50 placeholder:text-surface-500 outline-none focus:border-violet-800"
              />
            </label>

            <!-- Categories & Featured -->
            <div class="flex flex-wrap items-center justify-between gap-4">
              <div>
                <span class="mb-2 block text-sm font-semibold text-surface-200">Tags</span>
                <div class="flex flex-wrap gap-2">
                  <button
                    v-for="cat in BLOG_CATEGORIES"
                    :key="cat"
                    type="button"
                    class="rounded-md border px-3 py-1 text-xs font-medium transition-colors cursor-pointer"
                    :class="
                      postForm.categories.includes(cat)
                        ? 'border-violet-800 bg-violet-800 text-surface-50'
                        : 'border-surface-700 bg-surface-900 text-surface-400 hover:text-surface-200'
                    "
                    @click="toggleArrayValue(postForm.categories, cat)"
                  >
                    {{ cat }}
                  </button>
                </div>
              </div>

              <label
                class="inline-flex items-center gap-2.5 text-sm font-semibold text-surface-200 cursor-pointer">
                <input
                  v-model="postForm.featured"
                  type="checkbox"
                  class="size-4 accent-violet-800"
                />
                <span>Featured in Blog Hero</span>
              </label>
            </div>

            <!-- Cover Image & Author / Date -->
            <div class="grid grid-cols-1 md:grid-cols-12 gap-4 items-end">
              <div class="flex items-center gap-4 md:col-span-6">
                <img
                  :src="postForm.coverImage || '/backgrounds/bg-shrine-overlook.jpg'"
                  alt="Cover image preview"
                  width="80"
                  height="56"
                  class="h-14 w-20 shrink-0 rounded-xl object-cover"
                />
                <div class="min-w-0 flex-1">
                  <span
                    class="mb-1.5 block text-sm font-semibold text-surface-200">Cover Image URL</span>
                  <div class="flex gap-2">
                    <input
                      v-model="postForm.coverImage"
                      type="text"
                      placeholder="/backgrounds/bg-shrine-overlook.jpg"
                      class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-4 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                    />
                    <button
                      type="button"
                      :disabled="isUploadingImage"
                      class="shrink-0 rounded-2xl bg-surface-700 px-3.5 py-2 text-xs font-semibold text-surface-50 transition-colors hover:bg-violet-800 cursor-pointer"
                      @click="coverUploadRef?.click()"
                    >
                      Upload
                    </button>
                    <input
                      ref="coverUploadRef"
                      type="file"
                      accept="image/*"
                      class="hidden"
                      @change="handleImageUpload($event, 'cover')"
                    />
                  </div>
                </div>
              </div>

              <div class="md:col-span-3">
                <span class="mb-1.5 block text-sm font-semibold text-surface-200">Author</span>
                <ThemedSelect
                  v-model="postForm.authorId"
                  :options="postAuthorSelectOptions"
                  aria-label="Article author"
                />
              </div>

              <label class="block md:col-span-3">
                <span
                  class="mb-1.5 block text-sm font-semibold text-surface-200">Published Date</span>
                <input
                  v-model="postForm.publishedAt"
                  type="date"
                  class="w-full rounded-2xl border border-surface-700 bg-surface-900 px-3 py-2 text-sm text-surface-50 outline-none focus:border-violet-800"
                />
              </label>
            </div>

            <!-- Markdown Article Body -->
            <div>
              <span class="mb-2 block text-sm font-semibold text-surface-200">
                Article Body (Markdown)
              </span>
              <MarkdownEditor
                v-model="postForm.bodyMarkdown"
                preview-variant="article"
                placeholder="Write your blog article in Markdown..."
                :min-rows="18"
                @upload-error="handleEditorUploadError"
              />
            </div>
          </form>
        </div>
      </div>
    </section>
  </div>
</template>
