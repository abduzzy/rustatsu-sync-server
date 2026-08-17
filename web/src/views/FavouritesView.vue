<script setup lang="ts">
import { ref } from 'vue'
import { useFavouritesStore } from '../stores/favourites'
import VirtualMangaGrid from '../components/VirtualMangaGrid.vue'
import ConfirmRemove from '../components/ConfirmRemove.vue'
import EmptyState from '../components/EmptyState.vue'
import type { Favourite } from '../types'

const { sections, error, isPending, remove, categoryTitle } = useFavouritesStore()
const removing = ref<Favourite | null>(null)
</script>

<template>
  <UContainer class="py-6">
    <div class="mb-4">
      <h1 class="text-2xl font-bold">Favourites</h1>
    </div>

    <UAlert v-if="error" color="error" :title="error.message || 'Failed to load favourites'" />

    <div
      v-if="isPending"
      class="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6"
    >
      <USkeleton v-for="n in 12" :key="n" class="aspect-[2/3] w-full" />
    </div>

    <template v-else-if="!error || sections.length > 0">
      <VirtualMangaGrid
        v-if="sections.length > 0"
        :sections="sections"
        @remove="removing = $event"
      />
      <EmptyState v-else message="No favourites yet." />
    </template>

    <ConfirmRemove
      v-model="removing"
      :title="removing?.manga.title ?? ''"
      :from="`the category “${removing ? categoryTitle(removing) : ''}”`"
      :action="remove"
    />
  </UContainer>
</template>
