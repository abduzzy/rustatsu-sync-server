<script setup lang="ts">
import { showNsfw } from '../stores/settings'

defineProps<{
  message: string
  hint?: string
  icon?: string
  /** Set where the 18+ setting may be why there is nothing to see. */
  library?: boolean
}>()
</script>

<template>
  <div class="flex flex-col items-center gap-1 px-4 py-24 text-center">
    <div class="mb-3 flex size-14 items-center justify-center rounded-full bg-elevated">
      <UIcon :name="icon ?? 'i-lucide-book-open'" class="size-6 text-muted" />
    </div>
    <template v-if="library && !showNsfw">
      <p class="font-medium text-highlighted">Nothing to show.</p>
      <p class="max-w-sm text-sm text-muted">
        18+ manga are hidden. You can show them in
        <RouterLink to="/settings" class="text-default underline">Settings</RouterLink>.
      </p>
    </template>
    <template v-else>
      <p class="font-medium text-highlighted">{{ message }}</p>
      <p v-if="hint" class="max-w-sm text-sm text-muted">{{ hint }}</p>
    </template>
  </div>
</template>
