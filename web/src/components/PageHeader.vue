<script setup lang="ts">
import { ref, watch } from 'vue'
import { watchDebounced } from '@vueuse/core'

defineProps<{ title: string; count?: number; searchLabel: string }>()
const query = defineModel<string>({ required: true })

// The server does the searching, so wait until the typing pauses.
const text = ref(query.value)
watch(query, (value) => {
  text.value = value
})
watchDebounced(
  text,
  (value) => {
    if (value !== query.value) query.value = value
  },
  { debounce: 300 },
)
</script>

<template>
  <div class="mb-6 flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
    <div class="flex items-baseline gap-3">
      <h1 class="text-2xl font-semibold tracking-tight text-highlighted">{{ title }}</h1>
      <span v-if="count !== undefined" class="text-sm tabular-nums text-muted">
        {{ count.toLocaleString() }} manga
      </span>
    </div>
    <UInput
      v-model="text"
      icon="i-lucide-search"
      type="search"
      variant="soft"
      size="lg"
      placeholder="Title, author or source"
      class="w-full sm:w-72"
      :aria-label="searchLabel"
    />
  </div>
</template>
