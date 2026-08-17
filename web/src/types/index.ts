// IDs are strings: they are 64-bit, and JavaScript rounds numbers above 2^53.

export interface MangaSummary {
  id: string
  title: string
  author: string | null
  source: string
  cover_url: string
  nsfw: boolean
}

export interface HistoryEntry {
  manga: MangaSummary
  updated_at: number
  /** 0 to 1, or null when unknown. */
  progress: number | null
}

export interface Category {
  id: string
  title: string
  track: boolean
  show_in_lib: boolean
}

export interface Favourite {
  manga: MangaSummary
  category_id: string
  pinned: boolean
}

export interface FavouritesResponse {
  categories: Category[]
  favourites: Favourite[]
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
