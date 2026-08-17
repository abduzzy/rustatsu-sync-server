<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { resetPassword } from '../api/auth'

// After the `#`, so that it isn't sent to the server or written to its logs.
const token = useRoute().hash.slice(1)

const password = ref('')
const repeated = ref('')
const error = ref('')
const loading = ref(false)
const done = ref(false)

async function onSubmit() {
  if (password.value.length < 8 || password.value.length > 32) {
    error.value = 'The password must have 8 to 32 characters.'
    return
  }
  if (password.value !== repeated.value) {
    error.value = 'The two passwords are different.'
    return
  }

  loading.value = true
  error.value = ''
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
  <div class="flex min-h-screen items-center justify-center px-4">
    <UCard class="w-full max-w-sm">
      <div class="space-y-4">
        <h1 class="text-xl font-bold">Choose a new password</h1>

        <div v-if="done" class="space-y-4" role="status">
          <p class="text-sm">
            Your password was changed. Use it in the app too, the next time it
            asks you to sign in.
          </p>
          <UButton to="/login" block label="Sign in" />
        </div>

        <p v-else-if="!token" class="text-sm">
          This link is incomplete. Open it from the email again, or
          <ULink to="/forgot-password" class="text-primary">ask for a new one</ULink>.
        </p>

        <template v-else>
          <UAlert v-if="error" color="error" :title="error" />
          <form class="space-y-4" @submit.prevent="onSubmit">
            <UFormField
              label="New password"
              name="password"
              help="8 to 32 characters"
              required
            >
              <UInput v-model="password" type="password" autocomplete="new-password" />
            </UFormField>
            <UFormField label="Repeat it" name="repeated" required>
              <UInput v-model="repeated" type="password" autocomplete="new-password" />
            </UFormField>
            <UButton type="submit" block :loading="loading" label="Change password" />
          </form>
          <p class="text-center text-sm">
            <ULink to="/forgot-password" class="text-primary">Ask for a new link</ULink>
          </p>
        </template>
      </div>
    </UCard>
  </div>
</template>
