<script setup lang="ts">
import { computed } from 'vue'
import type { HistoryEntry } from '../types'
import { formatName, formatProgress, formatRelativeTime, formatState } from '../utils/format'
import MangaCover from './MangaCover.vue'

const props = defineProps<{ entry: HistoryEntry }>()
const emit = defineEmits<{ remove: [] }>()

const progress = computed(() => formatProgress(props.entry.progress, props.entry.chapters))
const percent = computed(() =>
  props.entry.progress === null ? null : Math.round(props.entry.progress * 100),
)
</script>

<template>
  <div class="group relative flex items-center gap-4 rounded-xl p-2 transition-colors hover:bg-elevated/60">
    <MangaCover :src="entry.manga.cover_url" :title="entry.manga.title" class="w-14 shrink-0" />

    <div class="min-w-0 flex-1 space-y-1">
      <!-- The link covers the whole row. -->
      <RouterLink
        :to="`/manga/${entry.manga.id}`"
        class="line-clamp-1 font-medium text-highlighted outline-none before:absolute before:inset-0 before:rounded-xl focus-visible:before:ring-2 focus-visible:before:ring-primary"
      >
        {{ entry.manga.title }}
      </RouterLink>
      <p class="truncate text-sm text-muted">
        {{ formatRelativeTime(entry.updated_at) }}
        <template v-if="entry.manga.state">· {{ formatState(entry.manga.state) }}</template>
        · {{ formatName(entry.manga.source) }}
      </p>
      <div class="flex h-5 items-center gap-3 text-xs tabular-nums text-muted">
        <span v-if="percent === null">{{ progress }}</span>
        <span v-else-if="percent >= 100" class="inline-flex items-center gap-1">
          <UIcon name="i-lucide-check" class="size-3.5" /> {{ progress }}
        </span>
        <template v-else>
          <div class="h-1 max-w-48 flex-1 overflow-hidden rounded-full bg-accented">
            <div class="h-full rounded-full bg-primary" :style="{ width: `${percent}%` }" />
          </div>
          <span class="whitespace-nowrap">{{ progress }}</span>
        </template>
      </div>
    </div>

    <UButton
      icon="i-lucide-trash-2"
      variant="ghost"
      color="neutral"
      class="reveal relative text-muted hover:text-error"
      :aria-label="`Remove ${entry.manga.title} from history`"
      @click="emit('remove')"
    />
  </div>
</template>
