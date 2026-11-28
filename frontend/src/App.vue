<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import Toast from 'primevue/toast';
import SiteFooter from '@/components/SiteFooter.vue';

const route = useRoute();

const showLayout = computed(() => {
  return !route.meta.layout || route.meta.layout !== 'empty';
});
</script>

<template>
  <Toast />
  <div v-if="showLayout" class="flex min-h-screen flex-col bg-surface-900 text-surface-50">
    <main class="flex-grow">
      <router-view />
    </main>
    <SiteFooter />
  </div>
  <div v-else class="min-h-screen bg-surface-900 text-surface-50">
    <router-view />
  </div>
</template>
