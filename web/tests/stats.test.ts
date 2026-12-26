import { expect, test } from 'vitest'
import { lastMonths } from '../src/utils/stats'

test('months end with the current one and cross into the previous year', () => {
  const months = lastMonths(3, new Date(2026, 0, 31, 23, 30))
  expect(months).toEqual([new Date(2025, 10, 1), new Date(2025, 11, 1), new Date(2026, 0, 1)])
})
