import { get, post } from './client'
import type { AuthResponse, User } from '../types'

export async function login(email: string, password: string): Promise<string> {
  const response = await post<AuthResponse>(
    '/auth',
    { email, password },
    { skip401Redirect: true },
  )
  return response.token
}

export function requestPasswordReset(email: string): Promise<void> {
  return post<void>('/forgot-password', { email })
}

export function resetPassword(token: string, password: string): Promise<void> {
  return post<void>('/reset-password', { reset_token: token, password })
}

export function changePassword(current: string, password: string): Promise<void> {
  return post<void>('/api/v1/password', {
    current_password: current,
    new_password: password,
  })
}

export async function fetchMe(signal?: AbortSignal): Promise<User> {
  return get<User>('/me', signal)
}
