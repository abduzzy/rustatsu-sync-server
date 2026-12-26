<script setup lang="ts">
import { REPOSITORY } from '../utils/links'
import AppLogo from './AppLogo.vue'

defineProps<{ title: string; description?: string }>()
</script>

<template>
  <div class="flex min-h-dvh flex-col items-center px-4 pt-10 pb-4">
    <div class="my-auto w-full max-w-sm space-y-6">
      <div class="space-y-2 text-center">
        <AppLogo class="mx-auto mb-5 size-12" />
        <h1 class="text-2xl font-semibold tracking-tight text-highlighted">{{ title }}</h1>
        <p v-if="description" class="text-sm text-muted">{{ description }}</p>
      </div>
      <slot />
    </div>
    <footer class="pt-10">
      <UButton
        :to="REPOSITORY"
        target="_blank"
        color="neutral"
        variant="ghost"
        size="sm"
        icon="i-lucide-github"
        label="GitHub"
        aria-label="Open the GitHub repository"
      />
    </footer>
  </div>
</template>
