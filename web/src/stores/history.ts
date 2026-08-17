import { computed } from 'vue'
import { useQuery, useQueryCache } from '@pinia/colada'
import { fetchHistory, removeHistory } from '../api/library'
import type { HistoryEntry } from '../types'
import { LIBRARY_FRESH_MS, LIBRARY_KEY, updateLoaded } from './cache'
import { removeOnce } from './removeOnce'

const HISTORY_KEY = [...LIBRARY_KEY, 'history']

export function useHistoryStore() {
  const cache = useQueryCache()
  const { data, error, isPending } = useQuery({
    key: HISTORY_KEY,
    query: ({ signal }) => fetchHistory(signal),
    staleTime: LIBRARY_FRESH_MS,
  })

  const entries = computed(() => data.value ?? [])

  async function remove(entry: HistoryEntry): Promise<void> {
    await removeOnce(() => removeHistory(entry.manga.id))
    updateLoaded<HistoryEntry[]>(cache, HISTORY_KEY, (loaded) =>
      loaded.filter((item) => item.manga.id !== entry.manga.id),
    )
  }

  return { entries, error, isPending, remove }
}
