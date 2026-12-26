<script setup lang="ts">
import { computed, ref } from 'vue'
import type { RouteLocationRaw } from 'vue-router'

const props = defineProps<{
  title: string
  items: { id: string; label: string; count: number; to: RouteLocationRaw }[]
}>()

const SHOWN = 8
const all = ref(false)
const visible = computed(() => (all.value ? props.items : props.items.slice(0, SHOWN)))
const largest = computed(() => Math.max(1, ...props.items.map((item) => item.count)))
</script>

<template>
  <section>
    <h2 class="mb-3 font-semibold text-highlighted">{{ title }}</h2>
    <ul class="-mx-2">
      <li v-for="item in visible" :key="item.id">
        <RouterLink
          :to="item.to"
          class="block rounded-lg px-2 py-2 outline-none transition-colors hover:bg-elevated/60 focus-visible:ring-2 focus-visible:ring-primary"
        >
          <span class="flex justify-between gap-4 text-sm">
            <span class="truncate text-default">{{ item.label }}</span>
            <span class="tabular-nums text-muted">{{ item.count.toLocaleString() }}</span>
          </span>
          <span class="mt-1.5 block h-1.5">
            <span
              class="block h-full rounded-r-full bg-primary"
              :style="{ width: `${(item.count / largest) * 100}%`, minWidth: item.count ? '2px' : 0 }"
            />
          </span>
        </RouterLink>
      </li>
    </ul>
    <UButton
      v-if="items.length > SHOWN"
      color="neutral"
      variant="ghost"
      size="sm"
      class="mt-1"
      :label="all ? 'Show fewer' : `Show all ${items.length}`"
      @click="all = !all"
    />
  </section>
</template>
