<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import SiteNavbar from '@/components/SiteNavbar.vue';
import FilterPill from '@/components/FilterPill.vue';
import { BLOG_CATEGORIES } from '@/data/catalogConstants';
import { fetchBlogPosts } from '@/services/contentService';
import { formatDate } from '@/scripts/utils';
import type { BlogCategory, BlogPost } from '@/types/models';

defineOptions({ name: 'BlogOverviewPage' });

const posts = ref<BlogPost[]>([]);
const isLoading = ref(true);
const selectedCategories = ref<BlogCategory[]>([]);
const searchQuery = ref('');

onMounted(async () => {
  try {
    posts.value = await fetchBlogPosts();
  } finally {
    isLoading.value = false;
  }
});

const featuredPost = computed<BlogPost | undefined>(() => {
  return posts.value.find((post) => post.featured) ?? posts.value[0];
});

function handleAvatarError(event: Event): void {
  const img = event.target as HTMLImageElement | null;
  if (img && !img.src.endsWith('/intelligence_small.webp')) {
    img.src = '/intelligence_small.webp';
  }
}

function selectAllCategories(): void {
  selectedCategories.value = [];
}

function toggleCategory(category: BlogCategory): void {
  const index = selectedCategories.value.indexOf(category);
  if (index === -1) {
    selectedCategories.value.push(category);
  } else {
    selectedCategories.value.splice(index, 1);
  }
}

function resetFilters(): void {
  selectedCategories.value = [];
  searchQuery.value = '';
}

const filteredPosts = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();

  return posts.value.filter((post) => {
    if (selectedCategories.value.length > 0) {
      const matchesCategory = selectedCategories.value.some((cat) =>
        post.categories.includes(cat),
      );
      if (!matchesCategory) return false;
    }

    if (query) {
      const searchable = [
        post.title,
        post.excerpt,
        post.author.name,
        ...post.categories,
      ]
        .join(' ')
        .toLowerCase();
      if (!searchable.includes(query)) return false;
    }

    return true;
  });
});
</script>

<template>
  <div>
    <!-- Blog Hero with Featured Article Card -->
    <header class="relative flex min-h-144 lg:h-192 w-full flex-col overflow-hidden">
      <img
        :src="featuredPost?.coverImage ?? '/backgrounds/bg-shrine-overlook.jpg'"
        alt=""
        aria-hidden="true"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div
        class="absolute inset-0 bg-gradient-to-b from-surface-900/55 via-surface-900/20 to-surface-900/70"
        aria-hidden="true"
      />

      <SiteNavbar />

      <div
        class="relative z-10 mx-auto flex w-full max-w-6xl flex-1 items-center justify-end px-6 pt-6 pb-14"
      >
        <article
          v-if="featuredPost"
          class="flex w-full lg:max-w-2xl min-h-92 lg:min-h-100 flex-col justify-between rounded-4xl bg-surface-800/80 p-8 sm:px-14 sm:py-12 shadow-2xl shadow-black/30 backdrop-blur-sm"
        >
          <div>
            <h1 class="text-2xl font-semibold leading-snug text-surface-50">
              {{ featuredPost.title }}
            </h1>
            <div class="mt-2.5 flex flex-wrap items-center gap-2 text-sm text-surface-400">
              <span>{{ formatDate(featuredPost.publishedAt) }}</span>
              <span aria-hidden="true">&middot;</span>
              <span class="inline-flex items-center gap-1.5 text-surface-200">
                <img
                  :src="featuredPost.author.avatar"
                  :alt="featuredPost.author.name"
                  width="20"
                  height="20"
                  class="size-5 shrink-0 rounded-full bg-surface-700 object-cover"
                  @error="handleAvatarError"
                />
                <span>{{ featuredPost.author.name }}</span>
              </span>
            </div>
            <p class="mt-5 line-clamp-5 text-lg sm:text-xl font-normal leading-snug text-surface-200">
              {{ featuredPost.excerpt }}
            </p>
          </div>

          <div class="mt-8 flex flex-wrap items-center justify-between gap-4">
            <router-link
              :to="{ name: 'BlogDetail', params: { slug: featuredPost.slug } }"
              class="inline-flex items-center gap-2 text-xl sm:text-2xl font-normal text-surface-50 transition-colors hover:text-surface-200"
            >
              <span>Read more...</span>
            </router-link>

            <div class="flex flex-wrap items-center gap-2">
              <span
                v-for="cat in featuredPost.categories"
                :key="cat"
                class="rounded-md bg-surface-700 px-2.5 py-1 text-xs font-medium text-surface-200"
              >
                {{ cat }}
              </span>
            </div>
          </div>
        </article>
      </div>

      <!-- Bottom blend into surface-900 -->
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-16 bg-gradient-to-b from-transparent to-surface-900"
        aria-hidden="true"
      />
    </header>

    <!-- Sticky Filter & Search Bar -->
    <div
      class="sticky top-0 z-20 w-full bg-gradient-to-b from-surface-900 via-surface-900 via-70% to-transparent pt-10 lg:pt-20 pb-10 lg:pb-14"
    >
      <div class="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-3 px-6">
        <div class="flex flex-wrap items-center gap-3">
          <FilterPill
            label="All"
            :active="selectedCategories.length === 0"
            @click="selectAllCategories"
          />
          <FilterPill
            v-for="category in BLOG_CATEGORIES"
            :key="category"
            :label="category"
            :active="selectedCategories.includes(category)"
            @click="toggleCategory(category)"
          />
        </div>

        <!-- Search Input -->
        <label
          class="flex h-13 w-full sm:w-72 items-center justify-between gap-3 rounded-full border-2 border-transparent bg-surface-800 px-6 transition-colors focus-within:border-violet-800"
        >
          <span class="sr-only">Search blog articles</span>
          <input
            v-model="searchQuery"
            type="search"
            placeholder="Search.."
            class="w-full bg-transparent text-lg xl:text-xl font-semibold leading-none text-surface-50 placeholder:text-surface-500 outline-none"
          />
          <img
            src="/assets/icon-search.svg"
            alt=""
            width="22"
            height="22"
            aria-hidden="true"
            class="shrink-0"
          />
        </label>
      </div>
    </div>

    <!-- Blog Articles List -->
    <section
      aria-label="Blog Articles"
      class="mx-auto flex w-full max-w-6xl flex-col gap-10 px-6 pb-24"
    >
      <!-- Loading Skeletons -->
      <template v-if="isLoading">
        <div
          v-for="n in 3"
          :key="n"
          class="h-84 w-full animate-pulse rounded-4xl bg-surface-800/70"
        />
      </template>

      <!-- Article Cards -->
      <template v-else-if="filteredPosts.length > 0">
        <router-link
          v-for="post in filteredPosts"
          :key="post.id"
          :to="{ name: 'BlogDetail', params: { slug: post.slug } }"
          class="group flex flex-col md:flex-row items-start gap-7 md:gap-12 lg:gap-16 rounded-4xl bg-surface-800 p-6 sm:p-10 md:p-12 transition-all duration-200 hover:bg-surface-700/80 hover:ring-2 hover:ring-violet-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-violet-800"
        >
          <!-- Square Rounded Thumbnail -->
          <img
            :src="post.thumbnailImage"
            :alt="post.title"
            width="288"
            height="288"
            class="h-56 w-full md:size-72 shrink-0 rounded-3xl md:rounded-4xl object-cover"
          />

          <!-- Article Copy -->
          <div class="flex min-w-0 flex-1 flex-col justify-between md:min-h-72">
            <div>
              <h2 class="text-2xl font-semibold leading-snug text-surface-50 transition-colors group-hover:text-white">
                {{ post.title }}
              </h2>
              <div class="mt-2.5 flex flex-wrap items-center gap-2 text-sm text-surface-400">
                <span>{{ formatDate(post.publishedAt) }}</span>
                <span aria-hidden="true">&middot;</span>
                <span class="inline-flex items-center gap-1.5 text-surface-200">
                  <img
                    :src="post.author.avatar"
                    :alt="post.author.name"
                    width="20"
                    height="20"
                    class="size-5 shrink-0 rounded-full bg-surface-700 object-cover"
                    @error="handleAvatarError"
                  />
                  <span>{{ post.author.name }}</span>
                </span>
                <span aria-hidden="true">&middot;</span>
                <span>{{ post.readTimeMinutes }} min read</span>
              </div>
              <p
                class="mt-5 line-clamp-5 text-lg sm:text-xl lg:text-2xl font-normal leading-snug text-surface-200"
              >
                {{ post.excerpt }}
              </p>
            </div>

            <div class="mt-6 flex flex-wrap items-center justify-between gap-4">
              <span
                class="inline-flex items-center gap-2 text-xl sm:text-2xl font-normal text-surface-50 transition-colors group-hover:text-surface-200"
              >
                Read more...
              </span>

              <div class="flex flex-wrap items-center gap-2">
                <span
                  v-for="cat in post.categories"
                  :key="cat"
                  class="rounded-md bg-surface-700 px-2.5 py-1 text-xs font-medium text-surface-200"
                >
                  {{ cat }}
                </span>
              </div>
            </div>
          </div>
        </router-link>
      </template>

      <!-- Empty Search State -->
      <div
        v-else
        class="flex flex-col items-center justify-center rounded-4xl bg-surface-800 px-8 py-16 text-center"
      >
        <p class="text-2xl font-semibold text-surface-50">No articles found</p>
        <p class="mt-2 max-w-md text-base text-surface-200">
          No blog posts matched your selected tags or search phrase.
        </p>
        <button
          type="button"
          class="mt-6 inline-flex h-13 items-center justify-center rounded-full bg-violet-800 px-6 text-xl font-semibold text-white violet-glow transition-colors hover:bg-violet-900 cursor-pointer"
          @click="resetFilters"
        >
          Clear filters
        </button>
      </div>
    </section>
  </div>
</template>
