<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { logout } from '@/scripts/utils';
import { useUserStore } from '@/stores/user';

const route = useRoute();
const userStore = useUserStore();
const mobileMenuOpen = ref(false);

const navItems = computed(() => {
  const items = [
    { name: 'Blog', to: '/blog' },
    { name: 'Team & Partners', to: '/team' },
  ];
  if (userStore.isLoggedIn || route.path.startsWith('/studio')) {
    items.push({ name: 'Editor', to: '/studio' });
  }
  return items;
});

const isBlogActive = computed(() => route.path.startsWith('/blog'));
const isTeamActive = computed(
  () => route.path === '/team' || route.path === '/about' || route.path === '/partners',
);
const isStudioActive = computed(() => route.path.startsWith('/studio'));

function isItemActive(to: string): boolean {
  if (to === '/blog') return isBlogActive.value;
  if (to === '/team') return isTeamActive.value;
  if (to === '/studio') return isStudioActive.value;
  return route.path === to;
}

async function handleLogout(): Promise<void> {
  mobileMenuOpen.value = false;
  await logout();
}

watch(
  () => route.fullPath,
  () => {
    mobileMenuOpen.value = false;
  },
);
</script>

<template>
  <nav
    class="relative z-30 mx-auto w-full max-w-6xl px-6 pt-9 pb-4"
    aria-label="Global Navigation"
  >
    <div class="flex items-center justify-between gap-4">
      <!-- Brand -->
      <router-link
        to="/"
        class="group flex items-center gap-5 rounded-2xl focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-violet-800"
      >
        <img
          src="/BH_INH_Logo_2.png"
          alt="Intelligence Modding Logo"
          width="72"
          height="72"
          class="size-14 sm:size-18 shrink-0 rounded-2xl object-cover transition-transform duration-200 group-hover:scale-105"
        />
        <span class="text-xl sm:text-2xl font-semibold tracking-tight text-surface-50 drop-shadow-sm">
          Intelligence
        </span>
      </router-link>

      <!-- Desktop Nav Links -->
      <div class="hidden md:flex items-center gap-6">
        <router-link
          v-for="item in navItems"
          :key="item.to"
          :to="item.to"
          class="inline-flex h-13 items-center justify-center rounded-full px-6 text-2xl leading-none transition-all duration-150"
          :class="
            isItemActive(item.to)
              ? 'bg-violet-800 font-semibold text-white violet-glow'
              : 'font-normal text-surface-50 hover:text-surface-200'
          "
        >
          {{ item.name }}
        </router-link>
        <button
          v-if="userStore.isLoggedIn"
          type="button"
          class="inline-flex h-11 items-center justify-center gap-2 rounded-full border border-surface-700 bg-surface-800/80 px-5 text-base font-semibold text-surface-200 transition-colors hover:border-violet-800 hover:text-surface-50 cursor-pointer"
          aria-label="Sign out"
          @click="handleLogout"
        >
          <i class="pi pi-sign-out text-sm" />
          <span>Logout</span>
        </button>
      </div>

      <!-- Mobile Menu Button -->
      <button
        type="button"
        class="inline-flex md:hidden size-12 items-center justify-center rounded-full border border-surface-700 bg-surface-800/80 text-surface-50 backdrop-blur-sm transition-colors hover:border-violet-800 cursor-pointer"
        :aria-expanded="mobileMenuOpen"
        aria-label="Toggle navigation menu"
        @click="mobileMenuOpen = !mobileMenuOpen"
      >
        <i :class="mobileMenuOpen ? 'pi pi-times' : 'pi pi-bars'" class="text-lg" />
      </button>
    </div>

    <!-- Mobile Dropdown Menu -->
    <transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="opacity-0 -translate-y-2"
      enter-to-class="opacity-100 translate-y-0"
      leave-active-class="transition duration-100 ease-in"
      leave-from-class="opacity-100 translate-y-0"
      leave-to-class="opacity-0 -translate-y-2"
    >
      <div
        v-if="mobileMenuOpen"
        class="mt-4 flex flex-col gap-2 rounded-3xl border border-surface-700/70 bg-surface-800/95 p-4 shadow-xl backdrop-blur-md md:hidden"
      >
        <router-link
          to="/"
          class="flex h-12 items-center rounded-full px-5 text-xl font-semibold transition-colors"
          :class="
            route.path === '/' || route.path.startsWith('/projects')
              ? 'bg-violet-800 text-white violet-glow'
              : 'text-surface-50 hover:bg-surface-700/60'
          "
        >
          Projects
        </router-link>
        <router-link
          v-for="item in navItems"
          :key="item.to"
          :to="item.to"
          class="flex h-12 items-center rounded-full px-5 text-xl font-semibold transition-colors"
          :class="
            isItemActive(item.to)
              ? 'bg-violet-800 text-white violet-glow'
              : 'text-surface-50 hover:bg-surface-700/60'
          "
        >
          {{ item.name }}
        </router-link>
        <button
          v-if="userStore.isLoggedIn"
          type="button"
          class="mt-1 flex h-12 items-center gap-2.5 rounded-full border border-surface-700 px-5 text-lg font-semibold text-surface-200 transition-colors hover:border-violet-800 hover:bg-surface-700/60 hover:text-surface-50 cursor-pointer"
          @click="handleLogout"
        >
          <i class="pi pi-sign-out text-base" />
          <span>Logout</span>
        </button>
      </div>
    </transition>
  </nav>
</template>
