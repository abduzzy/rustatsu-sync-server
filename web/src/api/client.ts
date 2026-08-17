const TOKEN_KEY = 'rustatsu_token'

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY)
}

export function setToken(token: string): void {
  localStorage.setItem(TOKEN_KEY, token)
}

export function clearToken(): void {
  localStorage.removeItem(TOKEN_KEY)
}

export class ApiError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

interface RequestOptions {
  /** Do not bounce to /login when the server answers 401 (e.g. bad credentials). */
  skip401Redirect?: boolean
}

async function send(
  path: string,
  init: RequestInit = {},
  options: RequestOptions = {},
): Promise<Response> {
  const token = getToken()
  const headers = new Headers(init.headers)
  if (init.body && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json')
  }
  if (token) {
    headers.set('Authorization', `Bearer ${token}`)
  }

  const response = await fetch(path, { ...init, headers })

  if (response.status === 401 && !options.skip401Redirect) {
    clearToken()
    window.location.assign('/login')
    throw new ApiError(401, 'Please sign in again')
  }

  if (!response.ok) {
    throw new ApiError(response.status, await response.text())
  }

  return response
}

async function request<T>(
  path: string,
  init: RequestInit = {},
  options: RequestOptions = {},
): Promise<T> {
  const response = await send(path, init, options)
  // Some successful answers, such as a password reset, have no body.
  const text = await response.text()
  return (text ? JSON.parse(text) : undefined) as T
}

export function getResponse(path: string): Promise<Response> {
  return send(path)
}

/** `signal` stops the download, for example when its page is closed. */
export function get<T>(path: string, signal?: AbortSignal): Promise<T> {
  return request<T>(path, { signal })
}

export function post<T>(
  path: string,
  body: unknown,
  options: RequestOptions = {},
): Promise<T> {
  return request<T>(
    path,
    { method: 'POST', body: JSON.stringify(body) },
    options,
  )
}

export function postFile<T>(path: string, file: File): Promise<T> {
  return request<T>(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/zip' },
    body: file,
  })
}

export function del(path: string): Promise<void> {
  return request<void>(path, { method: 'DELETE' })
}
