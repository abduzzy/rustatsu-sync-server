// IDs are strings: they are 64-bit, and JavaScript rounds numbers above 2^53.

export interface MangaSummary {
  id: string
  title: string
  author: string | null
  source: string
  cover_url: string
  /** Such as `ONGOING`, as of the phone's last upload. */
  state: string | null
  nsfw: boolean
}

export interface HistoryEntry {
  manga: MangaSummary
  updated_at: number
  /** 0 to 1, or null when unknown. */
  progress: number | null
  /** How many the manga has, or null when unknown. */
  chapters: number | null
}

/** What the reader did with one manga. */
export interface MangaReading {
  history: {
    first_read_at: number
    last_read_at: number
    progress: number | null
    chapters: number | null
  } | null
  categories: { id: string; title: string }[]
}

interface Page {
  /** From 1. */
  page: number
  page_size: number
  /** Rows on all pages together. */
  total: number
}

export interface HistoryPage extends Page {
  history: HistoryEntry[]
}

export interface Category {
  id: string
  title: string
  track: boolean
  show_in_lib: boolean
  count: number
  /** The first three manga. */
  covers: { title: string; cover_url: string }[]
}

export interface Favourite {
  manga: MangaSummary
  category_id: string
  pinned: boolean
}

export interface FavouritesPage extends Page {
  favourites: Favourite[]
  /** Lower than `total` when a manga is in several categories. */
  manga_count: number
}

export interface NamedCount {
  name: string
  count: number
}

export interface LibraryStats {
  favourite_manga: number
  /** Favourites that aren't in the history. */
  unread_favourites: number
  /** By the phone's clock, or null before the first sync. */
  history_synced_at: number | null
  favourites_synced_at: number | null
  status: { finished: number; reading: number; opened: number; unknown: number }
  /** In the order of the months that were asked for. */
  months: number[]
  sources: NamedCount[]
  authors: NamedCount[]
  tags: NamedCount[]
}

/**
 * From the public `/manga` API, whose IDs are numbers and arrive rounded.
 * They are left out here so nothing can use them.
 */
export interface MangaDetail {
  title: string
  alt_title: string | null
  public_url: string
  rating: number
  cover_url: string
  state: string | null
  author: string | null
  source: string
  tags: { title: string }[]
}

export interface SectionCounts {
  added: number
  updated: number
  restored: number
  unchanged: number
}

export interface ImportResult {
  created_at: number | null
  history: SectionCounts
  categories: SectionCounts
  favourites: SectionCounts
  favourites_without_category: number
  skipped_sections: string[]
}

export interface User {
  id: number
  email: string
  nickname: string | null
}

export interface AuthResponse {
  token: string
}
