<script setup lang="ts">
import type { MangaSummary } from '../types'
import { formatName, formatState } from '../utils/format'
import MangaCover from './MangaCover.vue'

defineProps<{ manga: MangaSummary; pinned: boolean }>()
const emit = defineEmits<{ remove: [] }>()
</script>

<template>
  <div class="group relative">
    <div class="relative">
      <MangaCover
        :src="manga.cover_url"
        :title="manga.title"
        class="transition-opacity group-hover:opacity-90"
      />
      <div class="absolute left-1.5 top-1.5 flex gap-1 text-xs font-medium text-white">
        <span v-if="pinned" class="rounded-md bg-black/65 p-1" title="Pinned">
          <UIcon name="i-lucide-pin" class="block size-3.5" aria-label="Pinned" />
        </span>
        <span v-if="manga.nsfw" class="rounded-md bg-black/65 px-1.5 py-0.5">18+</span>
      </div>
    </div>
    <RouterLink
      :to="`/manga/${manga.id}`"
      class="mt-2 line-clamp-2 text-sm font-medium leading-snug text-highlighted outline-none before:absolute before:inset-0 before:rounded-lg focus-visible:before:ring-2 focus-visible:before:ring-primary"
    >
      {{ manga.title }}
    </RouterLink>
    <p class="mt-0.5 truncate text-xs text-muted">
      <template v-if="manga.state">{{ formatState(manga.state) }} · </template>{{ formatName(manga.source) }}
    </p>

    <button
      type="button"
      class="reveal absolute right-1.5 top-1.5 flex size-8 cursor-pointer items-center justify-center rounded-md bg-black/65 text-white hover:bg-error"
      :aria-label="`Remove ${manga.title} from this category`"
      @click="emit('remove')"
    >
      <UIcon name="i-lucide-trash-2" class="size-4" />
    </button>
  </div>
</template>
