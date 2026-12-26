import { expect, test } from 'vitest'
import { createLibrary } from '../demo/library'
import type { FavouritesPage, HistoryPage, ImportResult, LibraryStats } from '../src/types'

test('the demo library pages, removes, syncs and imports', () => {
  const library = createLibrary()
  const get = <T>(address: string) => library.answer('GET', address)!.body as T
  const history = () => get<HistoryPage>('/api/v1/history')
  const stats = () => get<LibraryStats>('/api/v1/stats')

  expect(history()).toMatchObject({ page: 1, total: 130 })
  expect(get<HistoryPage>('/api/v1/history?page=9')).toMatchObject({ page: 3 })
  expect(get<HistoryPage>('/api/v1/history?nsfw=false').total).toBeLessThan(130)
  expect(get<HistoryPage>('/api/v1/history?q=demo+reader').total).toBeGreaterThan(0)
  expect(get<FavouritesPage>('/api/v1/favourites').total).toBe(stats().favourite_manga)

  const { id } = history().history[0].manga
  expect(library.answer('DELETE', `/api/v1/history/${id}`)?.status).toBe(204)
  expect(library.answer('DELETE', `/api/v1/history/${id}`)?.status).toBe(404)
  const before = stats().history_synced_at!
  library.syncPhone()
  expect(stats().history_synced_at).toBeGreaterThan(before)
  expect(history().total).toBe(129)

  const imported = library.answer('POST', '/api/v1/backup/import')!.body as ImportResult
  expect(imported.history).toMatchObject({ restored: 1, unchanged: 129 })
  expect(history().total).toBe(130)

  // Unstarted favourites are those without history.
  const unread = get<FavouritesPage>('/api/v1/favourites?unread=true')
  expect(unread.manga_count).toBe(stats().unread_favourites)
  expect(unread.total).toBeGreaterThan(0)
  expect(get(`/api/v1/manga/${unread.favourites[0].manga.id}`)).toMatchObject({ history: null })
  const [tag] = stats().tags
  expect(get<HistoryPage>(`/api/v1/history?tag=${encodeURIComponent(tag.name)}`).total).toBe(tag.count)
  // Pages belong to the web app.
  expect(library.answer('GET', '/stats')).toBeNull()
})
