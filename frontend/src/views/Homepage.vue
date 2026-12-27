<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import Checkbox from 'primevue/checkbox';
import SiteNavbar from '@/components/SiteNavbar.vue';
import FilterPill from '@/components/FilterPill.vue';
import ProjectCard from '@/components/ProjectCard.vue';
import { PROJECT_FILTER_GROUPS, PROJECT_TYPE_OPTIONS } from '@/data/catalogConstants';
import { fetchProjects } from '@/services/contentService';
import { projectMatchesMcVersion } from '@/utils/mcVersions';
import { sizedAvatarUrl } from '@/utils/text';
import type { AuthorUser, FilterGroup, Project, ProjectType } from '@/types/models';

defineOptions({ name: 'HomePage' });

const projects = ref<Project[]>([]);
const isLoading = ref(true);

const selectedFilters = reactive<Record<'minecraftVersions' | 'modLoaders' | 'authors', string[]>>({
  minecraftVersions: [],
  modLoaders: [],
  authors: [],
});

const selectedTypes = ref<ProjectType[]>([]);

onMounted(async () => {
  try {
    projects.value = await fetchProjects();
  } finally {
    isLoading.value = false;
  }
});

function selectAllTypes(): void {
  selectedTypes.value = [];
}

function toggleType(type: ProjectType): void {
  const index = selectedTypes.value.indexOf(type);
  if (index === -1) {
    selectedTypes.value.push(type);
  } else {
    selectedTypes.value.splice(index, 1);
  }
}

const TEAM_AUTHOR: AuthorUser = {
  id: '',
  name: 'Intelligence Team',
  avatar: '/intelligence_small.webp',
};

function getProjectAuthor(project: Project): AuthorUser {
  return project.author ?? TEAM_AUTHOR;
}

const availableAuthors = computed<AuthorUser[]>(() => {
  const byName = new Map<string, AuthorUser>();
  for (const project of projects.value) {
    const author = getProjectAuthor(project);
    if (!byName.has(author.name)) {
      byName.set(author.name, author);
    }
  }
  return Array.from(byName.values()).sort((a, b) => a.name.localeCompare(b.name));
});

const authorAvatarByName = computed(() => {
  const map = new Map<string, string>();
  for (const author of availableAuthors.value) {
    map.set(author.name, sizedAvatarUrl(author.avatar, 36));
  }
  return map;
});

function handleAvatarError(event: Event): void {
  const img = event.target as HTMLImageElement | null;
  if (img && !img.src.endsWith('/intelligence_small.webp')) {
    img.src = '/intelligence_small.webp';
  }
}

const filterGroups = computed<FilterGroup[]>(() => {
  if (availableAuthors.value.length === 0) {
    return PROJECT_FILTER_GROUPS;
  }
  return [
    ...PROJECT_FILTER_GROUPS,
    {
      key: 'authors',
      label: 'Author',
      options: availableAuthors.value.map((a) => a.name),
    },
  ];
});

const hasActiveSidebarFilters = computed(
  () =>
    selectedFilters.minecraftVersions.length > 0 ||
    selectedFilters.modLoaders.length > 0 ||
    selectedFilters.authors.length > 0,
);

const hasAnyActiveFilter = computed(
  () => hasActiveSidebarFilters.value || selectedTypes.value.length > 0,
);

function resetSidebarFilters(): void {
  selectedFilters.minecraftVersions = [];
  selectedFilters.modLoaders = [];
  selectedFilters.authors = [];
}

function resetAllFilters(): void {
  resetSidebarFilters();
  selectedTypes.value = [];
}

const filteredProjects = computed(() => {
  return projects.value.filter((project) => {
    if (selectedTypes.value.length > 0 && !selectedTypes.value.includes(project.type)) {
      return false;
    }

    if (selectedFilters.minecraftVersions.length > 0) {
      const matchesVersion = selectedFilters.minecraftVersions.some((version) =>
        projectMatchesMcVersion(project.minecraftVersions, version),
      );
      if (!matchesVersion) return false;
    }

    if (selectedFilters.modLoaders.length > 0) {
      if (project.modLoaders.length === 0) return false;
      const matchesLoader = selectedFilters.modLoaders.some((loader) =>
        project.modLoaders.includes(loader as Project['modLoaders'][number]),
      );
      if (!matchesLoader) return false;
    }

    if (selectedFilters.authors.length > 0) {
      if (!selectedFilters.authors.includes(getProjectAuthor(project).name)) {
        return false;
      }
    }

    return true;
  });
});
</script>

<template>
  <div>
    <!-- Full-Bleed Landing Hero -->
    <header class="relative flex min-h-130 lg:h-192 w-full flex-col overflow-hidden">
      <img
        src="/background.webp"
        srcset="/background.webp 1920w, /background-4k.webp 3840w"
        sizes="100vw"
        alt=""
        aria-hidden="true"
        fetchpriority="high"
        decoding="async"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div
        class="absolute inset-0 bg-linear-to-b from-surface-900/45 via-surface-900/20 to-surface-900/60"
        aria-hidden="true"
      />

      <SiteNavbar />

      <div
        class="relative z-10 mx-auto flex w-full max-w-6xl flex-1 flex-col items-center justify-center px-6 pb-20 text-center"
      >
        <h1
          class="text-4xl sm:text-5xl md:text-6xl lg:text-7xl font-bold tracking-tight [word-spacing:0.12em] leading-tight lg:whitespace-nowrap text-white text-shadow-lg drop-shadow-[0_6px_28px_rgba(15,23,42,0.8)]"
        >
          Feast your eyes on our projects
        </h1>
      </div>

      <!-- Bottom blend into surface-900 -->
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-20 bg-linear-to-b from-transparent to-surface-900"
        aria-hidden="true"
      />
    </header>

    <!-- Main Content Area -->
    <section class="mx-auto w-full max-w-6xl px-6 pt-12 lg:pt-20 pb-24">
      <div class="flex flex-col lg:flex-row gap-8 xl:gap-10 items-start">
        <!-- Compact Sticky Filter Sidebar -->
        <aside
          aria-label="Project Filters"
          class="w-full lg:w-54 shrink-0 rounded-4xl bg-surface-800 px-6 py-7 lg:sticky lg:top-20"
        >
          <div class="flex items-center justify-between gap-2">
            <h2 class="text-2xl font-semibold leading-none text-surface-50">Filter</h2>
            <button
              v-if="hasActiveSidebarFilters"
              type="button"
              class="text-sm font-semibold text-surface-200 transition-colors hover:text-surface-50 cursor-pointer"
              @click="resetSidebarFilters"
            >
              Reset
            </button>
          </div>

          <div
            v-for="group in filterGroups"
            :key="group.key"
            class="mt-6"
          >
            <p class="mb-3.5 text-xl font-medium leading-tight text-surface-50 whitespace-nowrap">
              {{ group.label }}
            </p>
            <div class="grid grid-cols-2 sm:grid-cols-4 lg:flex lg:flex-col gap-3">
              <label
                v-for="option in group.options"
                :key="option"
                :for="`${group.key}-${option}`"
                class="flex items-center gap-3.5 text-base font-normal text-surface-50 transition-colors hover:text-surface-200 cursor-pointer select-none"
              >
                <Checkbox
                  v-model="selectedFilters[group.key]"
                  :input-id="`${group.key}-${option}`"
                  :value="option"
                  :pt="{
                    root: { class: '!size-4.5' },
                    box: { class: '!size-4.5 !rounded-xs' },
                  }"
                >
                  <template #icon="{ checked }">
                    <img
                      v-if="checked"
                      src="/assets/icon-check.svg"
                      alt=""
                      width="12"
                      height="9"
                      aria-hidden="true"
                      class="shrink-0"
                    />
                  </template>
                </Checkbox>
                <img
                  v-if="group.key === 'authors' && authorAvatarByName.get(option)"
                  :src="authorAvatarByName.get(option)"
                  :alt="option"
                  width="18"
                  height="18"
                  loading="lazy"
                  decoding="async"
                  class="size-4.5 shrink-0 rounded-full bg-surface-700 object-cover"
                  @error="handleAvatarError"
                />
                <span class="truncate pt-0.5 leading-none">{{ option }}</span>
              </label>
            </div>
          </div>
        </aside>

        <!-- Right Column: Sticky Uniform Category Pills + Project List -->
        <div class="w-full min-w-0 flex-1">
          <!-- Sticky Category Pills: equal button widths & uniform gaps aligned with cards -->
          <div
            class="sticky top-0 z-20 -mx-4 px-4 pt-4 pb-8 lg:-mt-20 lg:pt-20 lg:pb-10 lg:mx-0 lg:px-0 bg-linear-to-b from-surface-900 via-surface-900 via-70% to-transparent"
          >
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 xl:gap-4">
              <FilterPill
                class="w-full"
                label="All Projects"
                :active="selectedTypes.length === 0"
                @click="selectAllTypes"
              />
              <FilterPill
                v-for="typeOption in PROJECT_TYPE_OPTIONS"
                :key="typeOption.value"
                class="w-full"
                :label="typeOption.label"
                :active="selectedTypes.includes(typeOption.value)"
                @click="toggleType(typeOption.value)"
              />
            </div>
          </div>

          <!-- Loading Skeletons -->
          <div v-if="isLoading" class="flex flex-col gap-8">
            <div
              v-for="n in 4"
              :key="n"
              class="h-36 w-full animate-pulse rounded-4xl bg-surface-800/70"
            />
          </div>

          <!-- Project Cards List -->
          <div v-else-if="filteredProjects.length > 0" class="flex flex-col gap-8">
            <ProjectCard
              v-for="project in filteredProjects"
              :key="project.id"
              :project="project"
            />
          </div>

          <!-- Empty State -->
          <div
            v-else
            class="flex flex-col items-center justify-center rounded-4xl bg-surface-800 px-8 py-14 text-center"
          >
            <p class="text-2xl font-semibold text-surface-50">
              No matching projects found
            </p>
            <p class="mt-2 max-w-md text-base text-surface-200">
              Try adjusting your Minecraft version, modloader, or project category filters.
            </p>
            <button
              v-if="hasAnyActiveFilter"
              type="button"
              class="mt-6 inline-flex h-13 items-center justify-center rounded-full bg-violet-800 px-6 text-xl font-semibold text-white violet-glow transition-colors hover:bg-violet-900 cursor-pointer"
              @click="resetAllFilters"
            >
              Reset all filters
            </button>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>
