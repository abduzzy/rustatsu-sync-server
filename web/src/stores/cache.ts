import { useQueryCache } from '@pinia/colada'

/** How long loaded data is shown without asking the server again. */
export const LIBRARY_FRESH_MS = 5 * 60_000

/** Start of the keys for everything an import or a removal can change. */
export const LIBRARY_KEY = ['library'] as const

/**
 * Loads what is on screen again, and the rest when it is next opened. Resolves
 * once the screen is up to date.
 */
export async function reloadLibrary(cache: ReturnType<typeof useQueryCache>): Promise<void> {
  // A list that is loading right now may predate the change.
  cache.cancelQueries({ key: LIBRARY_KEY })
  await cache.invalidateQueries({ key: LIBRARY_KEY })
}

/** Forgets everything, so the next person to sign in can't see it. */
export function clearCache(): void {
  const cache = useQueryCache()
  cache.cancelQueries()
  for (const entry of cache.getEntries()) cache.remove(entry)
}
