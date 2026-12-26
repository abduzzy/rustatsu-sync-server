// The made-up library of `npm run demo`. Answers like the Rust server, from memory only.
import type {
  AuthResponse, Category, FavouritesPage, HistoryPage, ImportResult, LibraryStats, MangaDetail,
  MangaReading, MangaSummary, NamedCount, SectionCounts, User,
} from '../src/types'

const HOUR = 3_600_000
const DAY = 24 * HOUR
const PAGE_SIZE = 60

const SERIES: [title: string, author: string, genre: string, color: string][] = [
  ['The Lighthouse Keeper of Io', 'Mara Ellison', 'Sci-fi', '#1f3a5f'],
  ['Tea House at the End of the Line', 'Ren Okada', 'Slice of life', '#c8553d'],
  ['Clockwork Fox', 'Ines Duarte', 'Adventure', '#e09f3e'],
  ['My Neighbour Is a Retired Dragon', 'Ren Okada', 'Comedy', '#588157'],
  ['Paper Moon Detectives', 'Tobias Lind', 'Mystery', '#4a4e69'],
  ['Salt and Starlight', 'Yuna Seo', 'Fantasy', '#7b2d5b'],
  ['The Baker Who Forgot Her Name', 'Amara Nwosu', 'Drama', '#b5838d'],
  ['Rooftop Garden Club', 'Hana Mori', 'School', '#2a9d8f'],
  ['Last Train to Kitsune', 'Tobias Lind', 'Supernatural', '#9b2226'],
  ['Umbrella Weather', 'Yuna Seo', 'Romance', '#577590'],
  ['Iron Orchard', 'Ines Duarte', 'Action', '#6c584c'],
  ['Midnight Ramen Society', 'Hana Mori', 'Slice of life', '#d62828'],
  ['Glass Whale', 'Amara Nwosu', 'Fantasy', '#118ab2'],
  ['A Field Guide to Small Gods', 'Tobias Lind', 'Supernatural', '#606c38'],
]
const SOURCES = ['SAMPLE_SCANS', 'SAMPLE_SCANS', 'DEMO_READER', 'PAPER_LANTERN']
const STATES = ['ONGOING', 'FINISHED', 'ONGOING', 'PAUSED', null]
const VOLUMES = 10

function cover(index: number, title: string, color: string): string {
  const lines = ['']
  for (const word of title.split(' ')) {
    const longer = `${lines[lines.length - 1]} ${word}`.trim()
    if (longer.length > 14) lines.push(word)
    else lines[lines.length - 1] = longer
  }
  const text = lines.map((line, i) => `<text x="14" y="${225 + i * 21}">${line}</text>`).join('')
  const hill = 150 + ((index * 29) % 40)
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 300"><rect width="200" height="300" fill="${color}"/><circle cx="${40 + ((index * 53) % 130)}" cy="86" r="${34 + ((index * 17) % 30)}" fill="#fff" fill-opacity=".85"/><path d="M0 ${hill}Q60 ${hill - 50} 110 ${hill}T200 ${hill - 14}V300H0Z" fill="#000" fill-opacity=".45"/><g fill="#fff" font-family="sans-serif" font-size="17" font-weight="700">${text}</g></svg>`
  return `data:image/svg+xml,${encodeURIComponent(svg)}`
}

const MANGA = Array.from({ length: SERIES.length * VOLUMES }, (_, index) => {
  const [name, author, genre, color] = SERIES[index % SERIES.length]
  const volume = Math.floor(index / SERIES.length) + 1
  const title = volume > 1 ? `${name} ${volume}` : name
  return {
    tags: [genre, index % 2 ? 'Award winning' : 'Full colour'],
    chapters: index % 8 === 5 ? null : 12 + ((index * 41) % 180),
    summary: {
      // 64-bit like the real ones, which only survive as text.
      id: String(4611686018427387905n + BigInt(index) * 90071992547409n),
      title,
      author,
      source: SOURCES[index % SOURCES.length],
      // Some covers are gone from their source, as happens in real libraries.
      cover_url: index % 9 === 4 ? '/demo/removed-cover.jpg' : cover(index, title, color),
      state: STATES[index % STATES.length],
      nsfw: index % 13 === 6,
    } satisfies MangaSummary,
  }
})
const INDEXES = MANGA.map((_, index) => index)

interface HistoryRow { index: number; updatedAt: number; progress: number | null }
interface FavouriteRow { index: number; category: string; pinned: boolean }

const CATEGORIES = [
  { id: '1', title: 'Reading', track: true, show_in_lib: true },
  { id: '2', title: 'Finished', track: false, show_in_lib: true },
  { id: '3', title: 'Someday', track: false, show_in_lib: false },
]
const favouriteKey = (category: string, index: number) => `${category}/${index}`

export interface Answer {
  status: number
  body?: unknown
  headers?: Record<string, string>
}
const ok = <T>(body: T): Answer => ({ status: 200, body })
const refuse = (status: number, body: string): Answer => ({ status, body })
const NO_CONTENT: Answer = { status: 204 }
const ALREADY_REMOVED = refuse(404, 'This item was already removed')

export function createLibrary(onMail: (link: string) => void = () => {}) {
  let history: Map<number, HistoryRow>
  let favourites: Map<string, FavouriteRow>
  let removedHistory: Map<number, HistoryRow>
  let removedFavourites: Map<string, FavouriteRow>
  let historySync: number
  let favouritesSync: number
  let mailed: boolean

  function reset() {
    const now = Date.now()
    history = new Map(
      INDEXES.filter((index) => index % 17 !== 5).slice(0, 130).map((index) => [index, {
        index,
        updatedAt: now - 3 * HOUR - index ** 1.35 * DAY * 0.9,
        progress: index % 11 === 7 ? null : index % 3 === 1 ? 1 : ((index * 37) % 100) / 100,
      }]),
    )
    favourites = new Map(
      INDEXES.filter((index) => index % 3 !== 1 || index < 10).map((index) => {
        const category = CATEGORIES[index % 7 === 0 ? 1 : index % 5 === 0 ? 2 : 0].id
        return [favouriteKey(category, index), { index, category, pinned: index % 17 === 3 }]
      }),
    )
    removedHistory = new Map()
    removedFavourites = new Map()
    historySync = now - 2 * HOUR
    favouritesSync = now - 3 * DAY
    mailed = false
  }
  reset()

  /** A phone reads one more chapter and uploads it, plus what was removed here. */
  function syncPhone(): string {
    historySync = Date.now()
    const oldest = [...history.values()].sort((a, b) => a.updatedAt - b.updatedAt)[0]
    const removed = removedHistory.size + removedFavourites.size
    const kept = removed > 0 ? ` Removed items the server kept removed: ${removed}.` : ''
    if (!oldest) return `Phone synced.${kept}`
    history.set(oldest.index, { ...oldest, updatedAt: historySync, progress: 0.5 })
    return `Phone synced after reading "${MANGA[oldest.index].summary.title}".${kept}`
  }

  /** The sample backup is the library as it was at the start. */
  function importBackup(write: boolean): ImportResult {
    const count = <K, V>(live: Map<K, V>, removed: Map<K, V>): SectionCounts => {
      const counts = { added: 0, updated: 0, restored: removed.size, unchanged: live.size }
      if (write) {
        for (const [key, row] of removed) live.set(key, row)
        removed.clear()
      }
      return counts
    }
    return {
      created_at: Date.now() - 3 * DAY,
      history: count(history, removedHistory),
      categories: { added: 0, updated: 0, restored: 0, unchanged: CATEGORIES.length },
      favourites: count(favourites, removedFavourites),
      favourites_without_category: 0,
      skipped_sections: ['settings', 'bookmarks', 'sources'],
    }
  }

  function filterFor(query: URLSearchParams) {
    const search = (query.get('q') ?? '').trim().toLowerCase()
    const showNsfw = query.get('nsfw') !== 'false'
    return ({ index }: { index: number }) => {
      const { title, author, source, nsfw } = MANGA[index].summary
      return (showNsfw || !nsfw) &&
        [title, author, source, source.replaceAll('_', ' ')]
          .some((text) => text.toLowerCase().includes(search))
    }
  }

  function paged<T>(rows: T[], query: URLSearchParams) {
    const last = Math.max(1, Math.ceil(rows.length / PAGE_SIZE))
    const page = Math.min(last, Math.max(1, Number(query.get('page') ?? 1)))
    return {
      rows: rows.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE),
      info: { page, page_size: PAGE_SIZE, total: rows.length },
    }
  }

  const favouritesIn = (category: string, query: URLSearchParams) =>
    [...favourites.values()]
      .filter((row) => row.category === category)
      .filter(filterFor(query))
      .sort((a, b) => Number(b.pinned) - Number(a.pinned) || a.index - b.index)

  function listHistory(query: URLSearchParams): HistoryPage {
    const tag = query.get('tag')?.toLowerCase()
    const rows = [...history.values()]
      .filter(filterFor(query))
      .filter(({ index }) => !tag || MANGA[index].tags.some((name) => name.toLowerCase() === tag))
      .sort((a, b) => b.updatedAt - a.updatedAt)
    const page = paged(rows, query)
    return {
      ...page.info,
      history: page.rows.map(({ index, updatedAt, progress }) => ({
        manga: MANGA[index].summary, updated_at: updatedAt, progress, chapters: MANGA[index].chapters,
      })),
    }
  }

  function listFavourites(query: URLSearchParams): FavouritesPage {
    const chosen = query.get('category')
    const rows = CATEGORIES
      .filter(({ id }) => !chosen || id === chosen)
      .flatMap(({ id }) => favouritesIn(id, query))
      .filter(({ index }) => query.get('unread') !== 'true' || !history.has(index))
    const page = paged(rows, query)
    return {
      ...page.info,
      manga_count: new Set(rows.map((row) => row.index)).size,
      favourites: page.rows.map(({ index, category, pinned }) => ({
        manga: MANGA[index].summary, category_id: category, pinned,
      })),
    }
  }

  function listCategories(query: URLSearchParams): { categories: Category[] } {
    return {
      categories: CATEGORIES.map((category) => {
        const rows = favouritesIn(category.id, query)
        return {
          ...category,
          count: rows.length,
          covers: rows.slice(0, 3).map(({ index }) => {
            const { title, cover_url } = MANGA[index].summary
            return { title, cover_url }
          }),
        }
      }),
    }
  }

  function stats(query: URLSearchParams): LibraryStats {
    const rows = [...history.values()].filter(filterFor(query))
    const starts = (query.get('months') ?? '').split(',').filter(Boolean).map(Number)
    const tally = (namesOf: (manga: typeof MANGA[number]) => string[]): NamedCount[] => {
      const counts = new Map<string, number>()
      for (const { index } of rows) {
        for (const name of namesOf(MANGA[index])) counts.set(name, (counts.get(name) ?? 0) + 1)
      }
      return [...counts]
        .map(([name, count]) => ({ name, count }))
        .sort((a, b) => b.count - a.count)
    }
    const having = (test: (progress: number) => boolean) =>
      rows.filter(({ progress }) => progress !== null && test(progress)).length
    return {
      favourite_manga: listFavourites(query).manga_count,
      unread_favourites: listFavourites(new URLSearchParams([...query, ['unread', 'true']])).manga_count,
      history_synced_at: historySync,
      // Only reading is synced again, so the two times differ.
      favourites_synced_at: favouritesSync,
      status: {
        finished: having((progress) => progress >= 0.995),
        reading: having((progress) => progress >= 0.005 && progress < 0.995),
        opened: having((progress) => progress < 0.005),
        unknown: rows.filter(({ progress }) => progress === null).length,
      },
      months: starts.map((start, i) =>
        rows.filter(({ updatedAt }) =>
          updatedAt >= start && updatedAt < (starts[i + 1] ?? Infinity)).length),
      sources: tally(({ summary }) => [summary.source]),
      authors: tally(({ summary }) => [summary.author ?? '']),
      tags: tally(({ tags }) => tags),
    }
  }

  function detail(id: string): Answer {
    const found = MANGA.find(({ summary }) => summary.id === id)
    if (!found) return refuse(404, 'manga not found')
    const { title, author, source, cover_url, state } = found.summary
    return ok<MangaDetail>({
      title, author, source, cover_url,
      alt_title: null,
      public_url: 'https://example.com/',
      rating: 0.86,
      state,
      tags: found.tags.map((title) => ({ title })),
    })
  }

  function reading(index: number): MangaReading {
    const row = history.get(index)
    return {
      history: row
        ? {
            first_read_at: row.updatedAt - (5 + index) * DAY,
            last_read_at: row.updatedAt,
            progress: row.progress,
            chapters: MANGA[index].chapters,
          }
        : null,
      categories: CATEGORIES
        .filter(({ id }) => favourites.has(favouriteKey(id, index)))
        .map(({ id, title }) => ({ id, title })),
    }
  }

  function remove<K, V>(live: Map<K, V>, removed: Map<K, V>, key: K): Answer {
    const row = live.get(key)
    if (!row) return ALREADY_REMOVED
    live.delete(key)
    removed.set(key, row)
    return NO_CONTENT
  }
  const indexOf = (id: string) => MANGA.findIndex(({ summary }) => summary.id === id)

  /** `null` when the address isn't part of the API. */
  function answer(method: string, address: string, body = ''): Answer | null {
    const { pathname, searchParams } = new URL(address, 'http://demo')
    const parts = pathname.split('/').filter(Boolean)

    if (method === 'DELETE' && pathname.startsWith('/api/v1/history/')) {
      return remove(history, removedHistory, indexOf(parts[3]))
    }
    if (method === 'DELETE' && pathname.startsWith('/api/v1/favourites/')) {
      return remove(favourites, removedFavourites, favouriteKey(parts[3], indexOf(parts[4])))
    }
    if (method === 'GET' && pathname.startsWith('/api/v1/manga/')) {
      return ok(reading(indexOf(parts[3])))
    }
    if (method === 'GET' && parts[0] === 'manga' && parts.length === 2) return detail(parts[1])

    switch (`${method} ${pathname}`) {
      case 'POST /auth':
        return JSON.parse(body).password.includes('wrong')
          ? refuse(401, 'Wrong email or password')
          : ok<AuthResponse>({ token: 'demo' })
      case 'POST /forgot-password':
        mailed = true
        onMail('/reset-password#demo-token')
        return NO_CONTENT
      case 'POST /reset-password':
        if (!mailed) return refuse(404, 'The reset link is invalid or has expired')
        mailed = false
        return { status: 200 }
      case 'POST /api/v1/password':
        return JSON.parse(body).current_password.includes('wrong')
          ? refuse(400, 'The current password is wrong')
          : NO_CONTENT
      case 'GET /me':
        return ok<User>({ id: 1, email: 'demo@example.com', nickname: null })
      case 'GET /api/v1/history':
        return ok(listHistory(searchParams))
      case 'GET /api/v1/favourites':
        return ok(listFavourites(searchParams))
      case 'GET /api/v1/categories':
        return ok(listCategories(searchParams))
      case 'GET /api/v1/stats':
        return ok(stats(searchParams))
      case 'POST /api/v1/backup/preview':
        return ok(importBackup(false))
      case 'POST /api/v1/backup/import':
        return ok(importBackup(true))
      case 'GET /api/v1/backup':
        return {
          status: 200,
          body: 'Not a real backup: made by the Rustatsu demo.',
          headers: { 'Content-Disposition': 'attachment; filename="demo.bk.zip"' },
        }
    }
    return pathname.startsWith('/api/') || pathname.startsWith('/demo/')
      ? refuse(404, 'not found')
      : null
  }

  return { answer, reset, syncPhone }
}
