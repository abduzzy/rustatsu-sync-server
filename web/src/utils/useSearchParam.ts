import { computed, type WritableComputedRef } from 'vue'
import { useRoute, useRouter } from 'vue-router'

/**
 * A value kept in the address, so it is still there after going back. Changing
 * it returns to the first page, because the old page number no longer fits.
 */
export function useSearchParam(name: string): WritableComputedRef<string> {
  const route = useRoute()
  const router = useRouter()
  const path = route.path
  return computed({
    get(previous?: string) {
      // The address changes just before this page is closed.
      if (route.path !== path) return previous ?? ''
      const text = route.query[name]
      return typeof text === 'string' ? text : ''
    },
    set(text) {
      if (route.path !== path) return
      void router.replace({
        query: { ...route.query, [name]: text || undefined, page: undefined },
      })
    },
  })
}
