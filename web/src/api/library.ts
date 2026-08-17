import { del, get } from './client'
import type { FavouritesResponse, HistoryEntry } from '../types'

export async function fetchHistory(signal?: AbortSignal): Promise<HistoryEntry[]> {
  const response = await get<{ history: HistoryEntry[] }>('/api/v1/history', signal)
  return response.history
}

export async function fetchFavourites(
  signal?: AbortSignal,
): Promise<FavouritesResponse> {
  return get<FavouritesResponse>('/api/v1/favourites', signal)
}

export async function removeHistory(mangaId: string): Promise<void> {
  await del(`/api/v1/history/${mangaId}`)
}

export async function removeFavourite(
  categoryId: string,
  mangaId: string,
): Promise<void> {
  await del(`/api/v1/favourites/${categoryId}/${mangaId}`)
}
