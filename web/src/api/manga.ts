import { get } from './client'
import type { MangaDetail } from '../types'

export async function fetchManga(
  id: string,
  signal?: AbortSignal,
): Promise<MangaDetail> {
  return get<MangaDetail>(`/manga/${id}`, signal)
}
