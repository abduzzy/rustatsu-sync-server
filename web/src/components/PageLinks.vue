<script setup lang="ts">
import { usePage } from '../utils/usePage'

defineProps<{ page: number; pageSize: number; total: number }>()

const { linkTo } = usePage()
</script>

<template>
  <nav v-if="total > pageSize" class="mt-8 flex flex-col items-center gap-3" aria-label="Pages">
    <UPagination
      :page="page"
      :items-per-page="pageSize"
      :total="total"
      :to="linkTo"
      :sibling-count="1"
      show-edges
      color="neutral"
      variant="ghost"
      active-color="primary"
      active-variant="solid"
      :ui="{ first: 'hidden', last: 'hidden' }"
    />
    <p class="text-sm tabular-nums text-muted">
      {{ ((page - 1) * pageSize + 1).toLocaleString() }}–{{ Math.min(page * pageSize, total).toLocaleString() }}
      of {{ total.toLocaleString() }}
    </p>
  </nav>
</template>
