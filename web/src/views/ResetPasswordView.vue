<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { resetPassword } from '../api/auth'
import AuthPage from '../components/AuthPage.vue'
import { newPasswordProblem } from '../utils/password'

// After the `#`, so that it isn't sent to the server or written to its logs.
const token = useRoute().hash.slice(1)

const password = ref('')
const repeated = ref('')
const error = ref('')
const loading = ref(false)
const done = ref(false)

async function onSubmit() {
  error.value = newPasswordProblem(password.value, repeated.value)
  if (error.value) return

  loading.value = true
  try {
    await resetPassword(token, password.value)
    done.value = true
  } catch (cause) {
    error.value =
      cause instanceof Error && cause.message
        ? cause.message
        : 'Could not change the password. Please try again.'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <AuthPage title="Choose a new password">
    <div v-if="done" class="space-y-6 text-center" role="status">
      <p class="text-sm">
        Your password was changed. Use it in the app too, the next time it asks
        you to sign in.
      </p>
      <UButton to="/login" block size="lg" label="Sign in" />
    </div>

    <p v-else-if="!token" class="text-center text-sm">
      This link is incomplete. Open it from the email again, or
      <ULink to="/forgot-password" class="underline">ask for a new one</ULink>.
    </p>

    <template v-else>
      <UAlert v-if="error" color="error" variant="soft" :title="error" />
      <form class="space-y-4" @submit.prevent="onSubmit">
        <UFormField label="New password" name="password" help="8 to 32 characters">
          <UInput v-model="password" type="password" size="lg" autocomplete="new-password" />
        </UFormField>
        <UFormField label="Repeat it" name="repeated">
          <UInput v-model="repeated" type="password" size="lg" autocomplete="new-password" />
        </UFormField>
        <UButton type="submit" block size="lg" :loading="loading" label="Change password" />
      </form>
      <p class="text-center text-sm">
        <ULink to="/forgot-password">Ask for a new link</ULink>
      </p>
    </template>
  </AuthPage>
</template>
