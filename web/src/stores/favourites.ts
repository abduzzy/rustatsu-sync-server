import { computed } from 'vue'
import { useQuery, useQueryCache } from '@pinia/colada'
import { fetchFavourites, removeFavourite } from '../api/library'
import type { Category, Favourite, FavouritesResponse } from '../types'
import { LIBRARY_FRESH_MS, LIBRARY_KEY, updateLoaded } from './cache'
import { removeOnce } from './removeOnce'

const FAVOURITES_KEY = [...LIBRARY_KEY, 'favourites']

export interface FavouriteSection {
  category: Category
  favourites: Favourite[]
}

export function useFavouritesStore() {
  const cache = useQueryCache()
  const { data, error, isPending } = useQuery({
    key: FAVOURITES_KEY,
    query: ({ signal }) => fetchFavourites(signal),
    staleTime: LIBRARY_FRESH_MS,
  })

  // The server sends both lists in display order.
  const sections = computed<FavouriteSection[]>(() => {
    const byCategory = new Map<string, Favourite[]>()
    for (const favourite of data.value?.favourites ?? []) {
      const group = byCategory.get(favourite.category_id)
      if (group) group.push(favourite)
      else byCategory.set(favourite.category_id, [favourite])
    }
    return (data.value?.categories ?? []).map((category) => ({
      category,
      favourites: byCategory.get(category.id) ?? [],
    }))
  })

  function categoryTitle(favourite: Favourite): string {
    return (
      data.value?.categories.find((item) => item.id === favourite.category_id)
        ?.title ?? ''
    )
  }

  async function remove(favourite: Favourite): Promise<void> {
    await removeOnce(() =>
      removeFavourite(favourite.category_id, favourite.manga.id),
    )
    updateLoaded<FavouritesResponse>(cache, FAVOURITES_KEY, (loaded) => ({
      ...loaded,
      favourites: loaded.favourites.filter(
        (item) =>
          item.manga.id !== favourite.manga.id ||
          item.category_id !== favourite.category_id,
      ),
    }))
  }

  return { sections, error, isPending, categoryTitle, remove }
}
