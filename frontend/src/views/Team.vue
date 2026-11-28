<script setup lang="ts">
import { ref } from 'vue';
import SiteNavbar from '@/components/SiteNavbar.vue';
import { PARTNERS, TEAM_MEMBERS, TEAM_STORY_PARAGRAPHS } from '@/data/teamData';

defineOptions({ name: 'TeamPartnersPage' });

const teamMembers = TEAM_MEMBERS;
const partners = PARTNERS;
const copiedCode = ref<string | null>(null);

interface TextSegment {
  text: string;
  isCode: boolean;
}

function splitParagraphByCode(paragraph: string, code?: string): TextSegment[] {
  if (!code) {
    return [{ text: paragraph, isCode: false }];
  }
  const escaped = code.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const regex = new RegExp(`(\\b${escaped}\\b)`, 'gi');
  return paragraph
    .split(regex)
    .filter((part) => part.length > 0)
    .map((part) => ({
      text: part,
      isCode: part.toLowerCase() === code.toLowerCase(),
    }));
}

async function copyInlineCode(code: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(code);
    copiedCode.value = code;
    window.setTimeout(() => {
      if (copiedCode.value === code) {
        copiedCode.value = null;
      }
    }, 2000);
  } catch {
    // Ignore clipboard permission errors
  }
}
</script>

<template>
  <div>
    <!-- Full-Bleed Team Hero -->
    <header class="relative flex min-h-104 lg:h-192 w-full flex-col overflow-hidden">
      <img
        src="/backgrounds/bg-moon-pagoda.jpg"
        alt="Starry Minecraft night with glowing moon and red pagoda"
        class="absolute inset-0 size-full object-cover object-center"
      />
      <div
        class="absolute inset-0 bg-gradient-to-b from-surface-900/55 via-transparent to-surface-900/75"
        aria-hidden="true"
      />
      <SiteNavbar />
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-24 bg-gradient-to-b from-transparent to-surface-900"
        aria-hidden="true"
      />
    </header>

    <!-- Meet Our Team Section -->
    <section
      aria-labelledby="team-heading"
      class="mx-auto w-full max-w-6xl px-6 pt-20 lg:pt-28"
    >
      <h1 id="team-heading" class="text-3xl sm:text-4xl font-semibold leading-tight text-surface-50">
        Meet our team!
      </h1>

      <!-- 3-Column Team Grid -->
      <div class="mt-12 grid grid-cols-1 md:grid-cols-3 gap-6">
        <article
          v-for="member in teamMembers"
          :key="member.id"
          class="flex min-h-136 flex-col items-center rounded-4xl bg-surface-800 px-6 py-8 text-center transition-all duration-200 hover:ring-2 hover:ring-violet-800"
        >
          <!-- Circular Avatar Container -->
          <div
            class="flex size-52 shrink-0 items-center justify-center overflow-hidden rounded-full bg-surface-900/70 ring-4 ring-surface-900 shadow-lg"
          >
            <img
              :src="member.avatar"
              :alt="member.name"
              width="208"
              height="208"
              class="size-full"
              :class="member.avatarFit === 'contain' ? 'object-contain p-2' : 'object-cover'"
            />
          </div>

          <h2 class="mt-6 text-2xl font-semibold leading-tight text-surface-50">
            {{ member.name }}
          </h2>
          <p class="mt-1 text-sm font-medium text-surface-400">
            {{ member.role }}
          </p>

          <p class="mt-4 max-w-xs text-lg font-normal leading-snug text-surface-200">
            {{ member.bio }}
          </p>

          <!-- Social Links with Violet-800 Hover -->
          <div class="mt-auto flex flex-wrap items-center justify-center gap-5 pt-7">
            <a
              v-if="member.socials.x"
              :href="member.socials.x"
              target="_blank"
              rel="noopener noreferrer"
              :aria-label="`${member.name} on X`"
              class="group inline-flex size-9 items-center justify-center"
            >
              <img
                src="/assets/social-x.png"
                alt=""
                width="36"
                height="36"
                class="social-icon-hover size-9 object-contain"
              />
            </a>
            <a
              v-if="member.socials.github"
              :href="member.socials.github"
              target="_blank"
              rel="noopener noreferrer"
              :aria-label="`${member.name} on GitHub`"
              class="group inline-flex size-9 items-center justify-center"
            >
              <img
                src="/assets/social-github.png"
                alt=""
                width="36"
                height="36"
                class="social-icon-hover size-9 object-contain"
              />
            </a>
            <a
              v-if="member.socials.instagram"
              :href="member.socials.instagram"
              target="_blank"
              rel="noopener noreferrer"
              :aria-label="`${member.name} on Instagram`"
              class="group inline-flex size-9 items-center justify-center"
            >
              <img
                src="/assets/social-instagram.png"
                alt=""
                width="36"
                height="36"
                class="social-icon-hover size-9 object-contain"
              />
            </a>
            <a
              v-if="member.socials.youtube"
              :href="member.socials.youtube"
              target="_blank"
              rel="noopener noreferrer"
              :aria-label="`${member.name} on YouTube`"
              class="inline-flex size-9 items-center justify-center text-surface-50 transition-all hover:-translate-y-0.5 hover:text-violet-800"
            >
              <i class="pi pi-youtube text-3xl" aria-hidden="true" />
            </a>
            <a
              v-if="member.socials.modrinth"
              :href="member.socials.modrinth"
              target="_blank"
              rel="noopener noreferrer"
              class="rounded-md bg-surface-700 px-3 py-1 text-xs font-medium text-surface-200 transition-colors hover:bg-violet-800 hover:text-surface-50"
            >
              Modrinth
            </a>
            <a
              v-if="member.socials.curseforge"
              :href="member.socials.curseforge"
              target="_blank"
              rel="noopener noreferrer"
              class="rounded-md bg-surface-700 px-3 py-1 text-xs font-medium text-surface-200 transition-colors hover:bg-violet-800 hover:text-surface-50"
            >
              CurseForge
            </a>
          </div>
        </article>
      </div>

      <!-- Team Story Copy -->
      <div class="mt-16 lg:mt-20 space-y-5 text-lg sm:text-xl lg:text-2xl font-normal leading-relaxed text-surface-50/95">
        <p v-for="(paragraph, idx) in TEAM_STORY_PARAGRAPHS" :key="idx">
          {{ paragraph }}
        </p>
      </div>
    </section>

    <!-- Partners Section: Matched to Team Member Cards -->
    <section
      aria-labelledby="partners-heading"
      class="mx-auto mt-24 lg:mt-28 w-full max-w-6xl px-6 pb-24"
    >
      <h2
        id="partners-heading"
        class="mb-12 text-3xl sm:text-4xl font-semibold leading-tight text-surface-50"
      >
        Our Partners:
      </h2>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-6 items-stretch">
        <article
          v-for="partner in partners"
          :key="partner.id"
          class="flex min-h-136 flex-col items-center rounded-4xl bg-surface-800 px-6 sm:px-8 py-8 text-center transition-all duration-200 hover:ring-2 hover:ring-violet-800"
        >
          <!-- Circular Logo Emblem Container -->
          <div
            class="flex size-52 shrink-0 items-center justify-center overflow-hidden rounded-full bg-surface-900 ring-4 ring-surface-900 shadow-lg"
          >
            <img
              v-if="partner.logoImage"
              :src="partner.logoImage"
              :alt="`${partner.name} Logo`"
              class="size-30 object-contain drop-shadow-md"
            />
            <span
              v-else
              class="px-4 text-xl font-bold tracking-widest text-surface-50 drop-shadow-sm"
            >
              {{ partner.logoText }}
            </span>
          </div>

          <h3 class="mt-6 text-2xl font-semibold leading-tight text-surface-50">
            {{ partner.name }}
          </h3>
          <p class="mt-1 text-sm font-medium text-surface-400">
            {{ partner.tagline }}
          </p>

          <!-- Centered Partner Description with Inline Clickable Discount Code -->
          <div class="mt-5 max-w-md space-y-3 text-base lg:text-lg font-normal leading-relaxed text-surface-200">
            <p v-for="(paragraph, pIdx) in partner.paragraphs" :key="pIdx">
              <template
                v-for="(segment, sIdx) in splitParagraphByCode(paragraph, partner.highlightCode)"
                :key="sIdx"
              >
                <button
                  v-if="segment.isCode"
                  type="button"
                  class="mx-0.5 inline-flex items-center gap-1 rounded-md border border-sky-800 bg-sky-900 px-2 py-0.5 font-mono text-sm font-semibold text-surface-50 align-baseline transition-colors hover:border-violet-800 hover:bg-violet-800 cursor-pointer"
                  :title="`Click to copy code: ${segment.text}`"
                  @click="copyInlineCode(segment.text)"
                >
                  <span>{{ segment.text }}</span>
                  <i
                    :class="
                      copiedCode === segment.text
                        ? 'pi pi-check text-xs text-surface-50'
                        : 'pi pi-copy text-xs text-surface-200'
                    "
                    aria-hidden="true"
                  />
                </button>
                <template v-else>{{ segment.text }}</template>
              </template>
            </p>
          </div>

          <!-- Centered Bottom Action Pills -->
          <div class="mt-auto flex flex-wrap items-center justify-center gap-3 pt-7">
            <a
              :href="partner.websiteUrl"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex h-12 items-center justify-center gap-2 rounded-full bg-violet-800 px-6 text-lg sm:text-xl font-semibold leading-none text-white violet-glow transition-colors hover:bg-violet-900"
            >
              <img
                src="/assets/icon-external-arrow.svg"
                alt=""
                width="14"
                height="14"
                aria-hidden="true"
                class="shrink-0"
              />
              <span>{{ partner.websiteLabel ?? 'Website' }}</span>
            </a>

            <a
              v-for="extraLink in partner.extraLinks"
              :key="extraLink.label"
              :href="extraLink.url"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex h-12 items-center justify-center gap-2 rounded-full border border-surface-700 bg-surface-900 px-5 text-base sm:text-lg font-semibold leading-none text-surface-50 transition-colors hover:border-violet-800 hover:text-surface-200"
            >
              <img
                src="/assets/icon-external-arrow.svg"
                alt=""
                width="14"
                height="14"
                aria-hidden="true"
                class="shrink-0"
              />
              <span>{{ extraLink.label }}</span>
            </a>
          </div>
        </article>
      </div>
    </section>
  </div>
</template>
