import { getResponse, postFile } from './client'
import type { ImportResult } from '../types'

export async function downloadBackup(): Promise<{ file: Blob; name: string }> {
  const response = await getResponse('/api/v1/backup')
  const disposition = response.headers.get('Content-Disposition') ?? ''
  const name = /filename="([^"]+)"/.exec(disposition)?.[1] ?? 'kotatsu.bk.zip'
  return { file: await response.blob(), name }
}

export async function previewBackup(file: File): Promise<ImportResult> {
  return postFile<ImportResult>('/api/v1/backup/preview', file)
}

export async function importBackup(file: File): Promise<ImportResult> {
  return postFile<ImportResult>('/api/v1/backup/import', file)
}
