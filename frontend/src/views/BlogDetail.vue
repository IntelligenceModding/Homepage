<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import SiteNavbar from '@/components/SiteNavbar.vue';
import MarkdownContent from '@/components/MarkdownContent.vue';
import {
  fetchBlogPostBySlug,
  fetchBlogPosts,
  isPostLiked,
  togglePostLike,
} from '@/services/contentService';
import { formatDate } from '@/scripts/utils';
import { useUserStore } from '@/stores/user';
import type { BlogPost } from '@/types/models';

const route = useRoute();
const userStore = useUserStore();
const post = ref<BlogPost | undefined>(undefined);
const morePosts = ref<BlogPost[]>([]);
const isLoading = ref(true);
const liked = ref(false);

const displayedLikes = computed(() => {
  if (!post.value) return 0;
  return post.value.likes + (liked.value ? 1 : 0);
});

async function loadPost(slug: string): Promise<void> {
  isLoading.value = true;
  try {
    const [found, all] = await Promise.all([fetchBlogPostBySlug(slug), fetchBlogPosts()]);
    post.value = found;
    liked.value = found ? isPostLiked(found.id) : false;
    morePosts.value = all.filter((item) => item.slug !== slug).slice(0, 2);
    if (found) {
      document.title = `${found.title} — Intelligence Modding`;
    }
  } finally {
    isLoading.value = false;
  }
}

function handleToggleLike(): void {
  if (!post.value) return;
  liked.value = togglePostLike(post.value.id, post.value.slug);
}

onMounted(() => {
  loadPost(String(route.params.slug ?? ''));
});

watch(
  () => route.params.slug,
  (newSlug) => {
    if (typeof newSlug === 'string') {
      loadPost(newSlug);
    }
  },
);
</script>

<template>
  <div>
    <!-- Full-Bleed Article Cover Hero -->
    <header class="relative flex min-h-96 lg:h-192 w-full flex-col overflow-hidden">
      <img
        :src="post?.coverImage ?? '/backgrounds/bg-shrine-overlook.jpg'"
        :alt="post?.title ?? 'Blog article header'"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div
        class="absolute inset-0 bg-gradient-to-b from-surface-900/55 via-transparent to-surface-900/70"
        aria-hidden="true"
      />
      <SiteNavbar />
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-24 bg-gradient-to-b from-transparent to-surface-900"
        aria-hidden="true"
      />
    </header>

    <!-- Loading Skeleton -->
    <div v-if="isLoading" class="mx-auto w-full max-w-6xl space-y-6 px-6 py-20">
      <div class="h-10 w-2/3 animate-pulse rounded-2xl bg-surface-800" />
      <div class="h-44 w-full animate-pulse rounded-3xl bg-surface-800/70" />
    </div>

    <!-- Article Body -->
    <article v-else-if="post" class="w-full overflow-x-clip py-16 lg:py-24">
      <!-- Article Header -->
      <div class="mx-auto w-full max-w-6xl px-6">
        <div class="flex flex-wrap items-center justify-between gap-4">
          <router-link
            to="/blog"
            class="inline-flex items-center gap-2 text-base font-semibold text-surface-400 transition-colors hover:text-surface-50"
          >
            <i class="pi pi-arrow-left text-xs" />
            <span>Back to Blog</span>
          </router-link>

          <router-link
            v-if="userStore.isLoggedIn"
            :to="`/studio/posts/${post.slug}`"
            class="inline-flex h-10 items-center justify-center gap-2 rounded-full border border-surface-700 bg-surface-800 px-5 text-sm font-semibold text-surface-50 transition-colors hover:border-violet-800 hover:bg-violet-800"
          >
            <i class="pi pi-pencil text-xs" aria-hidden="true" />
            <span>Edit Post</span>
          </router-link>
        </div>

        <h1 class="mt-6 text-3xl sm:text-4xl font-semibold leading-tight text-surface-50">
          {{ post.title }}
        </h1>

        <div class="mt-5 flex flex-wrap items-center justify-between gap-4 border-b border-surface-800 pb-6">
          <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-base text-surface-400">
            <div class="flex items-center gap-2.5 text-surface-50">
              <img
                :src="post.author.avatar"
                :alt="post.author.name"
                width="32"
                height="32"
                class="size-8 rounded-full bg-surface-800 object-cover"
              />
              <span class="font-semibold">{{ post.author.name }}</span>
            </div>
            <span aria-hidden="true">&middot;</span>
            <span>{{ formatDate(post.publishedAt) }}</span>
            <span aria-hidden="true">&middot;</span>
            <span>{{ post.readTimeMinutes }} min read</span>
            <div class="flex flex-wrap items-center gap-2">
              <span
                v-for="cat in post.categories"
                :key="cat"
                class="rounded-md bg-surface-700 px-2.5 py-0.5 text-xs font-medium text-surface-200"
              >
                {{ cat }}
              </span>
            </div>
          </div>

          <button
            type="button"
            :aria-pressed="liked"
            class="inline-flex items-center gap-2 rounded-full border px-4 py-1.5 text-sm font-semibold transition-all cursor-pointer"
            :class="
              liked
                ? 'border-violet-800 bg-violet-800 text-white violet-glow'
                : 'border-surface-700 bg-surface-800 text-surface-200 hover:border-violet-800'
            "
            @click="handleToggleLike"
          >
            <i :class="liked ? 'pi pi-heart-fill' : 'pi pi-heart'" class="text-sm" />
            <span>{{ displayedLikes }}</span>
          </button>
        </div>
      </div>

      <!-- Markdown Article Body (preferred) or Legacy Editorial Blocks -->
      <div
        v-if="post.bodyMarkdown && (!post.content || post.content.length === 0)"
        class="mx-auto mt-12 w-full max-w-6xl px-6"
      >
        <MarkdownContent :source="post.bodyMarkdown" variant="article" />
      </div>

      <div v-else class="mt-12 space-y-8">
        <template v-for="(block, idx) in post.content" :key="idx">
          <!-- Paragraph -->
          <p
            v-if="block.type === 'paragraph'"
            class="mx-auto w-full max-w-6xl px-6 text-lg sm:text-xl lg:text-2xl font-normal leading-relaxed text-surface-50/95"
          >
            {{ block.text }}
          </p>

          <!-- Subheading -->
          <h2
            v-else-if="block.type === 'heading'"
            class="mx-auto w-full max-w-6xl px-6 pt-6 text-2xl sm:text-3xl font-semibold leading-tight text-surface-50"
          >
            {{ block.text }}
          </h2>

          <!-- Quote -->
          <blockquote
            v-else-if="block.type === 'quote'"
            class="mx-auto w-full max-w-6xl px-6"
          >
            <div class="rounded-3xl border-l-4 border-violet-800 bg-surface-800 p-6 sm:p-8">
              <p class="text-xl italic leading-relaxed text-surface-50">
                "{{ block.text }}"
              </p>
              <footer v-if="block.author" class="mt-3 text-sm font-semibold text-surface-400">
                — {{ block.author }}
              </footer>
            </div>
          </blockquote>

          <!-- Right-Bleed Image -->
          <figure
            v-else-if="block.type === 'image' && block.align === 'right-bleed'"
            class="my-12 lg:my-16 px-6 lg:px-0 lg:ml-[max(1.5rem,calc((100%-69rem)/2))]"
          >
            <img
              :src="block.src"
              :alt="block.alt"
              class="h-64 sm:h-104 lg:h-156 w-full rounded-3xl lg:rounded-r-none lg:rounded-l-2xl object-cover"
            />
            <figcaption
              v-if="block.caption"
              class="mt-3 text-sm text-surface-400 lg:pr-6"
            >
              {{ block.caption }}
            </figcaption>
          </figure>

          <!-- Left-Bleed Image -->
          <figure
            v-else-if="block.type === 'image' && block.align === 'left-bleed'"
            class="my-12 lg:my-16 px-6 lg:px-0 lg:mr-[max(1.5rem,calc((100%-69rem)/2))]"
          >
            <img
              :src="block.src"
              :alt="block.alt"
              class="h-64 sm:h-104 lg:h-164 w-full rounded-3xl lg:rounded-l-none lg:rounded-r-2xl object-cover"
            />
            <figcaption
              v-if="block.caption"
              class="mt-3 text-sm text-surface-400 lg:pl-[max(1.5rem,calc((100%-69rem)/2))]"
            >
              {{ block.caption }}
            </figcaption>
          </figure>

          <!-- Standard Inline Image -->
          <figure v-else-if="block.type === 'image'" class="mx-auto my-12 w-full max-w-6xl px-6">
            <img
              :src="block.src"
              :alt="block.alt"
              class="h-64 sm:h-110 w-full rounded-4xl object-cover"
            />
            <figcaption v-if="block.caption" class="mt-3 text-sm text-surface-400">
              {{ block.caption }}
            </figcaption>
          </figure>
        </template>
      </div>

      <!-- More Articles -->
      <div
        v-if="morePosts.length > 0"
        class="mx-auto mt-20 w-full max-w-6xl border-t border-surface-800 px-6 pt-12"
      >
        <h2 class="text-3xl font-semibold text-surface-50">More Articles</h2>
        <div class="mt-6 grid grid-cols-1 md:grid-cols-2 gap-6">
          <router-link
            v-for="related in morePosts"
            :key="related.id"
            :to="{ name: 'BlogDetail', params: { slug: related.slug } }"
            class="group flex flex-col justify-between rounded-4xl bg-surface-800 p-6 transition-all hover:bg-surface-700/80 hover:ring-2 hover:ring-violet-800"
          >
            <div>
              <p class="text-sm text-surface-400">
                {{ formatDate(related.publishedAt) }} &middot; {{ related.categories.join(', ') }}
              </p>
              <h3 class="mt-2 text-2xl font-semibold leading-snug text-surface-50 transition-colors group-hover:text-white">
                {{ related.title }}
              </h3>
              <p class="mt-2 line-clamp-2 text-base text-surface-200">
                {{ related.excerpt }}
              </p>
            </div>
            <span class="mt-5 text-lg text-surface-50 transition-colors group-hover:text-surface-200">
              Read more...
            </span>
          </router-link>
        </div>
      </div>
    </article>

    <!-- Not Found -->
    <div v-else class="mx-auto max-w-xl px-6 py-24 text-center">
      <div class="rounded-4xl bg-surface-800 p-12">
        <h1 class="text-3xl font-semibold text-surface-50">Article not found</h1>
        <p class="mt-3 text-base text-surface-200">
          The blog entry you requested could not be found.
        </p>
        <router-link
          to="/blog"
          class="mt-6 inline-flex h-13 items-center justify-center rounded-full bg-violet-800 px-6 text-xl font-semibold text-white violet-glow transition-colors hover:bg-violet-900"
        >
          Back to Blog
        </router-link>
      </div>
    </div>
  </div>
</template>
