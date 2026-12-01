<script setup lang="ts">
import type { Project } from '@/types/models';

defineProps<{
  project: Project;
}>();

function handleAvatarError(event: Event): void {
  const img = event.target as HTMLImageElement | null;
  if (img && !img.src.endsWith('/profile.png')) {
    img.src = '/profile.png';
  }
}
</script>

<template>
  <router-link
    :to="{ name: 'ProjectDetail', params: { slug: project.slug } }"
    class="group relative flex min-h-36 items-center gap-5 sm:gap-6 rounded-4xl bg-surface-800 p-6 sm:px-7 sm:py-6 transition-all duration-200 hover:bg-surface-700/80 hover:ring-2 hover:ring-violet-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-violet-800"
  >
    <!-- Project Icon inside card -->
    <img
      :src="project.icon"
      :alt="project.title"
      width="88"
      height="88"
      class="size-18 sm:size-22 shrink-0 rounded-2xl object-cover drop-shadow-lg drop-shadow-black/35"
    />

    <!-- Content -->
    <div class="flex min-w-0 flex-1 flex-col justify-between">
      <div>
        <h2
          class="truncate text-xl sm:text-2xl font-semibold leading-tight text-surface-50 transition-colors group-hover:text-white"
        >
          {{ project.title }}
        </h2>
        <p class="mt-1.5 line-clamp-2 text-base font-normal leading-snug text-surface-50/90">
          {{ project.shortDescription }}
        </p>
      </div>

      <!-- Metadata Row -->
      <div class="mt-3.5 flex flex-wrap items-center gap-x-6 gap-y-1.5 text-base font-normal text-surface-200">
        <template v-if="project.type === 'resource-pack'">
          <span class="inline-flex items-center gap-2">
            <img
              src="/assets/icon-resource-pack.svg"
              alt=""
              width="14"
              height="15"
              aria-hidden="true"
              class="shrink-0"
            />
            <span>Resource Pack</span>
          </span>
          <span>MC-Version: {{ project.displayVersion }}</span>
        </template>
        <template v-else>
          <span>MC-Version: {{ project.displayVersion }}</span>
          <span v-if="project.modLoaders.length > 0">
            Modloader: {{ project.modLoaders.join(', ') }}
          </span>
        </template>
        <span v-if="project.author" class="inline-flex items-center gap-2 text-surface-300">
          <img
            :src="project.author.avatar"
            :alt="project.author.name"
            width="18"
            height="18"
            class="size-4.5 shrink-0 rounded-full bg-surface-700 object-cover"
            @error="handleAvatarError"
          />
          <span>{{ project.author.name }}</span>
        </span>
      </div>
    </div>

    <!-- Right Chevron Arrow -->
    <img
      src="/assets/icon-chevron-right.svg"
      alt=""
      aria-hidden="true"
      class="shrink-0 opacity-90 transition-transform duration-200 group-hover:translate-x-1 group-hover:opacity-100"
    />
  </router-link>
</template>
