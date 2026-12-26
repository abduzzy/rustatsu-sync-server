/** First day of each of the latest months, up to the current one. */
export function lastMonths(count: number, now = new Date()): Date[] {
  return Array.from(
    { length: count },
    (_, index) => new Date(now.getFullYear(), now.getMonth() - count + 1 + index, 1),
  )
}

export interface MonthCount {
  month: Date
  count: number
}
