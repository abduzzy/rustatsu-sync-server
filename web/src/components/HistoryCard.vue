<script setup lang="ts">
import type { HistoryEntry } from '../types'
import { formatProgress, formatRelativeTime } from '../utils/format'

defineProps<{ entry: HistoryEntry }>()
const emit = defineEmits<{ remove: [] }>()
</script>

<template>
  <UCard class="overflow-hidden">
    <div class="flex gap-3">
      <RouterLink
        :to="`/manga/${entry.manga.id}`"
        class="shrink-0"
        :aria-label="entry.manga.title"
      >
        <img
          :src="entry.manga.cover_url"
          :alt="entry.manga.title"
          loading="lazy"
          class="h-32 w-24 rounded-md bg-muted object-cover"
        />
      </RouterLink>

      <div class="flex min-w-0 flex-1 flex-col gap-1 py-1">
        <div class="flex items-start justify-between gap-2">
          <RouterLink
            :to="`/manga/${entry.manga.id}`"
            class="line-clamp-2 font-semibold leading-snug hover:underline"
          >
            {{ entry.manga.title }}
          </RouterLink>
          <UButton
            icon="i-lucide-trash-2"
            variant="ghost"
            size="sm"
            color="error"
            aria-label="Remove from history"
            @click="emit('remove')"
          />
        </div>
        <p class="text-xs text-muted-foreground">{{ entry.manga.source }}</p>
        <div class="mt-auto space-y-1">
          <div
            class="flex items-center justify-between text-xs text-muted-foreground"
          >
            <span>
              Last read {{ formatRelativeTime(entry.updated_at) }}
            </span>
            <span>{{ formatProgress(entry.progress) }}</span>
          </div>
          <UProgress
            v-if="entry.progress !== null"
            :model-value="entry.progress * 100"
            size="xs"
          />
        </div>
      </div>
    </div>
  </UCard>
</template>
