<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AuthPage from '../components/AuthPage.vue'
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
  <AuthPage
    title="Sign in to Rustatsu"
    description="Use the same email and password as in the Kotatsu app."
  >
    <UAlert v-if="error" color="error" variant="soft" :title="error" />

    <form class="space-y-4" @submit.prevent="onSubmit">
      <UFormField label="Email" name="email">
        <UInput
          v-model="email"
          type="email"
          size="lg"
          autocomplete="email"
          placeholder="you@example.com"
        />
      </UFormField>
      <UFormField label="Password" name="password">
        <template #hint>
          <ULink to="/forgot-password" class="text-sm">Forgot password?</ULink>
        </template>
        <UInput
          v-model="password"
          type="password"
          size="lg"
          autocomplete="current-password"
        />
      </UFormField>
      <UButton type="submit" block size="lg" :loading="loading" label="Sign in" />
    </form>
  </AuthPage>
</template>
