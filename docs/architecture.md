# Architecture

## Overview

```mermaid
flowchart LR
  phone[Kotatsu-Redo app] -->|JSON over HTTP| http
  browser[Web app] -->|JSON over HTTP| http
  subgraph binary[rustatsu-sync binary]
    http[http-api crate: routes, DTOs, middleware]
    spa[Embedded web files]
    core[core crate: usecases, domain, adapters]
    http --> core
    http --> spa
  end
  core --> pg[(PostgreSQL)]
  core --> smtp[SMTP server, optional]
```

The server runs as one process. Rate-limit counters are in memory; everything else that
must survive a restart is in PostgreSQL.

## Crates

| Path | Package | Role |
|---|---|---|
| `crates/core` | `rustatsu-core` | Domain, usecases, database, security, mail, configuration |
| `crates/http-api` | `rustatsu-http-api` | Axum routes, middleware, JSON types, embedded web app |
| `web` | `rustatsu-web` | Vue 3, Nuxt UI and Pinia Colada single-page app |

`http-api` produces two programs: `rustatsu-sync` (the server) and `rustatsu-record`, a developer
tool that saves the app's sync requests to JSON files.

## Layers in `core`

| Module | Contains | May depend on |
|---|---|---|
| `domain` | Models and outbound ports such as `HistorySyncRepository`, `Mailer` | Nothing internal |
| `application` | Usecases and inbound ports such as `HistorySyncService` | `domain` |
| `infrastructure` | PostgreSQL, Argon2id, JWT, HMAC, SMTP, backup files | `domain` |
| `bootstrap` | Connects adapters to usecases | All of the above |

`infrastructure` is a private module, so the compiler stops `http-api` from using it.
Controllers call `Arc<dyn …Service>` traits held in `AppState`.

One exception: `http-api/src/error.rs` matches on `DomainError` to choose status codes,
so the HTTP crate does depend on that domain type.

## A sync request

1. CORS, request ID, tracing and compression layers run.
2. The rate limiter runs, then the JWT middleware loads the user.
3. The controller parses the JSON (up to 200 MB) and converts it to usecase input,
   removing duplicate manga and tags.
4. The usecase calls the sync repository, which writes everything in one transaction:
   manga, tags, manga–tag links, then categories and favourites (or history), then the
   user's sync time. Deadlocks and serialization failures are retried, up to 4 attempts.
5. The controller reads the user's full data back. It answers `204` if that matches the
   request and `200` with the full data otherwise. Text that was shortened to fit its
   column counts as matching. A `200` logs which fields differed and how often, never
   their values.

## Web app

`npm run build` writes `web/dist`, which `rust-embed` compiles into the binary. If it
hasn't been built, `build.rs` writes a placeholder page so Rust builds don't need Node.

- `/` and `/assets/*` serve web files.
- Unknown `GET` paths return the web app when the browser asks for HTML, otherwise `404`.
- `/manga` and `/manga/{id}` are shared: they return the web app for `Accept: text/html`
  and JSON for everything else.

The web app reads and removes through `/api/v1`, not the phone's sync endpoints. Its icons
are bundled; cover images are loaded from the sites that host them.

The login token is kept in the browser's `localStorage` and lasts 24 hours.

## Deployment

The `Containerfile` builds the web app, then a static musl binary, and copies it into a
`distroless` image for amd64 and arm64. Migrations are compiled into the binary and run
at startup unless `APPLICATION__RUN_MIGRATION=false`. See [operations.md](operations.md).

## Tests

- Unit tests sit beside the code in `core`.
- HTTP tests in `crates/http-api/tests` create a temporary PostgreSQL database per test.
- The sync tests in `core` need `DATABASE_URL`. Without it they are skipped locally and fail
  in CI.
- Web tests in `web/tests` open the real app in a simulated browser and replace only the server's
  answers. Run them with `just web-test`.
- `just web-demo` runs the web app against a made-up server in `web/demo`. Its answers use the web
  app's own types, so a changed API shows up when type-checking.
