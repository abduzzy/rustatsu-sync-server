import { computed } from 'vue'
import { useRoute, type RouteLocationRaw } from 'vue-router'

/** The page number in the address. */
export function usePage() {
  const route = useRoute()
  const path = route.path
  const page = computed((previous?: number) => {
    // The address changes just before this page is closed.
    if (route.path !== path) return previous ?? 1
    const number = Number(route.query.page)
    return Number.isInteger(number) && number > 1 && number < 1e6 ? number : 1
  })
  const linkTo = (number: number): RouteLocationRaw => ({
    query: { ...route.query, page: number > 1 ? String(number) : undefined },
  })
  return { page, linkTo }
}
