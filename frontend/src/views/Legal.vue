<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import SiteNavbar from '@/components/SiteNavbar.vue';

defineOptions({ name: 'LegalPage' });

const route = useRoute();

const isPrivacy = computed(() => route.meta.legalType === 'privacy');
</script>

<template>
  <div>
    <!-- Compact Top Banner -->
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
      <div class="absolute inset-0 bg-surface-800/60" aria-hidden="true" />
      <SiteNavbar />
    </header>

    <section class="mx-auto w-full max-w-6xl px-6 py-16 lg:py-20">
      <router-link
        to="/"
        class="mb-8 inline-flex items-center gap-2 text-base font-semibold text-surface-400 transition-colors hover:text-surface-50"
      >
        <i class="pi pi-arrow-left text-xs" />
        <span>Back to Homepage</span>
      </router-link>

      <article class="space-y-6 rounded-4xl bg-surface-800 p-8 sm:p-12">
        <template v-if="isPrivacy">
          <h1 class="text-3xl sm:text-4xl font-semibold text-surface-50">Privacy Policy</h1>
          <p class="text-lg leading-relaxed text-surface-200">
            Intelligence Modding respects your privacy. This website is designed to minimize data
            collection and does not deploy third-party advertising trackers.
          </p>
          <div class="space-y-4 text-base leading-relaxed text-surface-200">
            <h2 class="pt-2 text-2xl font-semibold text-surface-50">1. Local Storage</h2>
            <p>
              We use browser local storage solely for optional client-side preferences (such as
              remembering liked blog entries or authenticated admin sessions).
            </p>
            <h2 class="pt-2 text-2xl font-semibold text-surface-50">2. External Links</h2>
            <p>
              Links to external platforms including Modrinth, CurseForge, GitHub, YouTube, and
              partner websites are governed by the respective platform's privacy policy.
            </p>
            <h2 class="pt-2 text-2xl font-semibold text-surface-50">3. Contact</h2>
            <p>
              For privacy inquiries, contact us at
              <a
                href="mailto:contact@intelligence-modding.de"
                class="text-surface-50 underline decoration-sky-800 underline-offset-4 transition-colors hover:text-surface-200"
              >
                contact@intelligence-modding.de
              </a>
              .
            </p>
          </div>
        </template>

        <template v-else>
          <h1 class="text-3xl sm:text-4xl font-semibold text-surface-50">Imprint</h1>
          <p class="text-lg leading-relaxed text-surface-200">
            Information about the operators of the Intelligence Modding project website.
          </p>
          <div class="space-y-4 text-base leading-relaxed text-surface-200">
            <h2 class="pt-2 text-2xl font-semibold text-surface-50">Responsible Team</h2>
            <p>
              Intelligence Modding Team<br />
              Email:
              <a
                href="mailto:contact@intelligence-modding.de"
                class="text-surface-50 underline decoration-sky-800 underline-offset-4 transition-colors hover:text-surface-200"
              >
                contact@intelligence-modding.de
              </a>
            </p>
            <h2 class="pt-2 text-2xl font-semibold text-surface-50">Disclaimer</h2>
            <p>
              NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR
              MICROSOFT. All mods, modpacks, and resource packs listed on this site are community
              creations.
            </p>
          </div>
        </template>
      </article>
    </section>
  </div>
</template>
