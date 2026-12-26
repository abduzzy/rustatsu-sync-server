<script setup lang="ts">
import EmptyState from '../components/EmptyState.vue'
import MangaCover from '../components/MangaCover.vue'
import { useCategories } from '../stores/favourites'

const { data: categories, error, isPending } = useCategories()
</script>

<template>
  <UContainer class="py-6 sm:py-8">
    <div class="mb-6 flex items-baseline gap-3">
      <h1 class="text-2xl font-semibold tracking-tight text-highlighted">Categories</h1>
      <span v-if="categories" class="text-sm tabular-nums text-muted">{{ categories.length }}</span>
    </div>

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      class="mb-4"
      :title="error.message || 'Failed to load categories'"
    />

    <div v-if="isPending" class="grid gap-x-6 gap-y-8 sm:grid-cols-2 lg:grid-cols-3" aria-label="Loading">
      <USkeleton v-for="n in 6" :key="n" class="h-44 rounded-lg" />
    </div>

    <ul v-else-if="categories?.length" class="grid grid-cols-2 gap-x-4 gap-y-7 sm:gap-x-6 md:grid-cols-3 lg:grid-cols-4">
      <li v-for="category in categories" :key="category.id" class="group relative">
        <div class="grid grid-cols-3 gap-1 transition-opacity group-hover:opacity-90">
          <template v-for="n in 3" :key="n">
            <MangaCover
              v-if="category.covers[n - 1]"
              :src="category.covers[n - 1].cover_url"
              :title="category.covers[n - 1].title"
            />
            <div v-else class="aspect-[2/3] rounded-lg bg-elevated/60" />
          </template>
        </div>
        <RouterLink
          :to="{ path: '/favourites', query: { category: category.id } }"
          class="mt-2.5 line-clamp-1 font-medium text-highlighted outline-none before:absolute before:-inset-1 before:rounded-xl focus-visible:before:ring-2 focus-visible:before:ring-primary"
        >
          {{ category.title }}
        </RouterLink>
        <p class="flex flex-wrap items-center gap-x-3 text-sm text-muted">
          <span class="tabular-nums">{{ category.count.toLocaleString() }} manga</span>
          <span v-if="category.track" class="inline-flex items-center gap-1">
            <UIcon name="i-lucide-bell" class="size-3.5" /> New chapters
          </span>
          <span v-if="!category.show_in_lib" class="inline-flex items-center gap-1">
            <UIcon name="i-lucide-eye-off" class="size-3.5" /> Hidden
          </span>
        </p>
      </li>
    </ul>

    <EmptyState
      library
      v-else-if="!error"
      icon="i-lucide-folder"
      message="No categories yet."
      hint="Create them in the Kotatsu app and sync, or import a backup."
    />
  </UContainer>
</template>
