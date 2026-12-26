<script setup lang="ts">
import { ref } from 'vue'
import { changePassword } from '../api/auth'
import { showNsfw } from '../stores/settings'
import { newPasswordProblem } from '../utils/password'

const current = ref('')
const password = ref('')
const repeated = ref('')
const error = ref('')
const loading = ref(false)
const done = ref(false)

async function onSubmit() {
  done.value = false
  error.value = current.value
    ? newPasswordProblem(password.value, repeated.value)
    : 'Enter your current password.'
  if (error.value) return

  loading.value = true
  try {
    await changePassword(current.value, password.value)
    current.value = password.value = repeated.value = ''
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
  <UContainer class="py-6 sm:py-8">
    <div class="max-w-xl space-y-10">
      <h1 class="text-2xl font-semibold tracking-tight text-highlighted">Settings</h1>

      <section>
        <h2 class="mb-4 font-semibold text-highlighted">Library</h2>
        <USwitch
          v-model="showNsfw"
          name="show-nsfw"
          label="Show 18+ manga"
          description="When off, they are left out of your lists, search and stats. This applies to this browser only and removes nothing."
          :ui="{ root: 'flex-row-reverse justify-between gap-6', wrapper: 'ms-0' }"
        />
      </section>

      <section>
        <h2 class="mb-4 font-semibold text-highlighted">Change password</h2>
        <form class="max-w-sm space-y-4" @submit.prevent="onSubmit">
          <UAlert v-if="error" color="error" variant="soft" :title="error" />
          <UAlert
            v-if="done"
            color="success"
            variant="soft"
            role="status"
            title="Your password was changed"
            description="Now sign in again with it in the Kotatsu app, or the app will stop syncing."
          />
          <UFormField label="Current password" name="current">
            <UInput v-model="current" type="password" size="lg" class="w-full" autocomplete="current-password" />
          </UFormField>
          <UFormField label="New password" name="password" help="8 to 32 characters">
            <UInput v-model="password" type="password" size="lg" class="w-full" autocomplete="new-password" />
          </UFormField>
          <UFormField label="Repeat it" name="repeated">
            <UInput v-model="repeated" type="password" size="lg" class="w-full" autocomplete="new-password" />
          </UFormField>
          <UButton type="submit" size="lg" :loading="loading" label="Change password" />
        </form>
      </section>
    </div>
  </UContainer>
</template>
