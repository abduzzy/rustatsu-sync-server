<script setup lang="ts">
import { computed, ref } from 'vue'
import type { MonthCount } from '../utils/stats'

const props = defineProps<{ months: MonthCount[] }>()

const largest = computed(() => Math.max(1, ...props.months.map((item) => item.count)))
const name = (date: Date) =>
  date.toLocaleDateString(undefined, { month: 'long', year: 'numeric' })

const pointed = ref<number | null>(null)
// Without a pointer, the line above the chart describes the busiest month.
const described = computed(() => {
  const busiest = props.months.findIndex((item) => item.count === largest.value)
  return props.months[pointed.value ?? Math.max(0, busiest)]
})
</script>

<template>
  <figure>
    <p class="mb-3 text-sm text-muted" aria-hidden="true">
      <span class="font-medium tabular-nums text-highlighted">{{ described.count.toLocaleString() }}</span>
      in {{ name(described.month) }}<template v-if="pointed === null">, the most in this period</template>
    </p>

    <div class="flex h-44 border-b border-accented" aria-hidden="true" @pointerleave="pointed = null">
      <div
        v-for="(item, index) in months"
        :key="item.month.getTime()"
        class="flex h-full flex-1 items-end justify-center px-px"
        @pointerenter="pointed = index"
        @pointerdown="pointed = index"
      >
        <div
          class="w-full max-w-6 rounded-t-sm bg-primary transition-opacity"
          :class="pointed !== null && pointed !== index && 'opacity-35'"
          :style="{ height: `${(item.count / largest) * 100}%`, minHeight: item.count ? '2px' : 0 }"
        />
      </div>
    </div>
    <div class="mt-1.5 flex text-xs text-muted" aria-hidden="true">
      <!-- Every January and the first month, unless they are too close. -->
      <span v-for="(item, index) in months" :key="item.month.getTime()" class="relative h-4 flex-1">
        <span
          v-if="item.month.getMonth() === 0 || (index === 0 && item.month.getMonth() < 9)"
          class="absolute left-0 whitespace-nowrap"
        >
          {{ item.month.getFullYear() }}
        </span>
      </span>
    </div>

    <details class="mt-3 text-sm">
      <summary class="w-fit cursor-pointer text-muted hover:text-highlighted">Show as a table</summary>
      <table class="mt-2 w-full max-w-xs">
        <thead class="sr-only">
          <tr><th>Month</th><th>Manga</th></tr>
        </thead>
        <tbody>
          <tr v-for="item in [...months].reverse()" :key="item.month.getTime()" class="border-b border-default">
            <td class="py-1.5">{{ name(item.month) }}</td>
            <td class="py-1.5 text-right tabular-nums">{{ item.count.toLocaleString() }}</td>
          </tr>
        </tbody>
      </table>
    </details>
  </figure>
</template>
