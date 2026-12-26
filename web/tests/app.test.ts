import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { createApp, type App as VueApp } from 'vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import ui from '@nuxt/ui/vue-plugin'
import { lastMonths } from '../src/utils/stats'

type Handler = (body: unknown, headers: Headers) => Response
let routes: Record<string, Handler>
let calls: { key: string; body: unknown; token: string | null }[]
let app: VueApp | undefined

const json = (body: unknown) => new Response(JSON.stringify(body))
const manga = {
  id: '9223372036854775807',
  title: 'Clockwork Fox',
  author: null,
  cover_url: '',
  source: 'SAMPLE',
  state: 'FINISHED',
  nsfw: false,
}

const noFavourites = { favourites: [], page: 1, page_size: 60, total: 0, manga_count: 0 }

/** Opens the real app at a path, with only the server replaced. */
async function open(path: string, token?: string) {
  localStorage.clear()
  if (token) localStorage.setItem('rustatsu_token', token)
  window.history.replaceState(null, '', path)
  vi.resetModules()
  const { default: router } = await import('../src/router')
  const { default: App } = await import('../src/App.vue')
  document.body.innerHTML = '<div id="app"></div>'
  app = createApp(App).use(createPinia()).use(PiniaColada).use(router).use(ui)
  app.mount('#app')
  await router.isReady()
  return router
}

// Generous, because a busy computer loads pages slowly.
const eventually = (check: () => void) => vi.waitFor(check, 10_000)

const see = (text: string) =>
  eventually(() => expect(document.body.textContent).toContain(text))

function type(name: string, value: string) {
  const input = document.querySelector<HTMLInputElement>(`input[name=${name}]`)!
  input.value = value
  input.dispatchEvent(new Event('input', { bubbles: true }))
}
const submit = () =>
  document
    .querySelector('form')!
    .dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }))

beforeEach(() => {
  routes = {}
  calls = []
  vi.stubGlobal('fetch', async (path: string, init: RequestInit = {}) => {
    const key = `${init.method ?? 'GET'} ${path}`
    const headers = new Headers(init.headers)
    const body = typeof init.body === 'string' ? JSON.parse(init.body) : init.body
    calls.push({ key, body, token: headers.get('Authorization') })
    return routes[key]?.(body, headers) ?? new Response('', { status: 404 })
  })
})
afterEach(() => {
  app?.unmount()
  app = undefined
  vi.unstubAllGlobals()
})

test('a visitor is asked to sign in, then lands on the page they wanted', async () => {
  routes['POST /auth'] = () => json({ token: 'abc' })
  routes['GET /api/v1/favourites'] = () => json(noFavourites)
  const router = await open('/favourites')
  await see('Sign in')
  type('email', 'a@example.com')
  type('password', 'password')
  submit()
  await eventually(() => expect(router.currentRoute.value.path).toBe('/favourites'))
  await eventually(() =>
    expect(calls).toContainEqual({
      key: 'GET /api/v1/favourites',
      body: undefined,
      token: 'Bearer abc',
    }),
  )
})

test('a wrong password shows what the server said', async () => {
  routes['POST /auth'] = () => new Response('Wrong email or password', { status: 401 })
  const router = await open('/login')
  await see('Forgot password?')
  type('email', 'a@example.com')
  type('password', 'password')
  submit()
  await see('Wrong email or password')
  expect(router.currentRoute.value.path).toBe('/login')
})

test('asking for a reset link', async () => {
  routes['POST /forgot-password'] = () => new Response(null, { status: 204 })
  await open('/forgot-password')
  await see('Send link')
  type('email', 'a@example.com')
  submit()
  await see('a reset link is on its way')
  expect(calls[0].body).toEqual({ email: 'a@example.com' })
})

test('choosing a new password', async () => {
  // The server answers 200 without a body.
  routes['POST /reset-password'] = () => new Response('')
  await open('/reset-password#the-token')
  await see('Change password')
  type('password', 'new password')
  type('repeated', 'other password')
  submit()
  await see('The two passwords are different.')
  expect(calls).toEqual([])

  type('repeated', 'new password')
  submit()
  await see('Your password was changed')
  expect(calls[0].body).toEqual({ reset_token: 'the-token', password: 'new password' })
})

test('an expired reset link', async () => {
  const message = 'The reset link is invalid or has expired'
  routes['POST /reset-password'] = () => new Response(message, { status: 404 })
  await open('/reset-password#old')
  await see('Change password')
  type('password', 'new password')
  type('repeated', 'new password')
  submit()
  await see(message)
})

test('a reset link without its token', async () => {
  await open('/reset-password')
  await see('This link is incomplete')
})

const count = (key: string) => calls.filter((call) => call.key === key).length
const HISTORY = 'GET /api/v1/history'
const FAVOURITES = 'GET /api/v1/favourites'

const historyPage = (rows: { id: string; title: string }[], page = 1, total = rows.length) => ({
  history: rows.map((row) => ({ manga: { ...manga, ...row }, updated_at: 1, progress: null, chapters: null })),
  page, page_size: 60, total,
})

function library() {
  routes[HISTORY] = () => json(historyPage([manga]))
  routes[FAVOURITES] = () => json(noFavourites)
  routes['GET /api/v1/categories'] = () => json({ categories: [] })
  routes['GET /me'] = () => json({ id: 1, email: 'a@example.com', nickname: null })
}

async function openHistory() {
  const router = await open('/history', 'abc')
  await see('Clockwork Fox')
  return router
}

const button = (text: string) =>
  [...document.querySelectorAll('button')].find((item) => item.textContent?.trim() === text)!

test('going back and forth loads each list once', async () => {
  library()
  const router = await openHistory()
  await router.push('/favourites')
  await see('No favourites yet.')
  await router.push('/history')
  await see('Clockwork Fox')
  await router.push('/favourites')
  await see('No favourites yet.')
  expect([count(HISTORY), count(FAVOURITES), count('GET /me')]).toEqual([1, 1, 1])
})

test('pages are links, and searching returns to the first one', async () => {
  library()
  routes[HISTORY] = () => json(historyPage([manga], 1, 130))
  routes[`${HISTORY}?page=3`] = () => json(historyPage([{ id: '3', title: 'Third page' }], 3, 130))
  routes[`${HISTORY}?q=owl+%26+fox`] = () => json(historyPage([{ id: '4', title: 'Owl & Fox' }]))
  const router = await openHistory()
  await see('1–60 of 130')
  document.querySelector<HTMLAnchorElement>('a[href="/history?page=3"]')!.click()
  await see('Third page')
  await see('121–130 of 130')

  const search = document.querySelector<HTMLInputElement>('input[type=search]')!
  search.value = 'owl & fox'
  search.dispatchEvent(new Event('input', { bubbles: true }))
  await see('Owl & Fox')
  expect(router.currentRoute.value.query).toEqual({ q: 'owl & fox' })
  // Never the new search with the old page, or the other way round.
  expect(calls.map((call) => call.key).filter((key) => key.startsWith(HISTORY))).toEqual([
    HISTORY, `${HISTORY}?page=3`, `${HISTORY}?q=owl+%26+fox`,
  ])
})

test('removing loads the page again, also when "already removed"', async () => {
  library()
  await openHistory()
  const remove = `DELETE /api/v1/history/${manga.id}`
  routes[remove] = () => new Response('Server trouble', { status: 500 })
  document.querySelector<HTMLElement>('[aria-label^="Remove Clockwork"]')!.click()
  await see('Remove manga?')
  button('Remove').click()
  await see('Server trouble')
  expect(count(HISTORY)).toBe(1)

  routes[remove] = () => new Response('', { status: 404 })
  routes[HISTORY] = () => json(historyPage([]))
  button('Remove').click()
  await see('No history yet.')
  expect(count(HISTORY)).toBe(2)
})

test('a list that was loading during a change is loaded again', async () => {
  library()
  await openHistory()
  const { useQueryCache } = await import('@pinia/colada')
  const { reloadLibrary } = await import('../src/stores/cache')
  const cache = app!.runWithContext(() => useQueryCache())
  let answers = 0
  routes[HISTORY] = () =>
    json(historyPage([{ id: '2', title: answers++ === 0 ? 'Before' : 'After' }]))
  // No waiting between these two, so the first is still running.
  void cache.invalidateQueries({ key: ['library'] })
  await reloadLibrary(cache)
  await see('After')
  expect(answers).toBe(2)
})

test('favourites are grouped by category', async () => {
  library()
  const category = { track: true, show_in_lib: true, covers: [] }
  routes['GET /api/v1/categories'] = () =>
    json({ categories: [
      { ...category, id: '1', title: 'Reading', count: 61 },
      { ...category, id: '2', title: 'Later', count: 1 },
    ] })
  const favourite = (id: string, category_id: string) => ({
    manga: { ...manga, id, title: `Manga ${id}` }, category_id, pinned: false,
  })
  routes[FAVOURITES] = () =>
    json({ favourites: [favourite('1', '1'), favourite('1', '2')], page: 1, page_size: 60, total: 62, manga_count: 61 })
  routes[`${FAVOURITES}?category=2`] = () =>
    json({ favourites: [favourite('5', '2')], page: 1, page_size: 60, total: 1, manga_count: 1 })
  // This category was deleted, so all are shown.
  const router = await open('/favourites?category=9', 'abc')
  await see('61 manga')
  await eventually(() =>
    expect([...document.querySelectorAll('h2')].map((item) => item.textContent?.trim())).toEqual([
      'Reading 61', 'Later 1',
    ]),
  )
  button('Later').click()
  await see('Manga 5')
  expect(router.currentRoute.value.query.category).toBe('2')
})

test('hiding 18+ manga applies everywhere and is remembered', async () => {
  library()
  routes[`${HISTORY}?nsfw=false`] = () => json(historyPage([{ id: '2', title: 'For everyone' }]))
  const router = await openHistory()
  await router.push('/settings')
  await see('Show 18+ manga')
  document.querySelector<HTMLElement>('[role=switch]')!.click()
  await eventually(() => expect(localStorage.getItem('rustatsu_show_nsfw')).toBe('false'))
  await router.push('/history')
  await see('For everyone')
  routes[`${FAVOURITES}?nsfw=false`] = () => json(noFavourites)
  await router.push('/favourites')
  // Not "No favourites yet", which would look like lost data.
  await see('18+ manga are hidden')
  expect(count(`${FAVOURITES}?nsfw=false`)).toBe(1)
  expect(count('GET /api/v1/categories?nsfw=false')).toBe(1)
})

test('stats show when history and favourites were last synced', async () => {
  library()
  const months = lastMonths(24).map((month) => month.getTime())
  const query = new URLSearchParams({ months: months.join(',') })
  routes[`GET /api/v1/stats?${query}`] = () =>
    json({
      favourite_manga: 7,
      unread_favourites: 2,
      history_synced_at: Date.now() - 2 * 3_600_000,
      favourites_synced_at: null,
      status: { finished: 3, reading: 0, opened: 0, unknown: 0 },
      months: months.map(() => 0),
      sources: [],
      authors: [],
      tags: [{ name: 'Drama', count: 3 }],
    })
  await open('/stats', 'abc')
  await see('never synced')
  const items = [...document.querySelectorAll('dl > div')].map((item) => [
    item.querySelector('dt')!.textContent,
    ...[...item.querySelectorAll('dd')].map((value) => value.textContent),
  ])
  expect(items).toEqual([
    ['manga in history', '3', 'synced 2 hours ago'],
    ['favourite manga', '7', 'never synced'],
    ['favourites not started', '2', 'Show them'],
  ])

  routes[`${HISTORY}?tag=Drama`] = () => json(historyPage([{ id: '8', title: 'A tagged one' }]))
  document.querySelector<HTMLAnchorElement>('a[href="/history?tag=Drama"]')!.click()
  await see('A tagged one')
  await see('Tag: Drama')
})

test('a manga page shows what the reader did with it', async () => {
  library()
  routes['GET /manga/8'] = () =>
    json({ ...manga, alt_title: null, public_url: '', rating: -1, tags: [] })
  routes['GET /api/v1/manga/8'] = () =>
    json({
      history: { first_read_at: 1, last_read_at: Date.now() - 3 * 3_600_000, progress: 0.42, chapters: 120 },
      categories: [{ id: '2', title: 'Later' }],
    })
  await open('/manga/8', 'abc')
  await see('42% of 120 chapters')
  await see('3 hours ago')
  // The manga is complete; the reader isn't.
  await see('Completed')
  expect(document.querySelector('a[href="/favourites?category=2"]')?.textContent).toBe('Later')
})

test('favourites that are not started', async () => {
  library()
  routes['GET /api/v1/categories'] = () =>
    json({ categories: [{ id: '1', title: 'Reading', track: true, show_in_lib: true, count: 2, covers: [] }] })
  routes[`${FAVOURITES}?unread=true`] = () =>
    json({ ...noFavourites, total: 1, manga_count: 1, favourites: [{ manga, category_id: '1', pinned: false }] })
  await open('/favourites', 'abc')
  await see('Not started')
  button('Not started').click()
  await see('Clockwork Fox')
  expect(window.location.search).toBe('?unread=1')
})

test.each([
  ['/settings', 'Change password', 'abc'],
  ['/login', 'Sign in', undefined],
])('the GitHub button on %s opens the repository in a new tab', async (path, text, token) => {
  library()
  await open(path, token)
  await see(text)
  const link = document.querySelector<HTMLAnchorElement>('a[aria-label*=GitHub]')!
  expect(link.href).toBe('https://github.com/abduzzy/rustatsu-sync-server')
  expect(link.target).toBe('_blank')
  expect(link.rel).toContain('noopener')
})

test('changing the password', async () => {
  library()
  const router = await open('/settings', 'abc')
  await see('Change password')
  type('current', 'wrong')
  type('password', 'new password')
  type('repeated', 'other password')
  submit()
  await see('The two passwords are different.')
  expect(count('POST /api/v1/password')).toBe(0)

  const message = 'The current password is wrong'
  routes['POST /api/v1/password'] = () => new Response(message, { status: 400 })
  type('repeated', 'new password')
  submit()
  await see(message)
  expect(router.currentRoute.value.path).toBe('/settings')

  routes['POST /api/v1/password'] = () => new Response(null, { status: 204 })
  type('current', 'old password')
  submit()
  await see('Your password was changed')
  expect(calls.at(-1)?.body).toEqual({
    current_password: 'old password', new_password: 'new password',
  })
})

test('an import makes the lists load again', async () => {
  library()
  const counts = { added: 1, updated: 0, restored: 0, unchanged: 0 }
  const result = {
    created_at: null, history: counts, categories: counts, favourites: counts,
    favourites_without_category: 0, skipped_sections: [],
  }
  routes['POST /api/v1/backup/preview'] = () => json(result)
  routes['POST /api/v1/backup/import'] = () => json(result)
  const router = await openHistory()
  await router.push('/backup')
  await see('Choose backup')
  const input = document.querySelector<HTMLInputElement>('input[type=file]')!
  Object.defineProperty(input, 'files', { value: [new File(['x'], 'a.bk.zip')] })
  input.dispatchEvent(new Event('change'))
  await see('Cancel')
  ;[...document.querySelectorAll('button')]
    .find((button) => button.textContent?.trim() === 'Import')!
    .click()
  await see('Backup imported')
  await router.push('/history')
  await eventually(() => expect(count(HISTORY)).toBe(2))
})

test('the next person to sign in does not get the previous library', async () => {
  library()
  routes['POST /auth'] = () => json({ token: 'other' })
  const router = await openHistory()
  const { useAuthStore } = await import('../src/stores/auth')
  useAuthStore().logout()
  await router.push('/login')
  await see('Forgot password?')
  type('email', 'b@example.com')
  type('password', 'password')
  submit()
  await eventually(() => expect(router.currentRoute.value.path).toBe('/history'))
  await eventually(() =>
    expect(calls.filter((call) => call.key === HISTORY).map((call) => call.token)).toEqual([
      'Bearer abc',
      'Bearer other',
    ]),
  )
  expect(count('GET /me')).toBe(2)
})
