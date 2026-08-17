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
  if (abs < 86_400_000) {
    return formatter.format(Math.round(diff / 3_600_000), 'hour')
  }
  if (abs < 604_800_000) {
    return formatter.format(Math.round(diff / 86_400_000), 'day')
  }
  return formatter.format(Math.round(diff / 604_800_000), 'week')
}

/** `progress` is 0 to 1, or null when unknown. */
export function formatProgress(progress: number | null): string {
  return progress === null ? 'Unknown' : `${Math.round(progress * 100)}%`
}

export function formatRating(rating: number): string {
  if (rating <= 0) return '—'
  return rating.toFixed(2)
}
