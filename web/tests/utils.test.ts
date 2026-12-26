import { expect, test } from 'vitest'
import { formatName, formatPeriod, formatRating } from '../src/utils/format'

test('history periods follow the calendar', () => {
  const now = new Date(2026, 2, 10, 0, 30)
  const period = (...date: [number, number, number, number]) =>
    formatPeriod(new Date(...date).getTime(), now)
  expect(period(2026, 2, 10, 0)).toBe('Today')
  // Less than an hour ago, but on the day before.
  expect(period(2026, 2, 9, 23)).toBe('Yesterday')
  expect(period(2026, 2, 8, 23)).toBe('Last 7 days')
  expect(period(2026, 2, 3, 0)).toBe('Last 7 days')
  expect(period(2026, 2, 2, 23)).toContain('2026')
  expect(period(2025, 2, 9, 12)).toContain('2025')
})

test('ratings and names are readable', () => {
  expect(formatRating(0.86)).toBe('4.3 / 5')
  expect(formatRating(-1)).toBeNull()
  expect(formatName('MANGA_READER')).toBe('Manga Reader')
  expect(formatName('')).toBe('')
})
