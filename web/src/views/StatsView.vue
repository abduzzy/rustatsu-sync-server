<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@pinia/colada'
import { fetchStats } from '../api/library'
import BarList from '../components/BarList.vue'
import EmptyState from '../components/EmptyState.vue'
import MonthChart from '../components/MonthChart.vue'
import { LIBRARY_FRESH_MS, LIBRARY_KEY } from '../stores/cache'
import { useCategories } from '../stores/favourites'
import { showNsfw } from '../stores/settings'
import type { NamedCount } from '../types'
import { formatName, formatRelativeTime } from '../utils/format'
import { lastMonths } from '../utils/stats'

const MONTHS = 24
const starts = lastMonths(MONTHS)

const { data: stats, error: statsError, isPending: statsPending } = useQuery({
  key: () => [...LIBRARY_KEY, 'stats', { showNsfw: showNsfw.value, until: starts[MONTHS - 1].getTime() }],
  query: ({ signal }) => fetchStats(starts, showNsfw.value, signal),
  staleTime: LIBRARY_FRESH_MS,
})
const { data: categoryList, error: categoriesError, isPending: categoriesPending } = useCategories()

const isPending = computed(() => statsPending.value || categoriesPending.value)
const error = computed(() => statsError.value ?? categoriesError.value)

const status = computed(
  () => stats.value?.status ?? { finished: 0, reading: 0, opened: 0, unknown: 0 },
)
const total = computed(() => Object.values(status.value).reduce((sum, count) => sum + count, 0))
const favouriteCount = computed(() => stats.value?.favourite_manga ?? 0)

const totals = computed(() => [
  { label: 'manga in history', count: total.value, sync: syncOf(stats.value?.history_synced_at) },
  { label: 'favourite manga', count: favouriteCount.value, sync: syncOf(stats.value?.favourites_synced_at) },
])
function syncOf(time?: number | null) {
  if (!time) return { text: 'never synced' }
  return {
    // The phone's clock may be ahead of this one.
    text: `synced ${formatRelativeTime(Math.min(time, Date.now()))}`,
    exact: new Date(time).toLocaleString(),
  }
}

const percent = (count: number) => {
  const share = (count / total.value) * 100
  return share > 0 && share < 1 ? '<1%' : `${Math.round(share)}%`
}
// From dark to light: the further read, the darker.
const parts = computed(() =>
  [
    { label: 'Finished', count: status.value.finished, color: 'bg-(--ui-color-neutral-900) dark:bg-(--ui-color-neutral-100)' },
    { label: 'In progress', count: status.value.reading, color: 'bg-(--ui-color-neutral-500) dark:bg-(--ui-color-neutral-400)' },
    { label: 'Just opened', count: status.value.opened, color: 'bg-(--ui-color-neutral-300) dark:bg-(--ui-color-neutral-600)' },
    { label: 'Unknown', count: status.value.unknown, color: 'bg-(--ui-color-neutral-200) dark:bg-(--ui-color-neutral-700)' },
  ].filter((part) => part.count > 0),
)

const months = computed(() =>
  starts.map((month, index) => ({ month, count: stats.value?.months[index] ?? 0 })),
)
const hasMonths = computed(() => months.value.some((item) => item.count > 0))

const categories = computed(() =>
  (categoryList.value ?? [])
    .map(({ id, title, count }) => ({
      id,
      label: title,
      count,
      to: { path: '/favourites', query: { category: id } },
    }))
    .sort((a, b) => b.count - a.count),
)
const linked = (counts: NamedCount[] = [], format = (name: string) => name) =>
  counts.map(({ name, count }) => ({
    id: name,
    label: format(name),
    count,
    to: { path: '/history', query: { q: format(name) } },
  }))
const sources = computed(() => linked(stats.value?.sources, formatName))
const authors = computed(() => linked(stats.value?.authors))
const tags = computed(() =>
  (stats.value?.tags ?? []).map(({ name, count }) => ({
    id: name,
    label: name,
    count,
    to: { path: '/history', query: { tag: name } },
  })),
)
</script>

<template>
  <UContainer class="space-y-10 py-6 sm:py-8">
    <h1 class="text-2xl font-semibold tracking-tight text-highlighted">Stats</h1>

    <UAlert v-if="error" color="error" variant="soft" :title="error.message || 'Failed to load your library'" />

    <div v-if="isPending" class="space-y-8" aria-label="Loading">
      <USkeleton class="h-20 w-full max-w-xl" />
      <USkeleton class="h-52 w-full" />
    </div>

    <EmptyState
      library
      v-else-if="total === 0 && favouriteCount === 0 && !error"
      icon="i-lucide-chart-column"
      message="No stats yet."
      hint="They appear once your library is synced or imported."
    />

    <template v-else>
      <dl class="flex flex-wrap gap-x-14 gap-y-5">
        <div v-for="item in totals" :key="item.label" class="flex flex-col">
          <dt class="order-2 text-sm text-muted">{{ item.label }}</dt>
          <dd class="order-1 text-4xl font-semibold tracking-tight text-highlighted">{{ item.count.toLocaleString() }}</dd>
          <dd v-if="stats" class="order-3 mt-1 text-sm text-muted" :title="item.sync.exact">{{ item.sync.text }}</dd>
        </div>
        <div v-if="stats && favouriteCount > 0" class="flex flex-col">
          <dt class="order-2 text-sm text-muted">favourites not started</dt>
          <dd class="order-1 text-4xl font-semibold tracking-tight text-highlighted">{{ stats.unread_favourites.toLocaleString() }}</dd>
          <dd v-if="stats.unread_favourites > 0" class="order-3 mt-1 text-sm">
            <RouterLink :to="{ path: '/favourites', query: { unread: '1' } }" class="text-default underline">Show them</RouterLink>
          </dd>
        </div>
      </dl>

      <section v-if="total > 0">
        <h2 class="mb-3 font-semibold text-highlighted">How far you read</h2>
        <div class="flex h-4 gap-0.5 overflow-hidden rounded-md" aria-hidden="true">
          <div
            v-for="part in parts"
            :key="part.label"
            :class="part.color"
            :style="{ flex: `${part.count} 0 3px` }"
            :title="`${part.label}: ${part.count.toLocaleString()}`"
          />
        </div>
        <ul class="mt-3 flex flex-wrap gap-x-8 gap-y-2 text-sm">
          <li v-for="part in parts" :key="part.label" class="flex items-center gap-2">
            <span class="size-2.5 rounded-sm" :class="part.color" aria-hidden="true" />
            {{ part.label }}
            <span class="tabular-nums text-muted">{{ part.count.toLocaleString() }} · {{ percent(part.count) }}</span>
          </li>
        </ul>
      </section>

      <section v-if="hasMonths">
        <h2 class="font-semibold text-highlighted">When you last read each manga</h2>
        <p class="mb-4 mt-1 text-sm text-muted">
          The last {{ MONTHS }} months. Each manga counts once, in the month you last opened it.
        </p>
        <MonthChart :months="months" />
      </section>

      <div class="grid gap-x-12 gap-y-10 md:grid-cols-2">
        <BarList v-if="categories.length > 0" title="Favourites by category" :items="categories" />
        <BarList v-if="tags.length > 0" title="Most read tags" :items="tags" />
        <BarList v-if="sources.length > 0" title="Most read sources" :items="sources" />
        <BarList v-if="authors.length > 0" title="Most read authors" :items="authors" />
      </div>
    </template>
  </UContainer>
</template>
