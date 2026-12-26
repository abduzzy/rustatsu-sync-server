import { del, get } from './client'
import type { Category, FavouritesPage, HistoryPage, LibraryStats, MangaReading } from '../types'

export interface ListOptions {
  page: number
  search: string
  showNsfw: boolean
}

/** Leaves out empty values, so the server uses its defaults. */
function address(path: string, params: Record<string, string>): string {
  const query = new URLSearchParams(
    Object.entries(params).filter(([, value]) => value !== ''),
  ).toString()
  return query ? `${path}?${query}` : path
}

const listParams = ({ page, search, showNsfw }: ListOptions) => ({
  page: page > 1 ? String(page) : '',
  q: search.trim(),
  ...nsfwParam(showNsfw),
})
const nsfwParam = (showNsfw: boolean) => ({ nsfw: showNsfw ? '' : 'false' })

export function fetchHistory(
  options: ListOptions & { tag: string },
  signal?: AbortSignal,
): Promise<HistoryPage> {
  return get<HistoryPage>(
    address('/api/v1/history', { ...listParams(options), tag: options.tag }),
    signal,
  )
}

export function fetchFavourites(
  options: ListOptions & { category: string; unread: boolean },
  signal?: AbortSignal,
): Promise<FavouritesPage> {
  return get<FavouritesPage>(
    address('/api/v1/favourites', {
      ...listParams(options),
      category: options.category,
      unread: options.unread ? 'true' : '',
    }),
    signal,
  )
}

export function fetchReading(mangaId: string, signal?: AbortSignal): Promise<MangaReading> {
  return get<MangaReading>(`/api/v1/manga/${mangaId}`, signal)
}

export async function fetchCategories(
  showNsfw: boolean,
  signal?: AbortSignal,
): Promise<Category[]> {
  const response = await get<{ categories: Category[] }>(
    address('/api/v1/categories', nsfwParam(showNsfw)),
    signal,
  )
  return response.categories
}

/** Counts the history of each month that starts at one of the given dates. */
export function fetchStats(
  months: Date[],
  showNsfw: boolean,
  signal?: AbortSignal,
): Promise<LibraryStats> {
  return get<LibraryStats>(
    address('/api/v1/stats', {
      months: months.map((month) => month.getTime()).join(','),
      ...nsfwParam(showNsfw),
    }),
    signal,
  )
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
