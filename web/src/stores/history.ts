import { toValue, type MaybeRefOrGetter } from 'vue'
import { useQuery, useQueryCache } from '@pinia/colada'
import { fetchHistory, removeHistory } from '../api/library'
import type { HistoryEntry, HistoryPage } from '../types'
import { LIBRARY_FRESH_MS, LIBRARY_KEY, reloadLibrary } from './cache'
import { removeOnce } from './removeOnce'
import { showNsfw } from './settings'

export function useHistory(options: MaybeRefOrGetter<{ page: number; search: string; tag: string }>) {
  const cache = useQueryCache()
  const all = () => ({ ...toValue(options), showNsfw: showNsfw.value })
  const query = useQuery({
    key: () => [...LIBRARY_KEY, 'history', all()],
    query: ({ signal }) => fetchHistory(all(), signal),
    staleTime: LIBRARY_FRESH_MS,
    // Keep the current page on screen until the next one is here.
    placeholderData: (previous: HistoryPage | undefined) => previous,
  })

  async function remove(entry: HistoryEntry): Promise<void> {
    await removeOnce(() => removeHistory(entry.manga.id))
    await reloadLibrary(cache)
  }

  return { ...query, remove }
}
