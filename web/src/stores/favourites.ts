import { toValue, type MaybeRefOrGetter } from 'vue'
import { useQuery, useQueryCache } from '@pinia/colada'
import { fetchCategories, fetchFavourites, removeFavourite } from '../api/library'
import type { Favourite, FavouritesPage } from '../types'
import { LIBRARY_FRESH_MS, LIBRARY_KEY, reloadLibrary } from './cache'
import { removeOnce } from './removeOnce'
import { showNsfw } from './settings'

export function useCategories() {
  return useQuery({
    key: () => [...LIBRARY_KEY, 'categories', { showNsfw: showNsfw.value }],
    query: ({ signal }) => fetchCategories(showNsfw.value, signal),
    staleTime: LIBRARY_FRESH_MS,
  })
}

export function useFavourites(
  options: MaybeRefOrGetter<{ page: number; search: string; category: string; unread: boolean }>,
) {
  const cache = useQueryCache()
  const all = () => ({ ...toValue(options), showNsfw: showNsfw.value })
  const query = useQuery({
    key: () => [...LIBRARY_KEY, 'favourites', all()],
    query: ({ signal }) => fetchFavourites(all(), signal),
    staleTime: LIBRARY_FRESH_MS,
    // Keep the current page on screen until the next one is here.
    placeholderData: (previous: FavouritesPage | undefined) => previous,
  })

  async function remove(favourite: Favourite): Promise<void> {
    await removeOnce(() => removeFavourite(favourite.category_id, favourite.manga.id))
    await reloadLibrary(cache)
  }

  return { ...query, remove }
}
