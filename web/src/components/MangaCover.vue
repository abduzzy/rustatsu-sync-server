<script setup lang="ts">
import { ref, watch } from 'vue'

const props = defineProps<{ src: string; title: string }>()

// Sources often take covers down or refuse to show them elsewhere.
const failed = ref(!props.src)
watch(
  () => props.src,
  (src) => {
    failed.value = !src
  },
)
</script>

<template>
  <div class="relative aspect-[2/3] overflow-hidden rounded-lg bg-elevated">
    <!-- The title is next to every cover, so the image itself has no text. -->
    <img
      v-if="!failed"
      :src="src"
      alt=""
      loading="lazy"
      decoding="async"
      referrerpolicy="no-referrer"
      class="size-full object-cover"
      @error="failed = true"
    />
    <div
      v-else
      class="flex size-full items-center justify-center text-2xl font-semibold text-dimmed"
      aria-hidden="true"
    >
      {{ [...title.trim()][0]?.toUpperCase() }}
    </div>
    <div class="pointer-events-none absolute inset-0 rounded-lg ring ring-inset ring-black/10 dark:ring-white/10" />
  </div>
</template>
