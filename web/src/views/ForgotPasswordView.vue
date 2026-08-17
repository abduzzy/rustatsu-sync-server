<script setup lang="ts">
import { ref } from 'vue'
import { requestPasswordReset } from '../api/auth'

const email = ref('')
const error = ref('')
const loading = ref(false)
const sent = ref(false)

async function onSubmit() {
  if (!email.value) {
    error.value = 'Please enter your email.'
    return
  }

  loading.value = true
  error.value = ''
  try {
    await requestPasswordReset(email.value)
    sent.value = true
  } catch (cause) {
    error.value =
      cause instanceof Error && cause.message
        ? cause.message
        : 'Could not send the link. Please try again.'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center px-4">
    <UCard class="w-full max-w-sm">
      <div class="space-y-4">
        <h1 class="text-xl font-bold">Forgot password</h1>

        <div v-if="sent" class="space-y-2 text-sm" role="status">
          <p>
            If there is an account for {{ email }}, a reset link is on its way.
            It works for 15 minutes.
          </p>
          <p class="text-muted">
            Nothing arrived? Check your spam folder. While a link is still valid,
            asking again doesn’t send another.
          </p>
        </div>

        <template v-else>
          <p class="text-sm text-muted">
            Enter your email and we’ll send you a link to choose a new password.
          </p>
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
            <UButton type="submit" block :loading="loading" label="Send link" />
          </form>
        </template>

        <p class="text-center text-sm">
          <ULink to="/login" class="text-primary">Back to sign in</ULink>
        </p>
      </div>
    </UCard>
  </div>
</template>
