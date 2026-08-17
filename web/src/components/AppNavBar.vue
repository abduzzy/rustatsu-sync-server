<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@pinia/colada'
import { useRouter } from 'vue-router'
import { fetchMe } from '../api/auth'
import { useAuthStore } from '../stores/auth'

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
  <header
    class="sticky top-0 z-20 border-b border-default bg-background/80 backdrop-blur"
  >
    <UContainer class="flex flex-wrap items-center gap-2 py-3">
      <div class="flex flex-wrap items-center gap-x-4 gap-y-1">
        <RouterLink to="/history" class="text-lg font-bold tracking-tight">
          Rustatsu
        </RouterLink>
        <nav v-if="isAuthenticated" class="flex items-center gap-1" aria-label="Main navigation">
          <UButton to="/history" variant="ghost" label="History" />
          <UButton to="/favourites" variant="ghost" label="Favourites" />
          <UButton to="/backup" variant="ghost" label="Backup" />
        </nav>
      </div>

      <div class="ml-auto flex items-center gap-1">
        <UColorModeSwitch />
        <template v-if="isAuthenticated">
          <UDropdownMenu
            :items="[
              [{ type: 'label', label: displayName }],
              [{ label: 'Sign out', icon: 'i-lucide-log-out', onSelect: onLogout }],
            ]"
          >
            <UButton
              variant="ghost"
              icon="i-lucide-user"
              aria-label="Account menu"
            />
          </UDropdownMenu>
        </template>
      </div>
    </UContainer>
  </header>
</template>
