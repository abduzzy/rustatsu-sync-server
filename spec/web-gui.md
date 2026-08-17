# Web GUI Spec

## Goal

Provide a web interface to browse and manage a user's saved history and favourites. The UI is a Vue 3 SPA built with Nuxt UI, and its static assets are embedded into the `rustatsu-sync` binary so a single binary serves both the API and the web app.

## Background

Rustatsu is a sync server for the Kotatsu manga reader. Today all data is exchanged via a JSON API consumed by the Kotatsu app:

- `POST /auth` — email + password → JWT (also creates the user on first login).
- `GET /me` — current user (requires Bearer token).
- `GET|POST /resource/history` — read/write the user's reading history.
- `GET|POST /resource/favourites` — read/write the user's favourites.
- `GET /manga/{id}` — manga detail (public).
- `GET /manga?offset=&limit=` — public manga list.

There is currently no web UI: `GET /` returns a plain `"Alive"` string. The server is distributed as a single static musl binary in a `distroless` container image, so embedding the frontend assets into the binary keeps the deployment model identical (no extra runtime files, no CORS configuration).

## Requirements

### Functional

1. **Authentication**: a login page (email + password). On success store the JWT and enter the app.
2. **History browsing**: paginated grid/list of the user's reading history, showing cover, title, source, last-read time, and reading progress. Items with `deleted_at != 0` must never appear. Pagination is **client-side** over the full list returned by the API (see Design decision 4).
3. **Favourites browsing**: favourites grouped by category (using the user's categories, honouring `show_in_lib`/`track` and sort/order), showing cover, title, pinned state, and per-category membership. Each category is paginated **client-side** (see Design decision 4).
4. **Manga detail**: a detail view per manga showing cover, title, alt title, author, rating, state, tags, source, and an external link to `public_url`. Reuse the manga object already present in history/favourites payloads; fall back to `GET /manga/{id}` when navigating directly.
5. **Remove from history**: remove an entry via the sync API (set `deleted_at`, bump `updated_at`).
6. **Remove from favourites**: remove a manga from a specific category (a manga can be in several categories; removal is per `(manga_id, category_id)`).
7. **Responsive layout** with the Nuxt UI design system, including a header/navbar, loading and empty states, and a dark/light theme toggle.

### Non-functional

1. **Single origin**: the SPA and the API share the same origin, so no CORS changes are required and the JWT travels in `Authorization` headers only.
2. **Embedded**: built SPA assets are compiled into the binary via `rust-embed`; the runtime container needs no additional files.
3. **Developer ergonomics**: `cargo build` and `cargo test` must work without Node/npm installed (a stub `index.html` is generated when the frontend has not been built).
4. **SPA routing**: client-side routes (e.g. `/history`, `/favourites`, `/manga/123`) must work on hard refresh via a server fallback that returns `index.html` for HTML navigation requests.
5. **Keep the public API unchanged**: no changes to existing routes, request/response shapes, or auth behaviour.
6. **Accessibility & performance**: reasonable a11y on interactive elements; assets served with correct content types and cache headers.

## Design decisions

### 1. Frontend stack: Vite + Vue 3 + Nuxt UI (component library only)

- Plain Vue 3 SPA (no Nuxt framework) with `vue-router` (history mode) and TypeScript.
- Nuxt UI v3 consumed through its Vite plugin (`@nuxt/ui/vite`) plus `@tailwindcss/vite`, which works with any Vue 3 + Vite project.
- Static output (`vite build`) so the app is just HTML/JS/CSS that can be embedded.

### 2. Embedding: `rust-embed`

- Add `rust-embed` to `crates/http-api`.
- `#[derive(RustEmbed)] #[folder = "$CARGO_MANIFEST_DIR/../../web/dist"]` in a new `src/webui.rs`.
- Handlers serve `index.html` at `/` and as a fallback for non-API GET requests that accept HTML; static assets (`assets/*`) are served from the embedded store with per-extension content types.
- `crates/http-api/build.rs` ensures `web/dist/index.html` exists (creating a stub when missing) so builds/tests succeed without the frontend built.

### 3. Routing / mount path

- The SPA is served at `/` (replaces the `"Alive"` home response).
- Existing API routes are untouched. The router fallback distinguishes HTML navigation from API traffic:
  - GET/HEAD request **and** `Accept: text/html` → return embedded `index.html` (SPA).
  - Everything else unmatched → existing `404` behaviour (keeps current API-404 tests green).

### 4. Data semantics: soft deletes, the sync API, and pagination

- **The sync endpoints do not support server-side pagination.** `GET /resource/history` and `GET /resource/favourites` take no `offset`/`limit` parameters and return the **entire** user resource in one response (unlike the public `GET /manga?offset=&limit=` list endpoint). The web GUI therefore implements **client-side pagination** over the full fetched list:
  - History: page through the fetched, filtered history array (e.g. `UPagination`, default page size ~24).
  - Favourites: paginate per category group.
  - The `timestamp` from the response remains the sync anchor.
- `GET /resource/history` and `GET /resource/favourites` return **all** rows including soft-deleted ones (`deleted_at != 0`). The frontend filters to `deleted_at === 0` before rendering and paginating.
- Removing an item is done by POSTing the **full** current resource with the target row's `deleted_at` (and for history, `updated_at`) set to a fresh epoch-millis timestamp:
  - `POST /resource/history` with `UserHistoryRequest` where the removed row has `deleted_at = now, updated_at = now` (the `updated_at` bump satisfies the `WHERE history.updated_at <= EXCLUDED.updated_at` guard in the upsert).
  - `POST /resource/favourites` with `UserFavouriteRequest` where the removed row has `deleted_at = now`. Removal is scoped to `(manga_id, category_id)`.
- After a successful POST, refetch the corresponding GET to refresh state.

### 5. Auth & session

- Login posts to `/auth`, stores the returned JWT in `localStorage`.
- A fetch client attaches `Authorization: Bearer <token>`; on `401` it clears the token and redirects to `/login`.
- Known tradeoff: no refresh-token mechanism exists in the API; a stored JWT may expire and require re-login. Documented, not solved here.

### 6. Dev workflow

- `npm --prefix web run dev` → Vite dev server proxying `/*` to `http://127.0.0.1:8000`, so API calls are same-origin from the SPA's perspective.
- Production: `npm --prefix web run build` → `cargo build --release` produces a single binary with the UI embedded.

## Frontend architecture

```
web/
  package.json
  index.html
  vite.config.ts                 # @vitejs/plugin-vue + @tailwindcss/vite + @nuxt/ui/vite; dev proxy to :8000
  tsconfig.json
  src/
    main.ts                      # createApp + router + Nuxt UI setup
    App.vue                      # navbar (UNavbar + user menu + theme toggle) + <RouterView>
    router.ts                    # /login, /history, /favourites, /manga/:id; auth guard
    style.css
    types/index.ts               # mirrors API DTOs (UserHistoryResponse, UserFavouriteResponse, ...)
    api/
      client.ts                  # fetch wrapper: baseUrl '', bearer token, 401 -> /login
      auth.ts                    # POST /auth
      history.ts                 # GET/POST /resource/history
      favourites.ts              # GET/POST /resource/favourites
      manga.ts                   # GET /manga/:id
    stores/
      auth.ts                    # token + user (localStorage persistence)
      history.ts                 # list state, fetch, remove (POST sync), client-side paging state
      favourites.ts              # categories + favourites state, fetch, remove (POST sync), per-category paging state
    utils/
      format.ts                  # relative time, percent display
    components/
      MangaCard.vue              # cover + title + badges + progress + remove menu
      MangaGrid.vue              # responsive grid of MangaCard
      HistoryCard.vue            # history-specific row (progress bar, last read)
      CategorySection.vue        # favourites grouped per category
      PaginationBar.vue          # UPagination wrapper (page size, page) over an in-memory slice
      AppNavBar.vue
      EmptyState.vue
    views/
      LoginView.vue              # UForm: email + password -> POST /auth
      HistoryView.vue            # search/filter + grid
      FavouritesView.vue         # grouped by category
      MangaDetailView.vue        # GET /manga/:id or store data
```

## Server changes

| File | Change |
|------|--------|
| `Cargo.toml` (workspace) | Add `rust-embed` to `[workspace.dependencies]` |
| `crates/http-api/Cargo.toml` | `rust-embed.workspace = true` |
| `crates/http-api/build.rs` | Create `web/dist/index.html` stub when `web/dist` is missing |
| `crates/http-api/src/webui.rs` | `RustEmbed` struct + `index`/`spa_fallback` handlers with content-type/cache headers |
| `crates/http-api/src/lib.rs` | Add `pub mod webui;` |
| `crates/http-api/src/routes.rs` | Replace `GET /` home handler with webui index; fallback serves SPA for HTML GETs, else 404 |
| `crates/http-api/src/controllers/home.rs` | Removed (or replaced by webui handler) |
| `crates/http-api/tests/controller/home.rs` | `/` now returns SPA HTML; keep 404-route tests |
| `crates/http-api/tests/controller/webui.rs` | New: SPA served at `/`, fallback for `/history`, assets resolve, API 404 preserved |
| `.gitignore` | Add `web/node_modules/`, `web/dist/` |
| `justfile` | Add `web-install`, `web-dev`, `web-build`, update `build` |
| `Containerfile` | Add `node` stage that builds `web/dist`; copy into Rust builder before `cargo build` |
| `README.md` | Document the web UI + dev/build workflow |

## Acceptance criteria

1. `cargo build` succeeds; `cargo test` passes (with DB env vars as in CI) without requiring the frontend to be built (stub `index.html` used).
2. With the frontend built (`npm --prefix web run build`), `GET /` returns the SPA HTML; `/assets/*` resolve with correct content types; `/history`, `/favourites`, `/manga/123` return the SPA shell on direct GET.
3. Unknown non-HTML/API GETs still return `404`.
4. Login against a running server stores a JWT and unlocks the protected pages.
5. History view shows live entries only (soft-deleted filtered out) with cover/title/progress/last-read, and paginates client-side (default page size ~24) with working page controls; removing an entry persists (a subsequent GET no longer surfaces it and the Kotatsu app sees it as deleted).
6. Favourites view groups by category, paginates each category client-side, and removing a manga from one category does not remove it from others.
7. Manga detail shows all listed fields and links to `public_url`.
8. `cargo fmt --check` and `cargo clippy -- -D warnings` pass.
9. Container image builds with the UI embedded; runtime stage remains `distroless/static` with no extra files.

## Risks

- **Nuxt UI v3 Vite setup**: the `@nuxt/ui/vite` plugin and component auto-import behaviour must be verified against the chosen versions; if it proves flaky, fall back to explicit Nuxt UI component imports.
- **No server-side pagination on the sync endpoints**: `GET /resource/history` / `GET /resource/favourites` return the full resource, so the GUI paginates client-side. Very large libraries would benefit from a future server-side pagination API change, but that is out of scope here and must not block the web GUI.
- **`rust-embed` folder path**: must resolve to `web/dist` from the crate manifest dir; the `build.rs` stub guarantees the folder exists so compilation never fails on a missing directory.
- **SPA fallback vs API 404**: gating on `Accept: text/html` preserves the existing API-404 contract; browsers navigating to unknown paths get the SPA, which can render its own not-found state.
- **Remove-while-stale**: a POST sync sends the full resource; a client with stale data could resurrect/keep rows. Mitigation: always refetch immediately before removing, and treat the POST as replace-not-merge.
- **JWT expiry**: no refresh flow exists; expired tokens force re-login (accepted tradeoff).
