import type { Plugin } from 'vite'
import { createLibrary } from './library.ts'

/** Answers the API inside the dev server, so no Rust server or database is needed. */
export function demoServer(): Plugin {
  return {
    name: 'rustatsu-demo',
    configureServer(server) {
      const { info } = server.config.logger
      const library = createLibrary((path) => {
        const base = server.resolvedUrls?.local[0] ?? 'http://localhost:5173/'
        info(`Password reset link: ${new URL(path, base).href}`)
      })

      server.middlewares.use(async (request, response, next) => {
        // The same address can be a page when a browser opens it.
        if (request.headers.accept?.includes('text/html')) return next()
        try {
          const chunks: Uint8Array[] = []
          if (request.method === 'POST') for await (const chunk of request) chunks.push(chunk)
          const body = await new Blob(chunks as BlobPart[]).text()
          const answer = library.answer(request.method ?? 'GET', request.url ?? '/', body)
          if (!answer) return next()
          response.writeHead(answer.status, answer.headers)
          response.end(typeof answer.body === 'string' || answer.body === undefined
            ? answer.body
            : JSON.stringify(answer.body))
        } catch (error) {
          next(error)
        }
      })

      // Vite binds its keys once it is listening; these join them.
      const bind = server.bindCLIShortcuts.bind(server)
      server.bindCLIShortcuts = (options) =>
        bind({
          ...options,
          customShortcuts: [
            {
              key: 's',
              description: 'sync the made-up phone',
              action: () => {
                info(library.syncPhone())
                server.ws.send({ type: 'full-reload' })
              },
            },
            {
              key: 'x',
              description: 'reset the made-up library',
              action: () => {
                library.reset()
                info('The library is back to the start.')
                server.ws.send({ type: 'full-reload' })
              },
            },
          ],
        })
      info('Demo with made-up manga. Sign in with any email and password. Nothing is saved.')
    },
  }
}
