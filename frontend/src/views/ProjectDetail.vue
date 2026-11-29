<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import SiteNavbar from '@/components/SiteNavbar.vue';
import SocialIcon from '@/components/SocialIcon.vue';
import MarkdownContent from '@/components/MarkdownContent.vue';
import { fetchProjectBySlug, fetchProjects } from '@/services/contentService';
import { formatDate } from '@/scripts/utils';
import { useUserStore } from '@/stores/user';
import type { Project } from '@/types/models';

const route = useRoute();
const userStore = useUserStore();
const project = ref<Project | undefined>(undefined);
const relatedProjects = ref<Project[]>([]);
const isLoading = ref(true);

const projectTypeLabel = computed(() => {
  if (!project.value) return '';
  if (project.value.type === 'mod') return 'Mod';
  if (project.value.type === 'modpack') return 'Modpack';
  return 'Resource Pack';
});

async function loadProject(slug: string): Promise<void> {
  isLoading.value = true;
  try {
    const [found, all] = await Promise.all([fetchProjectBySlug(slug), fetchProjects()]);
    project.value = found;
    relatedProjects.value = all.filter((item) => item.slug !== slug).slice(0, 3);
    if (found) {
      document.title = `${found.title} — Intelligence Modding`;
    }
  } finally {
    isLoading.value = false;
  }
}

onMounted(() => {
  loadProject(String(route.params.slug ?? ''));
});

watch(
  () => route.params.slug,
  (newSlug) => {
    if (typeof newSlug === 'string') {
      loadProject(newSlug);
    }
  },
);
</script>

<template>
  <div>
    <!-- Compact Top Banner -->
    <header class="relative flex min-h-36 w-full flex-col justify-center overflow-hidden">
      <img
        src="/background.webp"
        alt=""
        aria-hidden="true"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div class="absolute inset-0 bg-surface-800/60" aria-hidden="true" />
      <SiteNavbar />
    </header>

    <!-- Main Detail Section -->
    <section class="mx-auto w-full max-w-6xl px-6 pt-12 lg:pt-18 pb-24">
      <div class="mb-8 flex flex-wrap items-center justify-between gap-4">
        <router-link
          to="/"
          class="inline-flex items-center gap-2 text-base font-semibold text-surface-400 transition-colors hover:text-surface-50"
        >
          <i class="pi pi-arrow-left text-xs" />
          <span>Back to all projects</span>
        </router-link>

        <router-link
          v-if="userStore.isLoggedIn && project"
          :to="`/studio/projects/${project.slug}`"
          class="inline-flex h-10 items-center justify-center gap-2 rounded-full border border-surface-700 bg-surface-800 px-5 text-sm font-semibold text-surface-50 transition-colors hover:border-violet-800 hover:bg-violet-800"
        >
          <i class="pi pi-pencil text-xs" aria-hidden="true" />
          <span>Edit Project</span>
        </router-link>
      </div>

      <!-- Loading -->
      <div
        v-if="isLoading"
        class="grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-14"
      >
        <div class="h-112 animate-pulse rounded-4xl bg-surface-800/70 lg:col-span-4 xl:col-span-3" />
        <div class="h-144 animate-pulse rounded-4xl bg-surface-800/70 lg:col-span-8 xl:col-span-9" />
      </div>

      <!-- Project Content -->
      <div
        v-else-if="project"
        class="grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-14 items-start"
      >
        <!-- Left Sticky Metadata Sidebar -->
        <aside
          aria-label="Project Specifications"
          class="flex w-full flex-col gap-6 rounded-4xl bg-surface-800 p-8 lg:col-span-4 xl:col-span-3 lg:sticky lg:top-8"
        >
          <div>
            <p class="text-2xl font-normal leading-tight text-surface-50">
              Minecraft Version:
            </p>
            <div class="mt-2.5 flex flex-wrap gap-2">
              <span
                v-for="ver in project.minecraftVersions"
                :key="ver"
                class="rounded-md bg-surface-700 px-2.5 py-0.5 text-sm font-medium text-surface-200"
              >
                {{ ver }}
              </span>
            </div>
          </div>

          <div>
            <p class="text-2xl font-normal leading-tight text-surface-50">
              {{ project.modLoaders.length > 0 ? 'Mod Loader:' : 'Project Type:' }}
            </p>
            <p class="mt-2 text-base text-surface-200">
              {{ project.modLoaders.length > 0 ? project.modLoaders.join(', ') : projectTypeLabel }}
            </p>
          </div>

          <div>
            <p class="text-2xl font-normal leading-tight text-surface-50">
              Latest Release:
            </p>
            <p class="mt-2 text-base text-surface-200">
              {{ project.latestVersion }}
            </p>
          </div>

          <!-- Compact Project Details -->
          <div class="border-t border-surface-700 pt-4">
            <p class="text-xs font-semibold uppercase tracking-wider text-surface-400">
              Details
            </p>
            <dl class="mt-3 space-y-2 text-sm">
              <div class="flex items-center justify-between gap-3">
                <dt class="text-surface-400">License</dt>
                <dd class="font-medium text-surface-100">{{ project.license }}</dd>
              </div>
              <div class="flex items-center justify-between gap-3">
                <dt class="text-surface-400">Last Updated</dt>
                <dd class="font-medium text-surface-100">{{ formatDate(project.updatedAt) }}</dd>
              </div>
              <div class="flex items-center justify-between gap-3">
                <dt class="text-surface-400">Created</dt>
                <dd class="font-medium text-surface-100">
                  {{ project.createdAt ? formatDate(project.createdAt) : '—' }}
                </dd>
              </div>
            </dl>
          </div>

          <!-- Direct Latest Release Download + Compact External Redirect Buttons -->
          <div
            v-if="project.latestRelease || project.links.length > 0"
            class="flex flex-col gap-3 border-t border-surface-700 pt-4"
          >
            <a
              v-if="project.latestRelease"
              :href="project.latestRelease.downloadUrl"
              target="_blank"
              rel="noopener noreferrer"
              :title="`Download ${project.latestRelease.fileName}`"
              class="inline-flex h-11 w-full items-center justify-center gap-2 rounded-full bg-violet-800 px-5 text-base font-semibold text-white violet-glow transition-all duration-150 hover:bg-violet-900"
            >
              <i class="pi pi-download text-sm" aria-hidden="true" />
              <span>Download Latest</span>
            </a>

            <div v-if="project.links.length > 0" class="flex flex-wrap gap-2">
              <a
                v-for="link in project.links"
                :key="link.label"
                :href="link.url"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex h-9 items-center justify-center gap-1.5 rounded-full border border-surface-700 bg-surface-900 px-3.5 text-sm font-medium text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50"
              >
                <SocialIcon :platform="link.platform" class="size-4 shrink-0" />
                <span>{{ link.label }}</span>
              </a>
            </div>
          </div>
        </aside>

        <!-- Right Main Detail Card -->
        <div class="min-w-0 lg:col-span-8 xl:col-span-9">
          <article class="relative rounded-4xl bg-surface-800 p-7 sm:p-10">
            <!-- Header with Icon inside Card -->
            <div class="flex items-start gap-5 sm:gap-6">
              <img
                :src="project.icon"
                :alt="project.title"
                width="88"
                height="88"
                class="size-18 sm:size-22 shrink-0 rounded-2xl object-cover drop-shadow-lg drop-shadow-black/35"
              />
              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
                  <h1 class="text-2xl sm:text-3xl font-semibold leading-tight text-surface-50">
                    {{ project.title }}
                  </h1>
                  <span
                    class="inline-flex items-center gap-1.5 rounded-full border border-surface-700 bg-surface-900/80 px-3 py-1 text-sm font-semibold text-surface-200"
                    title="Total downloads"
                  >
                    <i class="pi pi-download text-xs text-violet-400" aria-hidden="true" />
                    <span>{{ project.downloads }}</span>
                  </span>
                </div>
                <p class="mt-1 inline-flex items-center gap-2 text-sm text-surface-400">
                  <img
                    v-if="project.type === 'resource-pack'"
                    src="/assets/icon-resource-pack.svg"
                    alt=""
                    width="14"
                    height="15"
                    aria-hidden="true"
                    class="shrink-0"
                  />
                  <span>{{ projectTypeLabel }} &middot; MC {{ project.displayVersion }}</span>
                </p>
                <p class="mt-3 text-base sm:text-lg leading-snug text-surface-200">
                  {{ project.shortDescription }}
                </p>
              </div>
            </div>

            <!-- Long Description (Markdown or Legacy Paragraphs) -->
            <div class="mt-8">
              <MarkdownContent
                v-if="project.bodyMarkdown && project.bodyMarkdown.trim().length > 0"
                :source="project.bodyMarkdown"
                variant="project"
              />
              <div
                v-else
                class="space-y-5 text-base sm:text-lg font-normal leading-relaxed text-surface-50/90"
              >
                <p v-for="(paragraph, idx) in project.longDescription" :key="idx">
                  {{ paragraph }}
                </p>
              </div>
            </div>

            <!-- Latest Release Changelog (synced from Modrinth / CurseForge / GitHub) -->
            <div
              v-if="project.latestRelease"
              class="mt-10 border-t border-surface-700 pt-8"
            >
              <div class="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h2 class="text-2xl font-semibold text-surface-50">
                    Latest Release: {{ project.latestRelease.versionNumber }}
                  </h2>
                  <p class="mt-1 text-sm text-surface-400">
                    {{ formatDate(project.latestRelease.publishedAt) }} &middot;
                    {{ project.latestRelease.fileName }}
                  </p>
                </div>
                <span class="rounded-md bg-surface-700 px-2.5 py-1 text-xs font-medium text-surface-200">
                  {{
                    project.latestRelease.source === 'curseforge'
                      ? 'CurseForge'
                      : project.latestRelease.source === 'modrinth'
                        ? 'Modrinth'
                        : project.latestRelease.source === 'github'
                          ? 'GitHub'
                          : project.latestRelease.source
                  }}
                </span>
              </div>

              <div
                v-if="project.latestRelease.changelog.trim().length > 0"
                class="mt-5 rounded-3xl bg-surface-900 p-6"
              >
                <MarkdownContent
                  :source="project.latestRelease.changelog"
                  variant="project"
                />
              </div>
            </div>

            <!-- Related Projects Strip -->
            <div v-if="relatedProjects.length > 0" class="mt-12 border-t border-surface-700 pt-8">
              <h2 class="text-xl font-semibold text-surface-50">More from Intelligence</h2>
              <div class="mt-4 grid grid-cols-1 sm:grid-cols-3 gap-3">
                <router-link
                  v-for="related in relatedProjects"
                  :key="related.id"
                  :to="{ name: 'ProjectDetail', params: { slug: related.slug } }"
                  class="group flex items-center gap-3 rounded-2xl bg-surface-900 p-3 transition-all hover:ring-2 hover:ring-violet-800"
                >
                  <img
                    :src="related.icon"
                    :alt="related.title"
                    width="40"
                    height="40"
                    class="size-10 shrink-0 rounded-xl object-cover"
                  />
                  <span class="truncate text-sm font-semibold text-surface-50 group-hover:text-surface-200">
                    {{ related.title }}
                  </span>
                </router-link>
              </div>
            </div>
          </article>
        </div>
      </div>

      <!-- Not Found State -->
      <div
        v-else
        class="mx-auto max-w-xl rounded-4xl bg-surface-800 p-12 text-center"
      >
        <h1 class="text-3xl font-semibold text-surface-50">Project not found</h1>
        <p class="mt-3 text-base text-surface-200">
          The project you are looking for does not exist or may have been moved.
        </p>
        <router-link
          to="/"
          class="mt-6 inline-flex h-13 items-center justify-center rounded-full bg-violet-800 px-6 text-xl font-semibold text-white violet-glow transition-colors hover:bg-violet-900"
        >
          Return to Projects
        </router-link>
      </div>
    </section>
  </div>
</template>
