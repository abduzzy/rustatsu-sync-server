<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import AppNavBar from './components/AppNavBar.vue'

const route = useRoute()
const PAGES_WITHOUT_NAV = ['login', 'forgot-password', 'reset-password']
const showNavBar = computed(
  () => !PAGES_WITHOUT_NAV.includes(String(route.name)),
)
</script>

<template>
  <UApp>
    <div class="flex min-h-screen flex-col">
      <AppNavBar v-if="showNavBar" />
      <main class="flex-1" :class="showNavBar && 'pb-14 sm:pb-0'">
        <RouterView />
      </main>
    </div>
  </UApp>
</template>
