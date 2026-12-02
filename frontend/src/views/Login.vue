<script setup lang="ts">
import { ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import InputText from 'primevue/inputtext';
import { auth } from '@/scripts/data';

defineOptions({ name: 'LoginPage' });

const route = useRoute();
const router = useRouter();
const username = ref('');
const password = ref('');
const showPassword = ref(false);
const invalid = ref(false);
const isSubmitting = ref(false);

async function login(): Promise<void> {
  if (!username.value.trim() || !password.value) {
    invalid.value = true;
    return;
  }

  invalid.value = false;
  isSubmitting.value = true;

  try {
    const valid = await auth(username.value.trim(), password.value);
    if (valid) {
      const redirect = typeof route.query.redirect === 'string' ? route.query.redirect : '/studio';
      await router.push(redirect);
    } else {
      invalid.value = true;
      password.value = '';
    }
  } finally {
    isSubmitting.value = false;
  }
}
</script>

<template>
  <div class="relative flex min-h-screen w-full items-center justify-center overflow-hidden bg-surface-900 px-6 py-16">
    <img
      src="/backgrounds/bg-island-sunset.jpg"
      alt=""
      aria-hidden="true"
      class="absolute inset-0 size-full object-cover opacity-45"
    />
    <div
      class="absolute inset-0 bg-gradient-to-b from-surface-900/70 via-surface-900/80 to-surface-900"
      aria-hidden="true"
    />

    <form
      class="relative z-10 w-full max-w-md rounded-4xl border border-surface-700 bg-surface-800/95 p-8 sm:p-12 text-center shadow-2xl shadow-black/50 backdrop-blur-md"
      @submit.prevent="login"
    >
      <router-link to="/" class="inline-flex flex-col items-center gap-4">
        <img
          src="/intelligence_small.webp"
          alt="Intelligence Modding Logo"
          width="72"
          height="72"
          decoding="async"
          class="size-18 rounded-2xl object-cover"
        />
        <span class="text-3xl font-semibold tracking-tight text-surface-50">
          Intelligence Modding
        </span>
      </router-link>

      <p class="mt-2 mb-8 text-base text-surface-400">
        Sign in to manage blog entries and projects
      </p>

      <div class="flex flex-col gap-4 text-left">
        <label class="block">
          <span class="sr-only">Username or Email</span>
          <InputText
            v-model="username"
            type="text"
            autocomplete="username"
            placeholder="Username or Email"
            class="!w-full !rounded-full !border-2 !border-surface-700 !bg-surface-900 !px-6 !py-3.5 !text-lg !text-surface-50 placeholder:!text-surface-500 focus:!border-violet-800 !outline-none"
          />
        </label>

        <label class="relative block">
          <span class="sr-only">Password</span>
          <InputText
            v-model="password"
            :type="showPassword ? 'text' : 'password'"
            autocomplete="current-password"
            placeholder="Password"
            class="!w-full !rounded-full !border-2 !border-surface-700 !bg-surface-900 !py-3.5 !pl-6 !pr-14 !text-lg !text-surface-50 placeholder:!text-surface-500 focus:!border-violet-800 !outline-none"
          />
          <button
            type="button"
            class="absolute right-3 top-1/2 inline-flex size-9 -translate-y-1/2 items-center justify-center rounded-full text-surface-400 transition-colors hover:bg-surface-800 hover:text-surface-50 focus-visible:outline-2 focus-visible:outline-violet-800 cursor-pointer"
            :aria-label="showPassword ? 'Hide password' : 'Show password'"
            :aria-pressed="showPassword"
            @click="showPassword = !showPassword"
          >
            <i :class="showPassword ? 'pi pi-eye-slash' : 'pi pi-eye'" class="text-base" />
          </button>
        </label>
      </div>

      <button
        type="submit"
        :disabled="isSubmitting"
        class="mt-8 inline-flex h-13 w-full max-w-52 items-center justify-center rounded-full bg-violet-800 px-8 text-xl font-semibold text-white violet-glow transition-all hover:bg-violet-900 disabled:opacity-60 cursor-pointer"
      >
        {{ isSubmitting ? 'Signing in...' : 'Sign In' }}
      </button>

      <p
        v-if="invalid"
        role="alert"
        class="mt-5 rounded-xl border border-sky-800 bg-surface-900 px-4 py-2 text-sm font-semibold text-surface-200"
      >
        Invalid credentials or backend offline
      </p>

      <div class="mt-8 border-t border-surface-700 pt-6">
        <router-link
          to="/"
          class="inline-flex items-center gap-2 text-sm font-semibold text-surface-400 transition-colors hover:text-surface-50"
        >
          <i class="pi pi-arrow-left text-xs" />
          <span>Return to Homepage</span>
        </router-link>
      </div>
    </form>
  </div>
</template>
