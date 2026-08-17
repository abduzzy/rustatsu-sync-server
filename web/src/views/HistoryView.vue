<script setup lang="ts">
import { computed, ref } from 'vue'
import { useWindowVirtualizer } from '@tanstack/vue-virtual'
import { useHistoryStore } from '../stores/history'
import HistoryCard from '../components/HistoryCard.vue'
import ConfirmRemove from '../components/ConfirmRemove.vue'
import EmptyState from '../components/EmptyState.vue'
import type { HistoryEntry } from '../types'

// Height of the sticky navbar; virtual rows are offset by it so the first
// row is never hidden underneath.
const NAVBAR_OFFSET = 64

const { entries, error, isPending, remove } = useHistoryStore()
const query = ref('')
const removing = ref<HistoryEntry | null>(null)

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return entries.value
  return entries.value.filter((entry) => {
    const haystack = [
      entry.manga.title,
      entry.manga.author ?? '',
      entry.manga.source,
    ]
      .join(' ')
      .toLowerCase()
    return haystack.includes(q)
  })
})

// HistoryCard is a uniform-height row (~160px) plus a pb-3 gap.
const virtualizer = useWindowVirtualizer(
  computed(() => ({
    count: filtered.value.length,
    estimateSize: () => 172,
    overscan: 6,
    scrollMargin: NAVBAR_OFFSET,
    getItemKey: (index) => filtered.value[index]?.manga.id ?? index,
  })),
)

function measureRow(el: unknown) {
  if (el instanceof Element) {
    virtualizer.value.measureElement(el)
  }
}
</script>

<template>
  <UContainer class="py-6">
    <div class="mb-4 flex flex-wrap items-center justify-between gap-4">
      <h1 class="text-2xl font-bold">History</h1>
      <UInput
        v-model="query"
        icon="i-lucide-search"
        placeholder="Search history..."
        class="w-full sm:w-64"
        aria-label="Search history"
      />
    </div>

    <UAlert v-if="error" color="error" :title="error.message || 'Failed to load history'" />

    <div v-if="isPending" class="space-y-3">
      <USkeleton v-for="n in 6" :key="n" class="h-40 w-full" />
    </div>

    <template v-else-if="!error || entries.length > 0">
      <div v-if="filtered.length > 0">
        <div
          :style="{
            height: `${virtualizer.getTotalSize()}px`,
            position: 'relative',
          }"
        >
          <div
            v-for="vitem in virtualizer.getVirtualItems()"
            :key="String(vitem.key)"
            :data-index="vitem.index"
            :ref="measureRow"
            :style="{
              position: 'absolute',
              top: 0,
              left: 0,
              width: '100%',
              transform: `translateY(${vitem.start - virtualizer.options.scrollMargin}px)`,
            }"
          >
            <div class="pb-3">
              <HistoryCard
                :entry="filtered[vitem.index]"
                @remove="removing = filtered[vitem.index]"
              />
            </div>
          </div>
        </div>
      </div>
      <EmptyState
        v-else
        :message="
          query ? 'No history entries match your search.' : 'No history yet.'
        "
      />
    </template>

    <ConfirmRemove
      v-model="removing"
      :title="removing?.manga.title ?? ''"
      from="your history"
      :action="remove"
    />
  </UContainer>
</template>
