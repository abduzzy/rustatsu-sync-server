import { useQueryCache, type EntryKey } from '@pinia/colada'

/** How long loaded data is shown without asking the server again. */
export const LIBRARY_FRESH_MS = 5 * 60_000

/** Start of the keys for everything an import can change. */
export const LIBRARY_KEY = ['library'] as const

/**
 * Changes a loaded list after the server accepted the same change, instead of
 * loading the whole list again.
 */
export function updateLoaded<T>(
  cache: ReturnType<typeof useQueryCache>,
  key: EntryKey,
  change: (data: T) => T,
): void {
  const entry = cache.getEntries({ key, exact: true })[0]
  if (!entry) return

  // A list that is loading right now may predate the change. Setting data also
  // marks it as fresh, so remember whether a new copy was due.
  const reload = entry.stale || entry.asyncStatus.value === 'loading'
  cache.cancelQueries({ key, exact: true })
  const data = entry.state.value.data as T | undefined
  if (data !== undefined) cache.setQueryData(key, change(data))
  if (reload) void cache.invalidateQueries({ key, exact: true })
}

/** Forgets everything, so the next person to sign in can't see it. */
export function clearCache(): void {
  const cache = useQueryCache()
  cache.cancelQueries()
  for (const entry of cache.getEntries()) cache.remove(entry)
}
