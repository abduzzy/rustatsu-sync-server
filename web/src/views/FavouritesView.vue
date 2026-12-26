<script setup lang="ts">
import { computed, ref } from 'vue'
import { useCategories, useFavourites } from '../stores/favourites'
import ConfirmRemove from '../components/ConfirmRemove.vue'
import EmptyState from '../components/EmptyState.vue'
import MangaCard from '../components/MangaCard.vue'
import PageHeader from '../components/PageHeader.vue'
import PageLinks from '../components/PageLinks.vue'
import type { Favourite } from '../types'
import { usePage } from '../utils/usePage'
import { useSearchParam } from '../utils/useSearchParam'

const query = useSearchParam('q')
const selected = useSearchParam('category')
const unreadParam = useSearchParam('unread')
const unread = computed(() => unreadParam.value === '1')
const { page } = usePage()

const { data: categories, error: categoriesError } = useCategories()

// The category in the address may have been deleted since.
const current = computed(() =>
  !categories.value || categories.value.some((category) => category.id === selected.value)
    ? selected.value
    : '',
)

const {
  data,
  error: favouritesError,
  isPending,
  isPlaceholderData,
  remove,
} = useFavourites(() => ({
  page: page.value,
  search: query.value,
  category: current.value,
  unread: unread.value,
}))
const error = computed(() => favouritesError.value ?? categoriesError.value)
const removing = ref<Favourite | null>(null)

const categoryOf = (favourite: Favourite) =>
  categories.value?.find((category) => category.id === favourite.category_id)

// The server sends one category after another.
const sections = computed(() => {
  const result: { id: string; favourites: Favourite[] }[] = []
  for (const favourite of data.value?.favourites ?? []) {
    const last = result[result.length - 1]
    if (last?.id === favourite.category_id) last.favourites.push(favourite)
    else result.push({ id: favourite.category_id, favourites: [favourite] })
  }
  return result
})

const chips = computed(() => [
  { id: '', title: 'All', hidden: false },
  ...(categories.value ?? []).map((category) => ({
    id: category.id,
    title: category.title,
    hidden: !category.show_in_lib,
  })),
])
</script>

<template>
  <UContainer class="py-6 sm:py-8">
    <PageHeader
      v-model="query"
      title="Favourites"
      :count="data?.manga_count"
      search-label="Search favourites"
    />

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      class="mb-4"
      :title="error.message || 'Failed to load favourites'"
    />

    <div
      v-if="chips.length > 1"
      class="no-scrollbar -mx-4 mb-4 flex gap-2 overflow-x-auto px-4 py-1 sm:mx-0 sm:flex-wrap sm:px-0"
      role="group"
      aria-label="Show"
    >
      <button
        v-for="chip in chips.length > 2 ? chips : []"
        :key="chip.id"
        type="button"
        class="flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-full px-4 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-(--ui-bg)"
        :class="
          chip.id === current
            ? 'bg-inverted text-inverted'
            : 'bg-elevated text-default hover:bg-accented'
        "
        :aria-pressed="chip.id === current"
        @click="selected = chip.id"
      >
        {{ chip.title }}
        <UIcon
          v-if="chip.hidden"
          name="i-lucide-eye-off"
          class="size-3.5 opacity-60"
          aria-label="Hidden in the app's library"
        />
      </button>
      <button
        type="button"
        class="flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-full border px-4 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-(--ui-bg)"
        :class="unread ? 'border-inverted bg-inverted text-inverted' : 'border-accented text-default hover:bg-elevated'"
        :aria-pressed="unread"
        title="Favourites that aren't in your history"
        @click="unreadParam = unread ? '' : '1'"
      >
        <UIcon :name="unread ? 'i-lucide-check' : 'i-lucide-book-dashed'" class="size-4" />
        Not started
      </button>
    </div>

    <div
      v-if="isPending"
      class="grid grid-cols-3 gap-3 sm:grid-cols-4 sm:gap-5 md:grid-cols-5 lg:grid-cols-6"
      aria-label="Loading"
    >
      <USkeleton v-for="n in 12" :key="n" class="aspect-[2/3] rounded-lg" />
    </div>

    <template v-else-if="data">
      <div
        v-if="sections.length > 0"
        class="transition-opacity"
        :class="isPlaceholderData && 'opacity-50'"
        :aria-busy="isPlaceholderData"
      >
        <section v-for="section in sections" :key="section.id" class="pb-4">
          <!-- With one category, its name is already selected above. -->
          <h2 v-if="!current" class="flex items-baseline gap-2 pb-3 pt-4 text-lg font-semibold text-highlighted">
            {{ categoryOf(section.favourites[0])?.title }}
            <span v-if="!query && !unread" class="text-sm font-normal tabular-nums text-muted">
              {{ categoryOf(section.favourites[0])?.count.toLocaleString() }}
            </span>
          </h2>
          <div class="grid grid-cols-3 gap-x-3 gap-y-5 sm:grid-cols-4 sm:gap-x-5 md:grid-cols-5 lg:grid-cols-6">
            <MangaCard
              v-for="favourite in section.favourites"
              :key="favourite.manga.id"
              :manga="favourite.manga"
              :pinned="favourite.pinned"
              @remove="removing = favourite"
            />
          </div>
        </section>
        <PageLinks :page="data.page" :page-size="data.page_size" :total="data.total" />
      </div>
      <EmptyState
        library
        v-else-if="query"
        icon="i-lucide-search-x"
        message="No favourites match your search."
        hint="Try part of the title, or the author or source."
      />
      <EmptyState
        library
        v-else-if="unread"
        icon="i-lucide-book-check"
        message="No unstarted favourites here."
        hint="All of them are in your history."
      />
      <EmptyState
        library
        v-else-if="current"
        icon="i-lucide-heart"
        message="This category is empty."
      />
      <EmptyState
        library
        v-else
        icon="i-lucide-heart"
        message="No favourites yet."
        hint="Add some in the Kotatsu app and sync, or import a backup."
      />
    </template>

    <ConfirmRemove
      v-model="removing"
      :title="removing?.manga.title ?? ''"
      :from="`the category “${removing ? (categoryOf(removing)?.title ?? '') : ''}”`"
      :action="remove"
    />
  </UContainer>
</template>
