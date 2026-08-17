<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const router = useRouter()
const route = useRoute()
const { login } = useAuthStore()

const email = ref('')
const password = ref('')
const error = ref('')
const loading = ref(false)

async function onSubmit() {
  if (!email.value || !password.value) {
    error.value = 'Please enter your email and password.'
    return
  }

  loading.value = true
  error.value = ''
  try {
    await login(email.value, password.value)
    const redirect =
      typeof route.query.redirect === 'string'
        ? route.query.redirect
        : '/history'
    await router.push(redirect)
  } catch (cause) {
    error.value =
      cause instanceof Error ? cause.message : 'Login failed. Please try again.'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center px-4">
    <UCard class="w-full max-w-sm">
      <div class="space-y-4">
        <div class="space-y-1">
          <h1 class="text-xl font-bold">Rustatsu Sync</h1>
          <p class="text-sm text-muted-foreground">
            Sign in to browse your history and favourites.
          </p>
        </div>

        <UAlert v-if="error" color="error" :title="error" />

        <form class="space-y-4" @submit.prevent="onSubmit">
          <UFormField label="Email" name="email" required>
            <UInput
              v-model="email"
              type="email"
              autocomplete="email"
              placeholder="you@example.com"
            />
          </UFormField>
          <UFormField label="Password" name="password" required>
            <UInput
              v-model="password"
              type="password"
              autocomplete="current-password"
            />
          </UFormField>
          <UButton
            type="submit"
            block
            :loading="loading"
            label="Sign in"
          />
        </form>
        <p class="text-center text-sm">
          <ULink to="/forgot-password" class="text-primary">Forgot password?</ULink>
        </p>
      </div>
    </UCard>
  </div>
</template>
