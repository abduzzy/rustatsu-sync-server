import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { createApp, effectScope, type App as VueApp } from 'vue'
import { createPinia } from 'pinia'
import { PiniaColada } from '@pinia/colada'
import ui from '@nuxt/ui/vue-plugin'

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
  nsfw: false,
}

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
  routes['GET /api/v1/favourites'] = () => json({ categories: [], favourites: [] })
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

function library() {
  routes[HISTORY] = () => json({ history: [{ manga, updated_at: 1, progress: null }] })
  routes[FAVOURITES] = () => json({ categories: [], favourites: [] })
  routes['GET /me'] = () => json({ id: 1, email: 'a@example.com', nickname: null })
}

/** The list the history page uses. Rows aren't drawn here: nothing has a height. */
async function openHistory() {
  const router = await open('/history', 'abc')
  const { useHistoryStore } = await import('../src/stores/history')
  const history = app!.runWithContext(() => effectScope(true).run(useHistoryStore)!)
  await eventually(() => expect(history.entries.value).toHaveLength(1))
  return { router, history }
}

test('going back and forth loads each list once', async () => {
  library()
  const { router } = await openHistory()
  await router.push('/favourites')
  await see('No favourites yet.')
  await router.push('/history')
  await router.push('/favourites')
  await see('No favourites yet.')
  expect([count(HISTORY), count(FAVOURITES), count('GET /me')]).toEqual([1, 1, 1])
})

test('removing updates the loaded list, also when "already removed"', async () => {
  library()
  const { history } = await openHistory()
  const remove = `DELETE /api/v1/history/${manga.id}`

  routes[remove] = () => new Response('', { status: 500 })
  await expect(history.remove(history.entries.value[0])).rejects.toThrow()
  expect(history.entries.value).toHaveLength(1)

  routes[remove] = () => new Response('', { status: 404 })
  await history.remove(history.entries.value[0])
  expect(history.entries.value).toEqual([])
  expect(count(HISTORY)).toBe(1)
})

test('removing during a reload loads again instead of keeping the old list', async () => {
  library()
  const { history } = await openHistory()
  const imported = { ...manga, id: '2' }
  const { useQueryCache } = await import('@pinia/colada')
  const cache = app!.runWithContext(() => useQueryCache())

  let answers = 0
  routes[HISTORY] = () => {
    answers++
    return json({ history: [{ manga: imported, updated_at: 1, progress: null }] })
  }
  const { updateLoaded } = await import('../src/stores/cache')

  // No waiting between these two, so the reload is still running.
  void cache.invalidateQueries({ key: ['library'] })
  updateLoaded<unknown[]>(cache, ['library', 'history'], () => [])
  expect(history.entries.value).toEqual([])
  await eventually(() => expect(history.entries.value[0]?.manga.id).toBe('2'))
  expect(answers).toBe(2)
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
  const { router } = await openHistory()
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
  const { router } = await openHistory()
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
