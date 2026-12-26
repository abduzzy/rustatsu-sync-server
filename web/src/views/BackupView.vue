<script setup lang="ts">
import { computed, ref } from 'vue'
import { useQueryCache } from '@pinia/colada'
import { downloadBackup, importBackup, previewBackup } from '../api/backup'
import { ApiError } from '../api/client'
import { LIBRARY_KEY } from '../stores/cache'
import type { ImportResult } from '../types'

const MAX_FILE_BYTES = 50 * 1024 * 1024
const TOO_LARGE = 'This file is too large. The limit is 50 MB.'

const SECTION_NAMES: Record<string, string> = {
  settings: 'app settings',
  reader_grid: 'reader tap settings',
  bookmarks: 'bookmarks',
  sources: 'manga sources',
  scrobbling: 'tracker links',
  statistics: 'reading statistics',
  saved_filters: 'saved filters',
}

const cache = useQueryCache()

const exporting = ref(false)
const exportError = ref('')

const input = ref<HTMLInputElement | null>(null)
const file = ref<File | null>(null)
const result = ref<ImportResult | null>(null)
const step = ref<'choose' | 'checking' | 'preview' | 'importing' | 'done'>('choose')
const importError = ref('')

function messageOf(error: unknown): string {
  if (error instanceof ApiError && error.status === 413) return TOO_LARGE
  return error instanceof Error && error.message
    ? error.message
    : 'Something went wrong'
}

async function onExport() {
  exporting.value = true
  exportError.value = ''
  try {
    const backup = await downloadBackup()
    const url = URL.createObjectURL(backup.file)
    const link = document.createElement('a')
    link.href = url
    link.download = backup.name
    link.click()
    // Give the browser time to start reading the file.
    setTimeout(() => URL.revokeObjectURL(url), 60_000)
  } catch (error) {
    exportError.value = messageOf(error)
  } finally {
    exporting.value = false
  }
}

async function onFileChosen(event: Event) {
  const target = event.target as HTMLInputElement
  const chosen = target.files?.[0]
  // Lets the same file be chosen again.
  target.value = ''
  if (!chosen) return

  importError.value = ''
  result.value = null
  if (chosen.size > MAX_FILE_BYTES) {
    importError.value = TOO_LARGE
    step.value = 'choose'
    return
  }

  file.value = chosen
  step.value = 'checking'
  try {
    result.value = await previewBackup(chosen)
    step.value = 'preview'
  } catch (error) {
    importError.value = messageOf(error)
    step.value = 'choose'
  }
}

async function onImport() {
  if (!file.value) return
  importError.value = ''
  step.value = 'importing'
  try {
    result.value = await importBackup(file.value)
    void cache.invalidateQueries({ key: [...LIBRARY_KEY] })
    step.value = 'done'
    file.value = null
  } catch (error) {
    importError.value = messageOf(error)
    step.value = 'preview'
  }
}

function reset() {
  file.value = null
  result.value = null
  importError.value = ''
  step.value = 'choose'
}

const rows = computed(() =>
  result.value
    ? [
        { name: 'History', ...result.value.history },
        { name: 'Categories', ...result.value.categories },
        { name: 'Favourites', ...result.value.favourites },
      ]
    : [],
)

const hasChanges = computed(() =>
  rows.value.some((row) => row.added + row.updated + row.restored > 0),
)

const skipped = computed(() =>
  (result.value?.skipped_sections ?? [])
    .map((section) => SECTION_NAMES[section] ?? section)
    .join(', '),
)

const createdAt = computed(() =>
  result.value?.created_at
    ? new Date(result.value.created_at).toLocaleString()
    : null,
)
</script>

<template>
  <UContainer class="grid items-start gap-6 py-6 sm:py-8 lg:grid-cols-2">
    <h1 class="text-2xl lg:col-span-2 font-semibold tracking-tight text-highlighted">Backup</h1>

    <UCard>
      <h2 class="font-semibold text-highlighted">Export</h2>
      <p class="mb-4 mt-1 text-sm text-muted">
        Download your history, categories and favourites as a file the Kotatsu
        app can restore.
      </p>
      <UButton
        icon="i-lucide-download"
        label="Download backup"
        :loading="exporting"
        @click="onExport"
      />
      <UAlert v-if="exportError" class="mt-4" color="error" variant="soft" :title="exportError" />
    </UCard>

    <UCard>
      <h2 class="font-semibold text-highlighted">Import</h2>
      <p class="mb-4 mt-1 text-sm text-muted">
        Add a backup made by the app or by this page (.bk.zip) to your library.
        Nothing is deleted, but items you removed earlier come back if they are
        in the backup. You see the changes before anything is saved.
      </p>

      <input
        ref="input"
        type="file"
        accept=".zip,application/zip"
        class="hidden"
        aria-label="Backup file"
        @change="onFileChosen"
      />
      <UButton
        v-if="step === 'choose' || step === 'checking'"
        icon="i-lucide-upload"
        label="Choose backup"
        color="neutral"
        variant="outline"
        :loading="step === 'checking'"
        @click="input?.click()"
      />

      <div v-if="result" class="space-y-4">
        <UAlert
          v-if="step === 'done'"
          color="success"
          variant="soft"
          icon="i-lucide-check"
          title="Backup imported"
          description="Your phones get these changes at their next sync."
        />
        <p v-else class="text-sm">
          <strong>{{ file?.name }}</strong>
          <template v-if="createdAt">, made {{ createdAt }}</template>
        </p>

        <div class="overflow-x-auto">
          <table class="w-full text-xs sm:text-sm">
            <thead>
              <tr class="border-b border-default text-right">
                <th class="py-2 text-left"><span class="sr-only">Section</span></th>
                <th class="px-1 py-2 sm:px-2 font-medium">New</th>
                <th class="px-1 py-2 sm:px-2 font-medium">Updated</th>
                <th class="px-1 py-2 sm:px-2 font-medium">Restored</th>
                <th class="px-1 py-2 sm:px-2 font-medium">Unchanged</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="row in rows"
                :key="row.name"
                class="border-b border-default text-right tabular-nums"
              >
                <th class="py-2 text-left font-medium">{{ row.name }}</th>
                <td class="px-1 py-2 sm:px-2">{{ row.added.toLocaleString() }}</td>
                <td class="px-1 py-2 sm:px-2">{{ row.updated.toLocaleString() }}</td>
                <td class="px-1 py-2 sm:px-2">{{ row.restored.toLocaleString() }}</td>
                <td class="px-1 py-2 sm:px-2">{{ row.unchanged.toLocaleString() }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <p v-if="result.favourites_without_category > 0" class="text-sm text-muted">
          {{ result.favourites_without_category.toLocaleString() }} favourites
          are left out because their category is missing.
        </p>
        <p v-if="skipped" class="text-sm text-muted">
          Not imported, because this server doesn't store them: {{ skipped }}.
        </p>
        <p v-if="step !== 'done' && !hasChanges" class="text-sm">
          Everything in this backup is already in your library.
        </p>

        <div class="flex gap-2">
          <UButton
            v-if="step !== 'done' && hasChanges"
            label="Import"
            :loading="step === 'importing'"
            @click="onImport"
          />
          <UButton
            :label="step === 'done' ? 'Import another' : 'Cancel'"
            color="neutral"
            variant="outline"
            :disabled="step === 'importing'"
            @click="reset"
          />
        </div>
      </div>

      <UAlert v-if="importError" class="mt-4" color="error" variant="soft" :title="importError" />
    </UCard>
  </UContainer>
</template>
