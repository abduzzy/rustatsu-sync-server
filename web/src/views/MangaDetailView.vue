<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@pinia/colada'
import { useRoute } from 'vue-router'
import { ApiError } from '../api/client'
import { fetchManga } from '../api/manga'
import { formatRating } from '../utils/format'

const route = useRoute()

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
</script>

<template>
  <UContainer class="py-6">
    <div v-if="isPending" class="flex flex-col items-center justify-center gap-4 py-16">
      <UIcon name="i-lucide-loader-circle" class="size-8 animate-spin" aria-label="Loading" />
    </div>

    <UAlert v-else-if="!manga" color="error" :title="errorMessage" />

    <div v-else class="mx-auto max-w-4xl">
      <div class="flex flex-col gap-6 sm:flex-row">
        <img
          :src="manga.cover_url"
          :alt="manga.title"
          class="h-64 w-48 shrink-0 rounded-lg bg-muted object-cover shadow"
        />

        <div class="min-w-0 space-y-3">
          <div>
            <h1 class="text-2xl font-bold">{{ manga.title }}</h1>
            <p v-if="manga.alt_title" class="text-sm text-muted-foreground">
              {{ manga.alt_title }}
            </p>
          </div>

          <dl class="grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-3">
            <div>
              <dt class="text-muted-foreground">Author</dt>
              <dd>{{ manga.author ?? '—' }}</dd>
            </div>
            <div>
              <dt class="text-muted-foreground">Rating</dt>
              <dd>{{ formatRating(manga.rating) }}</dd>
            </div>
            <div>
              <dt class="text-muted-foreground">State</dt>
              <dd>{{ manga.state ?? '—' }}</dd>
            </div>
            <div>
              <dt class="text-muted-foreground">Source</dt>
              <dd>{{ manga.source }}</dd>
            </div>
          </dl>

          <div v-if="manga.tags.length > 0" class="flex flex-wrap gap-1">
            <UBadge
              v-for="tag in manga.tags"
              :key="tag.title"
              variant="subtle"
            >
              {{ tag.title }}
            </UBadge>
          </div>

          <UButton
            v-if="originalUrl"
            :to="originalUrl"
            target="_blank"
            rel="noopener noreferrer"
            icon="i-lucide-external-link"
            label="Open original"
          />
        </div>
      </div>
    </div>
  </UContainer>
</template>
