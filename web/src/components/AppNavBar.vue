<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@pinia/colada'
import { useRouter } from 'vue-router'
import { fetchMe } from '../api/auth'
import { useAuthStore } from '../stores/auth'
import { REPOSITORY } from '../utils/links'
import AppLogo from './AppLogo.vue'

const PAGES = [
  { to: '/history', label: 'History', icon: 'i-lucide-history' },
  { to: '/favourites', label: 'Favourites', icon: 'i-lucide-heart' },
  { to: '/categories', label: 'Categories', icon: 'i-lucide-folder' },
  { to: '/stats', label: 'Stats', icon: 'i-lucide-chart-column' },
  { to: '/backup', label: 'Backup', icon: 'i-lucide-archive' },
]

const router = useRouter()
const { isAuthenticated, logout } = useAuthStore()

const { data: user } = useQuery({
  key: ['me'],
  query: ({ signal }) => fetchMe(signal),
  enabled: isAuthenticated,
  staleTime: Infinity,
})

const displayName = computed(
  () => user.value?.nickname ?? user.value?.email ?? 'Account',
)

function onLogout() {
  logout()
  router.push('/login')
}
</script>

<template>
  <header class="sticky top-0 z-20 border-b border-default bg-default/85 backdrop-blur">
    <UContainer class="flex h-14 items-center gap-6">
      <RouterLink to="/history" class="flex items-center gap-2.5 font-semibold tracking-tight text-highlighted">
        <AppLogo class="size-7" />
        Rustatsu
      </RouterLink>

      <nav v-if="isAuthenticated" class="hidden gap-1 sm:flex" aria-label="Main navigation">
        <RouterLink
          v-for="page in PAGES"
          :key="page.to"
          :to="page.to"
          class="rounded-md px-3 py-1.5 text-sm font-medium text-muted transition-colors hover:text-highlighted"
          active-class="bg-elevated text-highlighted!"
        >
          {{ page.label }}
        </RouterLink>
      </nav>

      <div class="ml-auto flex items-center gap-1">
        <UButton
          :to="REPOSITORY"
          target="_blank"
          color="neutral"
          variant="ghost"
          icon="i-lucide-github"
          aria-label="Open the GitHub repository"
        />
        <UColorModeButton color="neutral" variant="ghost" />
        <UDropdownMenu
          v-if="isAuthenticated"
          :content="{ align: 'end' }"
          :items="[
            [{ type: 'label', label: displayName }],
            [{ label: 'Settings', icon: 'i-lucide-settings', to: '/settings' }],
            [{ label: 'Sign out', icon: 'i-lucide-log-out', onSelect: onLogout }],
          ]"
        >
          <UButton
            color="neutral"
            variant="ghost"
            icon="i-lucide-circle-user-round"
            aria-label="Account menu"
          />
        </UDropdownMenu>
        <UButton v-else to="/login" size="sm" label="Sign in" />
      </div>
    </UContainer>
  </header>

  <!-- On phones the pages are at the bottom, within reach of a thumb. -->
  <nav
    v-if="isAuthenticated"
    class="fixed inset-x-0 bottom-0 z-20 grid grid-cols-5 border-t border-default bg-default/95 pb-[env(safe-area-inset-bottom)] backdrop-blur sm:hidden"
    aria-label="Main navigation"
  >
    <RouterLink
      v-for="page in PAGES"
      :key="page.to"
      :to="page.to"
      class="flex h-14 flex-col items-center justify-center gap-0.5 text-xs font-medium text-muted"
      active-class="text-highlighted!"
    >
      <UIcon :name="page.icon" class="size-5" />
      {{ page.label }}
    </RouterLink>
  </nav>
</template>
