import { ApiError } from '../api/client'

/** Treats "already removed", for example in another tab, as success. */
export async function removeOnce(remove: () => Promise<void>): Promise<void> {
  try {
    await remove()
  } catch (error) {
    if (!(error instanceof ApiError && error.status === 404)) throw error
  }
}
