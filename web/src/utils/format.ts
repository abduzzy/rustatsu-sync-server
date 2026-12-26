const DAY = 86_400_000

export function formatRelativeTime(timestamp: number): string {
  const diff = timestamp - Date.now()
  const formatter = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' })
  const abs = Math.abs(diff)
  if (abs < 60_000) {
    return formatter.format(Math.round(diff / 1_000), 'second')
  }
  if (abs < 3_600_000) {
    return formatter.format(Math.round(diff / 60_000), 'minute')
  }
  if (abs < DAY) {
    return formatter.format(Math.round(diff / 3_600_000), 'hour')
  }
  if (abs < 7 * DAY) {
    return formatter.format(Math.round(diff / DAY), 'day')
  }
  return new Date(timestamp).toLocaleDateString(undefined, {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  })
}

/** Heading for a part of the history, such as "Yesterday" or "March 2025". */
export function formatPeriod(timestamp: number, now = new Date()): string {
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate())
  // By calendar day, because days are not always 24 hours long.
  const daysAgo = (days: number) =>
    new Date(today.getFullYear(), today.getMonth(), today.getDate() - days).getTime()
  if (timestamp >= today.getTime()) return 'Today'
  if (timestamp >= daysAgo(1)) return 'Yesterday'
  if (timestamp >= daysAgo(7)) return 'Last 7 days'
  return new Date(timestamp).toLocaleDateString(undefined, {
    month: 'long',
    year: 'numeric',
  })
}

/** `rating` is 0 to 1, or negative when unknown. */
export function formatRating(rating: number): string | null {
  return rating > 0 ? `${(rating * 5).toFixed(1)} / 5` : null
}

/** Such as "42% of 120 chapters". Matches how the stats round. */
export function formatProgress(progress: number | null, chapters: number | null): string {
  const total = chapters && `${chapters.toLocaleString()} ${chapters === 1 ? 'chapter' : 'chapters'}`
  if (progress === null) return total ? `Progress unknown · ${total}` : 'Progress unknown'
  const percent = Math.round(progress * 100)
  if (percent >= 100) return total ? `Finished · ${total}` : 'Finished'
  return total ? `${percent}% of ${total}` : `${percent}%`
}

/** Whether the manga itself still gets chapters, not how far it was read. */
export function formatState(state: string): string {
  return state === 'FINISHED' ? 'Completed' : formatName(state)
}

/** Turns names like `MANGA_READER` into `Manga Reader`. */
export function formatName(name: string): string {
  return name
    .toLowerCase()
    .split('_')
    .filter(Boolean)
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join(' ')
}
