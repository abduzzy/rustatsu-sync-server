import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'
import ui from '@nuxt/ui/vite'
import { demoServer } from './demo/plugin.ts'

// These addresses are a page when opened and an API call when posted to.
const postOnly = {
  target: 'http://127.0.0.1:8000',
  changeOrigin: true,
  bypass: (request: { method?: string; url?: string }) =>
    request.method === 'POST' ? undefined : request.url,
}

export default defineConfig(({ mode }) => ({
  plugins: [
    mode === 'demo' && demoServer(),
    vue(),
    ui({
      ui: {
        colors: { neutral: 'neutral' },
        input: { slots: { root: 'w-full' } },
      },
      // Bundle the icons, so browsers don't fetch them from an outside service.
      icon: { clientBundle: { scan: true } },
    }),
  ],
  resolve: {
    alias: {
      '@': '/src',
    },
  },
  server: {
    port: 5173,
    proxy: mode === 'demo' ? undefined : {
      // API calls are same-origin from the SPA's perspective; Vite serves the
      // SPA itself, so only the API route prefixes are forwarded to the server.
      '/auth': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
      '/forgot-password': postOnly,
      '/reset-password': postOnly,
      '/me': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
      '/api': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
      '/manga': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: false,
  },
  test: {
    environment: 'happy-dom',
    testTimeout: 30_000,
    include: ['tests/**/*.test.ts'],
  },
}))
