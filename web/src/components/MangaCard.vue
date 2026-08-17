<script setup lang="ts">
import type { MangaSummary } from '../types'

defineProps<{ manga: MangaSummary }>()
</script>

<template>
  <UCard class="relative overflow-hidden">
    <div v-if="$slots.actions" class="absolute right-2 top-2 z-10">
      <slot name="actions" />
    </div>
    <RouterLink :to="`/manga/${manga.id}`" class="block">
      <img
        :src="manga.cover_url"
        :alt="manga.title"
        loading="lazy"
        class="aspect-[2/3] w-full bg-muted object-cover"
      />
      <div class="space-y-1 p-3">
        <p class="line-clamp-2 text-sm font-semibold leading-snug">
          {{ manga.title }}
        </p>
        <div class="flex items-center gap-1 text-xs text-muted-foreground">
          <span class="line-clamp-1">{{ manga.source }}</span>
          <UBadge v-if="manga.nsfw" size="xs" color="error" variant="solid">
            NSFW
          </UBadge>
        </div>
      </div>
    </RouterLink>
  </UCard>
</template>
