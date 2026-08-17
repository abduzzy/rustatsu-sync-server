<script setup lang="ts">
defineProps<{ message: string }>()
</script>

<template>
  <div
    class="flex flex-col items-center justify-center gap-2 py-16 text-center text-muted-foreground"
  >
    <UIcon name="i-lucide-book-open" class="h-10 w-10 opacity-40" />
    <p class="text-sm">{{ message }}</p>
  </div>
</template>
