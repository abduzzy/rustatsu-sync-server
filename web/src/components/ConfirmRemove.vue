<script setup lang="ts" generic="T">
import { ref, watch } from 'vue'

const props = defineProps<{
  title: string
  from: string
  action: (item: T) => Promise<void>
}>()
/** The item to remove; the dialog is open while it is set. */
const item = defineModel<T | null>({ required: true })

const busy = ref(false)
const error = ref('')

watch(item, () => {
  error.value = ''
})

async function confirm() {
  if (item.value === null || busy.value) return
  busy.value = true
  error.value = ''
  try {
    await props.action(item.value)
    item.value = null
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Failed to remove'
  } finally {
    busy.value = false
  }
}

function onOpenChange(open: boolean) {
  if (!open && !busy.value) item.value = null
}
</script>

<template>
  <UModal
    :open="item !== null"
    title="Remove manga?"
    :description="`“${title}” will be removed from ${from}, and from your phones at their next sync.`"
    @update:open="onOpenChange"
  >
    <template v-if="error" #body>
      <UAlert color="error" :title="error" />
    </template>
    <template #footer>
      <UButton
        label="Remove"
        color="error"
        :loading="busy"
        @click="confirm"
      />
      <UButton
        label="Cancel"
        color="neutral"
        variant="outline"
        :disabled="busy"
        @click="onOpenChange(false)"
      />
    </template>
  </UModal>
</template>
