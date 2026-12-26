<script setup lang="ts">
import { ref } from 'vue'
import { requestPasswordReset } from '../api/auth'
import AuthPage from '../components/AuthPage.vue'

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
  <AuthPage
    :title="sent ? 'Check your email' : 'Forgot your password?'"
    :description="sent ? undefined : 'We’ll email you a link to choose a new one.'"
  >
    <div v-if="sent" class="space-y-3 text-center text-sm" role="status">
      <p>
        If there is an account for <strong>{{ email }}</strong>, a reset link is
        on its way. It works for 15 minutes.
      </p>
      <p class="text-muted">
        Nothing arrived? Check your spam folder. While a link is still valid,
        asking again doesn’t send another.
      </p>
    </div>

    <template v-else>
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
        <UButton type="submit" block size="lg" :loading="loading" label="Send link" />
      </form>
    </template>

    <p class="text-center text-sm">
      <ULink to="/login">Back to sign in</ULink>
    </p>
  </AuthPage>
</template>
