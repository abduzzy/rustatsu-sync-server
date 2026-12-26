<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@pinia/colada'
import { useRoute, useRouter } from 'vue-router'
import { ApiError } from '../api/client'
import { fetchManga } from '../api/manga'
import EmptyState from '../components/EmptyState.vue'
import MangaCover from '../components/MangaCover.vue'
import { formatName, formatRating } from '../utils/format'

const route = useRoute()
const router = useRouter()

const { data: manga, error, isPending } = useQuery({
  key: () => ['manga', String(route.params.id)],
  query: ({ signal }) => fetchManga(String(route.params.id), signal),
  // These details hardly ever change.
  staleTime: 60 * 60_000,
  gcTime: 60 * 60_000,
})

const errorMessage = computed(() => {
  if (!error.value) return ''
  return error.value instanceof ApiError && error.value.status === 404
    ? 'Manga not found.'
    : 'Failed to load this manga.'
})

// Links come from uploads, so only follow normal web addresses.
const originalUrl = computed(() =>
  /^https?:\/\//i.test(manga.value?.public_url ?? '')
    ? manga.value?.public_url
    : undefined,
)
const facts = computed(() =>
  manga.value
    ? [
        { label: 'Rating', value: formatRating(manga.value.rating) },
        { label: 'Status', value: manga.value.state && formatName(manga.value.state) },
        { label: 'Source', value: formatName(manga.value.source) },
      ].filter((fact) => fact.value)
    : [],
)

// Goes back to the same place in the list, or to the history from a direct link.
function goBack() {
  if (window.history.state?.back) router.back()
  else void router.push('/history')
}
</script>

<template>
  <div class="relative isolate">
    <!-- The cover again, blurred, as this manga's own colours. -->
    <div v-if="manga?.cover_url" class="absolute inset-x-0 top-0 -z-10 h-72 overflow-hidden" aria-hidden="true">
      <img
        :src="manga.cover_url"
        alt=""
        referrerpolicy="no-referrer"
        class="size-full scale-125 object-cover opacity-35 blur-3xl"
        @error="($event.target as HTMLElement).remove()"
      />
      <div class="absolute inset-0 bg-linear-to-b from-transparent to-(--ui-bg)" />
    </div>

    <UContainer class="py-6 sm:py-8">
      <UButton
        icon="i-lucide-arrow-left"
        label="Back"
        color="neutral"
        variant="ghost"
        class="-ml-2.5 mb-4"
        @click="goBack"
      />

      <div v-if="isPending" class="flex flex-col gap-6 sm:flex-row sm:gap-10" aria-label="Loading">
        <USkeleton class="aspect-[2/3] w-44 rounded-lg sm:w-60" />
        <div class="flex-1 space-y-4">
          <USkeleton class="h-9 w-3/5" />
          <USkeleton class="h-4 w-2/5" />
        </div>
      </div>

      <EmptyState v-else-if="!manga" icon="i-lucide-book-x" :message="errorMessage" />

      <div v-else class="flex flex-col gap-6 sm:flex-row sm:gap-10">
        <MangaCover :src="manga.cover_url" :title="manga.title" class="w-44 shrink-0 self-start shadow-xl sm:w-60" />

        <div class="min-w-0 max-w-2xl space-y-6 sm:pt-2">
          <div class="space-y-1.5">
            <h1 class="text-3xl font-semibold leading-tight tracking-tight text-balance text-highlighted sm:text-4xl">
              {{ manga.title }}
            </h1>
            <p v-if="manga.alt_title" class="text-muted">{{ manga.alt_title }}</p>
            <p v-if="manga.author" class="text-toned">{{ manga.author }}</p>
          </div>

          <dl class="flex flex-wrap gap-x-10 gap-y-4">
            <div v-for="fact in facts" :key="fact.label">
              <dt class="text-sm text-muted">{{ fact.label }}</dt>
              <dd class="font-medium tabular-nums text-highlighted">{{ fact.value }}</dd>
            </div>
          </dl>

          <ul v-if="manga.tags.length > 0" class="flex flex-wrap gap-2" aria-label="Tags">
            <li
              v-for="tag in manga.tags"
              :key="tag.title"
              class="rounded-full bg-elevated px-3 py-1 text-sm text-toned"
            >
              {{ tag.title }}
            </li>
          </ul>

          <UButton
            v-if="originalUrl"
            :to="originalUrl"
            target="_blank"
            rel="noopener noreferrer"
            size="lg"
            trailing-icon="i-lucide-arrow-up-right"
            label="Open original"
          />
        </div>
      </div>
    </UContainer>
  </div>
</template>
