import { useLocalStorage } from '@vueuse/core'

/** Kept in this browser only, so a shared computer can differ from a private one. */
export const showNsfw = useLocalStorage('rustatsu_show_nsfw', true)
