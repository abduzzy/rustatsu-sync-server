<script setup lang="ts">
import { computed, onMounted, onScopeDispose, ref } from 'vue'
import { useWindowVirtualizer } from '@tanstack/vue-virtual'
import type { Favourite } from '../types'
import type { FavouriteSection } from '../stores/favourites'
import MangaCard from './MangaCard.vue'

const props = defineProps<{
  sections: FavouriteSection[]
}>()

const emit = defineEmits<{ remove: [favourite: Favourite] }>()

// Height of the sticky navbar; virtual rows are offset by it so the first
// row is never hidden underneath.
const NAVBAR_OFFSET = 64
const GAP = 12
const MIN_CARD_WIDTH = 140
// Estimated height of the card caption (padding + title + source) below the
// cover; rows are measured for exact heights once rendered.
const CAPTION_HEIGHT = 88

const widthRef = ref<HTMLElement | null>(null)
const width = ref(0)

let observer: ResizeObserver | null = null

function measureWidth() {
  if (widthRef.value) {
    width.value = widthRef.value.clientWidth
  }
}

onMounted(() => {
  observer = new ResizeObserver(measureWidth)
  if (widthRef.value) {
    observer.observe(widthRef.value)
  }
  measureWidth()
})

onScopeDispose(() => observer?.disconnect())

const columnCount = computed(() =>
  Math.max(1, Math.floor((width.value + GAP) / (MIN_CARD_WIDTH + GAP))),
)

const cardWidth = computed(() =>
  Math.max(0, (width.value - (columnCount.value - 1) * GAP) / columnCount.value),
)

const rowHeight = computed(() => cardWidth.value * 1.5 + CAPTION_HEIGHT)

interface GridItem {
  id: string
  kind: 'header' | 'row'
  header?: {
    title: string
    track: boolean
    showInLib: boolean
  }
  row?: Favourite[]
}

// Flatten sections into a single virtual list of header + card-row items so
// both many categories and a single huge category scroll efficiently.
const items = computed<GridItem[]>(() => {
  const columns = columnCount.value
  const result: GridItem[] = []
  for (const section of props.sections) {
    const categoryId = section.category.id
    result.push({
      id: `header-${categoryId}`,
      kind: 'header',
      header: {
        title: section.category.title,
        track: section.category.track,
        showInLib: section.category.show_in_lib,
      },
    })
    for (let i = 0; i < section.favourites.length; i += columns) {
      result.push({
        id: `row-${categoryId}-${Math.floor(i / columns)}`,
        kind: 'row',
        row: section.favourites.slice(i, i + columns),
      })
    }
  }
  return result
})

const virtualizer = useWindowVirtualizer(
  computed(() => ({
    count: items.value.length,
    estimateSize: (index) =>
      items.value[index]?.kind === 'header' ? 64 : rowHeight.value,
    overscan: 6,
    scrollMargin: NAVBAR_OFFSET,
    getItemKey: (index) => items.value[index]?.id ?? index,
  })),
)

function measureRow(el: unknown) {
  if (el instanceof Element) {
    virtualizer.value.measureElement(el)
  }
}
</script>

<template>
  <div ref="widthRef">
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
        <template v-if="items[vitem.index]?.kind === 'header'">
          <div class="flex items-center gap-2 pb-3 pt-6">
            <h2 class="text-lg font-semibold">
              {{ items[vitem.index].header?.title }}
            </h2>
            <UBadge
              v-if="items[vitem.index].header?.track"
              size="sm"
              color="success"
              variant="subtle"
            >
              tracked
            </UBadge>
            <UBadge
              v-if="!items[vitem.index].header?.showInLib"
              size="sm"
              color="warning"
              variant="subtle"
            >
              hidden
            </UBadge>
          </div>
        </template>
        <template v-else>
          <div
            class="pb-3"
            :style="{
              display: 'grid',
              gridTemplateColumns: `repeat(${columnCount}, minmax(0, 1fr))`,
              gap: `${GAP}px`,
            }"
          >
            <MangaCard
              v-for="favourite in items[vitem.index]?.row ?? []"
              :key="favourite.manga.id"
              :manga="favourite.manga"
            >
              <template #actions>
                <div class="flex flex-col items-end gap-1">
                  <UIcon
                    v-if="favourite.pinned"
                    name="i-lucide-pin"
                    class="h-4 w-4 text-primary drop-shadow"
                    aria-label="Pinned"
                  />
                  <UButton
                    icon="i-lucide-x"
                    variant="solid"
                    size="xs"
                    color="error"
                    aria-label="Remove from this category"
                    @click="emit('remove', favourite)"
                  />
                </div>
              </template>
            </MangaCard>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
