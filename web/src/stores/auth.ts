import { computed, reactive } from 'vue'
import { clearToken, getToken, setToken } from '../api/client'
import { login as apiLogin } from '../api/auth'
import { clearCache } from './cache'

const state = reactive({
  token: getToken(),
})

const isAuthenticated = computed(() => Boolean(state.token))

export function useAuthStore() {
  async function login(email: string, password: string): Promise<void> {
    const token = await apiLogin(email, password)
    clearCache()
    state.token = token
    setToken(token)
  }

  function logout(): void {
    state.token = null
    clearToken()
  }

  return {
    state,
    isAuthenticated,
    login,
    logout,
  }
}
