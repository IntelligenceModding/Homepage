<script setup lang="ts">
import type { DitherPixel } from '@/types/DitherPixel';

// Deterministic pseudo-random pixel dither matching Figma Group 7 (19px x 19px grid over 4 rows = 76px)
const columns = 190;
const rows = 4;
const pixelSize = 19;
const probabilities = [0.85, 0.55, 0.25, 0.05];

function seededRandom(seed: number): number {
  const x = Math.sin(seed * 12.9898 + 78.233) * 43758.5453;
  return x - Math.floor(x);
}

const ditherPixels: DitherPixel[] = [];
for (let r = 0; r < rows; r++) {
  for (let c = 0; c < columns; c++) {
    const threshold = probabilities[r] ?? 0;
    if (seededRandom(r * 1009 + c * 37 + 13) < threshold) {
      ditherPixels.push({
        x: c * pixelSize,
        y: r * pixelSize,
        key: `${c}-${r}`,
      });
    }
  }
}

const footerNav = {
  main: [
    { name: 'About', href: '/about' },
    { name: 'Accessibility', href: '/accessibility' },
    { name: 'Partners', href: '/partners' },
  ],
  legal: [
    { name: 'Imprint', href: '/imprint' },
    { name: 'Privacy Policy', href: '/privacy' },
  ],
  social: [
    {
      name: 'X (formerly Twitter)',
      href: '#',
      icon: 'pi pi-twitter',
    },
    {
      name: 'GitHub',
      href: 'https://github.com/IntelligenceModding',
      icon: 'pi pi-github',
    },
    {
      name: 'YouTube',
      href: 'https://www.youtube.com/@intelligencemodding4093',
      icon: 'pi pi-youtube',
    },
  ],
};
</script>

<template>
  <footer class="mt-auto flex w-full flex-col bg-surface-800">
    <!-- Pixel Dither Transition from surface-900 into surface-800 -->
    <div class="flex h-19 w-full justify-center overflow-hidden leading-none" aria-hidden="true">
      <svg
        class="h-19 min-w-[3610px] text-surface-900"
        width="3610"
        height="76"
        viewBox="0 0 3610 76"
        xmlns="http://www.w3.org/2000/svg"
      >
        <rect
          v-for="pixel in ditherPixels"
          :key="pixel.key"
          :x="pixel.x"
          :y="pixel.y"
          width="19"
          height="19"
          fill="currentColor"
        />
      </svg>
    </div>

    <!-- Footer Columns -->
    <div
      class="mx-auto flex w-full max-w-3xl flex-col items-start justify-between gap-12 px-6 pt-12 pb-20 md:flex-row"
    >
      <!-- Left Brand Column -->
      <div class="flex max-w-xs flex-col items-start">
        <router-link to="/" class="inline-block">
          <img
            src="/BH_INH_Logo_2.png"
            alt="Intelligence Modding Logo"
            width="128"
            height="128"
            class="size-26 md:size-32 rounded-2xl object-cover opacity-90"
          />
        </router-link>
        <span class="mt-5 text-3xl font-semibold tracking-wide text-surface-50">
          Intelligence Modding
        </span>
        <span class="mt-2 text-lg font-semibold tracking-wide text-surface-200">
          Mhhh tasty mods
        </span>
      </div>

      <!-- Right Navigation, Legal & Social Links -->
      <div class="flex flex-col gap-8 text-base font-semibold text-surface-50 md:pt-4">
        <nav class="flex flex-col gap-y-3" aria-label="Footer Navigation">
          <router-link
            v-for="item in footerNav.main"
            :key="item.name"
            :to="item.href"
            class="text-surface-200 transition-colors hover:text-surface-50"
          >
            {{ item.name }}
          </router-link>
        </nav>

        <nav class="flex flex-col gap-y-2.5 text-sm font-medium text-surface-400" aria-label="Legal Links">
          <router-link
            v-for="item in footerNav.legal"
            :key="item.name"
            :to="item.href"
            class="transition-colors hover:text-surface-50"
          >
            {{ item.name }}
          </router-link>
          <router-link to="/studio" class="transition-colors hover:text-surface-50">
            Content Editor
          </router-link>
          <router-link to="/login" class="transition-colors hover:text-surface-50">
            Admin Login
          </router-link>
        </nav>

        <div class="flex items-center gap-5">
          <a
            v-for="item in footerNav.social"
            :key="item.name"
            :href="item.href"
            :target="item.href.startsWith('http') ? '_blank' : undefined"
            :rel="item.href.startsWith('http') ? 'noopener noreferrer' : undefined"
            :aria-label="item.name"
            class="text-xl text-surface-200 transition-colors hover:text-violet-800"
          >
            <i :class="item.icon" aria-hidden="true" />
          </a>
        </div>
      </div>
    </div>
  </footer>
</template>
