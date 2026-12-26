<script setup lang="ts">
import { computed, ref } from 'vue'
import { useHistory } from '../stores/history'
import ConfirmRemove from '../components/ConfirmRemove.vue'
import EmptyState from '../components/EmptyState.vue'
import HistoryCard from '../components/HistoryCard.vue'
import PageHeader from '../components/PageHeader.vue'
import PageLinks from '../components/PageLinks.vue'
import type { HistoryEntry } from '../types'
import { formatPeriod } from '../utils/format'
import { usePage } from '../utils/usePage'
import { useSearchParam } from '../utils/useSearchParam'

const query = useSearchParam('q')
const tag = useSearchParam('tag')
const { page } = usePage()
const { data, error, isPending, isPlaceholderData, remove } = useHistory(() => ({
  page: page.value,
  search: query.value,
  tag: tag.value,
}))
const removing = ref<HistoryEntry | null>(null)

// The server sends the newest first, so equal periods are next to each other.
const periods = computed(() => {
  const now = new Date()
  const result: { name: string; entries: HistoryEntry[] }[] = []
  for (const entry of data.value?.history ?? []) {
    const name = formatPeriod(entry.updated_at, now)
    const last = result[result.length - 1]
    if (last?.name === name) last.entries.push(entry)
    else result.push({ name, entries: [entry] })
  }
  return result
})
</script>

<template>
  <UContainer class="py-6 sm:py-8">
    <PageHeader
      v-model="query"
      title="History"
      :count="data?.total"
      search-label="Search history"
    />

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      class="mb-4"
      :title="error.message || 'Failed to load history'"
    />

    <UButton
      v-if="tag"
      class="mb-2 rounded-full"
      color="neutral"
      variant="soft"
      trailing-icon="i-lucide-x"
      :label="`Tag: ${tag}`"
      :aria-label="`Stop filtering by the tag ${tag}`"
      @click="tag = ''"
    />

    <div v-if="isPending" class="grid gap-x-8 gap-y-5 pt-4 lg:grid-cols-2" aria-label="Loading">
      <div v-for="n in 12" :key="n" class="flex items-center gap-4 px-2">
        <USkeleton class="h-21 w-14 rounded-lg" />
        <div class="flex-1 space-y-2.5">
          <USkeleton class="h-4 w-3/5" />
          <USkeleton class="h-3 w-2/5" />
        </div>
      </div>
    </div>

    <template v-else-if="data">
      <div
        v-if="periods.length > 0"
        class="transition-opacity"
        :class="isPlaceholderData && 'opacity-50'"
        :aria-busy="isPlaceholderData"
      >
        <section v-for="period in periods" :key="period.name">
          <h2 class="px-2 pb-2 pt-5 text-sm font-medium text-muted">{{ period.name }}</h2>
          <div class="grid grid-cols-1 gap-x-8 gap-y-1 lg:grid-cols-2">
            <HistoryCard
              v-for="entry in period.entries"
              :key="entry.manga.id"
              :entry="entry"
              @remove="removing = entry"
            />
          </div>
        </section>
        <PageLinks :page="data.page" :page-size="data.page_size" :total="data.total" />
      </div>
      <EmptyState
        library
        v-else-if="query"
        icon="i-lucide-search-x"
        message="No history entries match your search."
        hint="Try part of the title, or the author or source."
      />
      <EmptyState
        library
        v-else-if="tag"
        icon="i-lucide-tag"
        message="Nothing in your history has this tag."
      />
      <EmptyState
        library
        v-else
        message="No history yet."
        hint="Read something in the Kotatsu app and sync it, or import a backup."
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
