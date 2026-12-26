<script setup lang="ts">
import AppLogo from './AppLogo.vue'

defineProps<{ title: string; description?: string }>()
</script>

<template>
  <div class="flex min-h-dvh items-center justify-center px-4 py-10">
    <div class="w-full max-w-sm space-y-6">
      <div class="space-y-2 text-center">
        <AppLogo class="mx-auto mb-5 size-12" />
        <h1 class="text-2xl font-semibold tracking-tight text-highlighted">{{ title }}</h1>
        <p v-if="description" class="text-sm text-muted">{{ description }}</p>
      </div>
      <slot />
    </div>
  </div>
</template>
