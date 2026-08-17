# Rustatsu Sync — Hexagonal Rewrite Plan

Status: ready to execute
Decisions locked:
- **Literal rewrite** — write all code fresh; do not copy files wholesale. Use the existing crates (`crates/core/*`, `crates/web-api/*`, `crates/shared/*`) as the *behavioral reference*.
- **Preserve the HTTP API contract byte-identical** for the existing mobile client (paths, methods, request/response JSON, status codes, auth flows).
- **Two crates**: a single `crates/core` crate (hexagon core + driven adapters + config + bootstrap) and a separate `crates/http-api` crate (driving adapter, axum).
- **Fold in fixes**: C1, C2, C3, H1, H2, H3, H4, H5, M1 (UnitOfWork), M8 (from CODE_REVIEW.md).

---

## 1. Target architecture

```
Cargo.toml                    workspace members = ["crates/core", "crates/http-api"]
migrations/                   unchanged (sqlx! path from core = ../../migrations)
configuration/               single config.yaml + env overrides
.sqlx/                        offline cache — MUST be regenerated (see §8)

crates/core          package "rustatsu-core"   (lib)
  src/lib.rs                 // re-export: config, bootstrap, application, domain(models only)
  src/config.rs              // Config + Figment loading + secret guard (C1) + config-dir env (M8)
  src/bootstrap.rs           // composition root: Config -> App (runs migrations, wires adapters)
  src/domain/                // HEXAGON INNER — entities + PORT traits + errors. Depends on nothing internal.
    error.rs
    transaction.rs           // atomic-sync port (M1) — see §4.4
    manga/{mod.rs, model.rs, port.rs}
    user/{mod.rs, model.rs, port.rs}
    tag/{mod.rs, model.rs, port.rs}
    category/{mod.rs, model.rs, port.rs}
    favourite/{mod.rs, model.rs, port.rs}
    history/{mod.rs, model.rs, port.rs}
    manga_tag/{mod.rs, model.rs, port.rs}
    security/{mod.rs, model.rs, port.rs}        // AuthToken, PasswordManager, TokenGenerator, TokenHasher
    notification/{mod.rs, model.rs, port.rs}    // Mailer
  src/application/           // HEXAGON INNER — inbound port traits + usecase impls + DTOs + ApplicationError
    error.rs
    manga/{mod.rs, model.rs, port.rs, list_manga.rs, get_manga_by_id.rs}
    user/{mod.rs, model.rs, port.rs, login_or_create_user.rs, get_user_by_auth_token.rs,
         check_user_by_id.rs, request_reset_password.rs, reset_user_password.rs, mail.rs}
    favourite/{mod.rs, model.rs, port.rs, insert_user_favourite_resource.rs, get_user_favourite_resource.rs}
    history/{mod.rs, model.rs, port.rs, insert_user_history_resource.rs, get_user_history_resource.rs}
  src/infrastructure/        // PRIVATE mod (`mod`, not `pub mod`) — driven adapters, reachable ONLY by bootstrap
    postgres/{manga.rs, user.rs, tag.rs, category.rs, favourite.rs, history.rs, manga_tag.rs, sync.rs}
    security/{argon_password_manager.rs, jwt_auth_token.rs, hmac_sha256_token_hasher.rs,
              secure_random_token_generator.rs}
    mail/log.rs
  src/infrastructure/mod.rs

crates/http-api      package "rustatsu-http-api" (lib + bin "rustatsu-sync")
  src/main.rs  src/lib.rs
  src/state.rs             // AppState { services: Arc<dyn InboundPort>..., config } — built via core bootstrap
  src/dto/request.rs       // HTTP request DTOs + -> application-input mappers (was shared/model/request.rs)
  src/dto/response.rs      // HTTP response DTOs + application-output -> response mappers (was shared/model/response.rs)
  src/dto/mod.rs
  src/controllers/{mod.rs, auth.rs, manga.rs, me.rs, home.rs,
                   forgot_password.rs, reset_password.rs, deep_link.rs}
  src/controllers/resources/{mod.rs, favourites.rs, history.rs}
  src/middlewares/{mod.rs, jwt_auth.rs}
  src/routes.rs  src/error.rs  src/telemetry.rs  src/model.rs
  tests/                     // ported integration tests (see §6)
```

### Dependency rules (compile-time enforceable)

- `rustatsu-core::domain` → depends on nothing internal. Uses only `anyhow`, `async-trait`, `thiserror`.
- `rustatsu-core::application` → depends only on `domain` (+ `chrono`, `secrecy`, `thiserror`, `tracing`).
- `rustatsu-core::infrastructure` → depends only on `domain` (+ sqlx/argon2/jwt/hmac/base64/rand/etc). It is a **private** module; only `bootstrap` (same crate) may construct it.
- `rustatsu-core::bootstrap` → imports `domain`, `application`, `infrastructure`; exposes `App` (plain struct of `Arc<dyn InboundPort>` + `Config`).
- `rustatsu-http-api` → depends **only** on `rustatsu-core::{config, bootstrap, application}`. It must NOT import `domain` (except transitively via application types) and CANNOT import `infrastructure` (private).
- `crates/shared` → **deleted**.

### Compiler-enforced boundary

Because `infrastructure` is `mod` (private) in `rustatsu-core`, the HTTP crate literally cannot reach adapters. The only public surface of core is:
`pub mod config; pub mod bootstrap; pub mod application; pub mod domain;` (+ `pub use` conveniences). `infrastructure` stays `mod` inside the crate.

### Naming

- `core` as a package name would shadow std's `::core` in dependent crates — use **`rustatsu-core`**.
- HTTP crate: **`rustatsu-http-api`**, binary name **`rustatsu-sync`** (preserves the running binary name / container wiring).
- Inside `rustatsu-core`, module paths are `domain::`, `application::`, `infrastructure::`.

---

## 2. Ports inventory

### Outbound ports (in `domain/`, implemented by `infrastructure/`)

| Port (trait) | Location | Methods |
|---|---|---|
| `MangaRepository` | `domain/manga/port.rs` | `insert(Vec<Manga>)`, `get_by_id(i64)`, `list_by_ids(&[i64])`, `list_with_pagination(MangaPagination)` |
| `TagRepository` | `domain/tag/port.rs` | `insert(Vec<Tag>)`, `list_by_manga_ids(&[i64]) -> Vec<(i64, Tag)>` |
| `CategoryRepository` | `domain/category/port.rs` | `insert(Vec<Category>)`, `list_by_user_id(i64)` |
| `FavouriteRepository` | `domain/favourite/port.rs` | `list_by_user_id(i64)` (reads) |
| `HistoryRepository` | `domain/history/port.rs` | `list_by_user_id(i64)` (reads) |
| `MangaTagRepository` | `domain/manga_tag/port.rs` | `insert(Vec<MangaTag>)` |
| `UserRepository` | `domain/user/port.rs` | `get_by_email`, `get_by_id`, `create(UserCreate)`, `update_favourite_sync_time`, `update_history_sync_time`, `update_password_reset_token`, `update_user_password`, **`get_by_password_reset_token_hash(&str)` (H4)** |
| `AuthToken` | `domain/security/port.rs` | `encode(&AuthTokenClaim)`, `decode(&str)` |
| `PasswordManager` | `domain/security/port.rs` | `hash_password`, `verify` |
| `TokenGenerator` | `domain/security/port.rs` | `generate(usize) -> String` |
| `TokenHasher` | `domain/security/port.rs` | `hash`, `verify` |
| `Mailer` | `domain/notification/port.rs` | `send(MailEnvelope)` |
| `FavouriteSyncRepository` | `domain/favourite/port.rs` (M1) | `sync_all(user_id, FavouriteSyncData)` — ONE transaction |
| `HistorySyncRepository` | `domain/history/port.rs` (M1) | `sync_all(user_id, HistorySyncData)` — ONE transaction |

The old `UserRepository::list_by_active_password_reset_token` is **removed** (replaced by hash lookup, H4).

### Inbound ports (in `application/`, implemented by usecase structs, consumed by http-api)

| Port (trait) | Location | Methods |
|---|---|---|
| `MangaQueryService` | `application/manga/port.rs` | `list(ListMangaQuery)`, `get_by_id(i64) -> Option<MangaResourceOutput>` |
| `AuthService` | `application/user/port.rs` | `login_or_create(UserInput) -> (UserDto, String)`, `get_user_by_token(&str) -> Option<UserDto>` |
| `UserQueryService` | `application/user/port.rs` | `check_user_by_id(i64) -> Option<UserDto>` |
| `PasswordResetService` | `application/user/port.rs` | `request_reset(&str email, &str base_url) -> Option<String>`, `reset(UserResetPasswordInput)` |
| `FavouriteSyncService` | `application/favourite/port.rs` | `get(user_id) -> FavouriteResourceOutput`, `insert(user_id, FavouriteResourceInput)` |
| `HistorySyncService` | `application/history/port.rs` | `get(user_id) -> HistoryResourceOutput`, `insert(user_id, HistoryResourceInput)` |

Each usecase struct keeps its current `Arc<dyn Port>` fields and adds `#[async_trait] impl InboundPort for Usecase`. Controllers and `AppState` use `Arc<dyn InboundPort>` only.

---

## 3. Domain models (rewrite as-is; fields identical)

From `crates/core/domain/src/...` — same structs/fields/types:
- `Manga { id:i64, title:String, alt_title:Option<String>, url:String, public_url:String, rating:f32, content_rating:Option<String>, nsfw:bool, cover_url:String, large_cover_url:Option<String>, state:Option<String>, author:Option<String>, source:String }`
- `MangaPagination { limit:i64, offset:i64 }`
- `Tag { id, title, key, source, pinned:bool }`
- `Category { id, created_at:i64, sort_key:i32, title, order, user_id, track:bool, show_in_lib:bool, deleted_at:i64 }`
- `Favourite { manga_id, category_id, user_id, sort_key:i32, created_at:i64, deleted_at:i64, pinned:bool }`
- `History { manga_id, created_at:i64, updated_at:i64, chapter_id:i64, page:i16, scroll:f32, percent:f32, chapters:i32, deleted_at:i64, user_id }`
- `MangaTag { manga_id, tag_id }`
- `User { id, email, password, nickname, favourites_sync_timestamp:Option<i64>, history_sync_timestamp:Option<i64>, password_reset_token_hash:Option<String>, password_reset_token_expires_at:Option<i64> }` + `UserCreate`, `UserUpdateSyncTime`, `UserPasswordReset`, `UserUpdatePassword`
- `AuthTokenClaim { user_id:i64 }`
- `MailEnvelope { to, subject, body }`

New domain structs (M1): `FavouriteSyncData { manga:Vec<Manga>, tags:Vec<Tag>, manga_tags:Vec<MangaTag>, categories:Vec<Category>, favourites:Vec<Favourite>, sync_time:i64 }`, `HistorySyncData { manga:Vec<Manga>, tags:Vec<Tag>, manga_tags:Vec<MangaTag>, history:Vec<History>, sync_time:i64 }`.

`DomainError` — same variants: `DatabaseError(anyhow)`, `PasswordManagerError(anyhow)`, `PasswordNotMatch`, `HashTokenError(anyhow)`, `AuthTokenError(anyhow)`.

---

## 4. Behavioral contracts to reproduce exactly

### 4.1 Endpoints (from `crates/web-api/src/routes.rs` + controllers)

| Method/Path | Auth | Request | Response | Notes |
|---|---|---|---|---|
| `GET /` | no | – | `"Alive"` (text) | |
| `POST /auth` | no | `{email, password}` | `{token}` | login-or-create |
| `GET /manga?limit=&offset=` | no | query, `limit/offset` via `deserialize_option_number_from_string`, `min=0` validate | `Vec<MangaResponse>` | default limit 20, offset 0 |
| `GET /manga/{id}` | no | path id | `MangaResponse` | 404 if missing |
| `GET /me` | yes | – | `{id, email, nickname}` | via `Extension<Arc<User>>` |
| `GET /resource/favourites` | yes | – | `UserFavouriteResponse` | |
| `POST /resource/favourites` | yes | `UserFavouriteRequest` (body limit 50MB) | `UserFavouriteResponse` | insert then re-fetch |
| `GET /resource/history` | yes | – | `UserHistoryResponse` | |
| `POST /resource/history` | yes | `UserHistoryRequest` (body limit 50MB) | `UserHistoryResponse` | insert then re-fetch |
| `POST /forgot-password` | no | `{email}` | 204 | validation errors → 400 |
| `POST /reset-password` | no | `{reset_token, password}` | 200 | validation errors → 400/422 |
| `GET /deeplink/reset-password?token=` | no | query token | HTML redirect page | builds `kotatsu://` deep link |

Router layers to reproduce: CORS (allowed origins from config, `GET`/`POST` methods, `CONTENT_TYPE`/`AUTHORIZATION` headers), request-id header `x-request-id` + trace layer + propagation, `CompressionLayer`, `DefaultBodyLimit::max(52_428_800)` on both resource write routes, 404 fallback. JWT auth middleware wraps `/me`, `/resource/favourites`, `/resource/history`.

### 4.2 HTTP DTO shapes (contract-identical)

Port `shared/model/request.rs` and `shared/model/response.rs` into `http-api/dto/` with **identical field names/types/serde attrs**. Keep `From<UserFavouriteRequest> for FavouriteResourceInput`, `From<UserHistoryRequest> for HistoryResourceInput`, `From<FavouriteResourceOutput> for UserFavouriteResponse`, `From<HistoryResourceOutput> for UserHistoryResponse`, `From<MangaResourceOutput> for MangaResponse`, `list_manga_resource_to_list_manga_response`. Preserve the `nsfw`/`content_rating` derivation semantics exactly as today (request: derive `content_rating` from `nsfw`; response: derive `nsfw` from `content_rating == "ADULT"`; favourite response passes `nsfw` through directly).

`http-api/model.rs`: `User { id, email, nickname }` with `From<UserDto>`.

### 4.3 Usecase semantics (reference: `crates/core/application/src/**/usecase/*.rs`)

- **login_or_create_user**: get by email → if exists `password_manager.verify`; else if `!allow_to_register` return `RegisterIsForbidden`, else `hash_password` + `create`. Always `auth_token.encode(&AuthTokenClaim{ user_id })` → `(UserDto, token)`.
- **get_user_by_auth_token**: `decode(token)` → `get_by_id(claim.user_id)` → `Option<UserDto>`.
- **check_user_by_id**: `get_by_id` → `Option<UserDto>`.
- **request_reset_password**: get by email; if missing return `Ok(None)`. Rate-limit: if `password_reset_token_hash.is_some() && expires_at > now` return `Ok(None)` (no new token). Else generate 32-byte token (`URL_SAFE_NO_PAD` base64), expiry = `now + 15 min` (seconds), HMAC-hash token, `update_password_reset_token`, send `ForgotPasswordMail` envelope (`{base_url}/deeplink/reset-password?token={token}`, subject `"Reset Your Password"`, same HTML body) → return `Ok(Some(token))`.
- **reset_user_password (H4 REWRITE)**: `token_hasher.hash(token.trim())` → `get_by_password_reset_token_hash(hash)` → if none **or** `expires_at <= now` → `ApplicationError::ResourceNotFound("user is missing")`. Then `hash_password(password.trim())` → `update_user_password` (clears token fields).
- **get_manga_by_id / list_manga**: as today, including the empty-manga early-return and the `(manga_id, TagDto)` join collection.
- **get_user_favourite_resource**: user lookup (missing → `ResourceNotFound`), favourites + categories lists; empty-favourites early return; `sync_time` = `user.favourites_sync_timestamp.unwrap_or(Utc::now().timestamp_millis())`.
- **get_user_history_resource (H1 FIX)**: identical, but **both** branches use `user.history_sync_timestamp` (today's empty branch wrongly uses `favourites_sync_timestamp`).
- **insert_user_favourite_resource (M1 REWRITE)**: map `FavouriteDto→Favourite` via `to_favourite(user_id)`, `CategoryDto→Category` via `to_category(user_id)`, rest via `From`; then call `favourite_sync_repository.sync_all(user_id, FavouriteSyncData{...})` — a single atomic transaction.
- **insert_user_history_resource (M1 REWRITE)**: same pattern with `history_sync_repository.sync_all`.

### 4.4 M1 — atomic sync (UnitOfWork realization)

Generic tx-bound `dyn` repositories hit sqlx lifetime walls in Rust. Instead: the domain defines coarse-grained atomic-sync ports (`FavouriteSyncRepository::sync_all`, `HistorySyncRepository::sync_all`). The Postgres adapter runs one `BEGIN` … `COMMIT` across all five writes (manga → tags → manga_tags → categories → favourites/history → user sync-timestamp), rolling back on any error. Upsert semantics and chunk sizes per table stay exactly as today:

| Table | Conflict key | Chunk | Action |
|---|---|---|---|
| mangas | `(id)` | 300 | `DO UPDATE` all columns |
| tags | `(id)` | 300 | `DO UPDATE` all columns |
| manga_tags | `(manga_id, tag_id)` | 1000 | `DO NOTHING` |
| categories | `(id, user_id)` | 300 | `DO UPDATE` all columns |
| favourites | `(manga_id, user_id, category_id)` | 300 | `DO UPDATE` all columns |
| history | `(manga_id, user_id)` | 300 | `DO UPDATE` all columns |
| users | pk | – | `UPDATE ... SET <sync timestamp>` (only when favourites/history non-empty) |

`MangaDto → Manga` keeps the 1020/120-char truncation behavior (`title/alt_title/url/public_url/cover_url/large_cover_url` → 1020; `author/source` → 120).

### 4.5 Error mapping (reference `crates/web-api/src/error.rs`)

`http-api/error.rs` must depend on **`rustatsu_core::application::Error` only** (no domain imports). Enrich `ApplicationError` in `application/error.rs`:

```rust
pub enum ApplicationError {
    #[error("domain error: {0}")] DomainError(#[from] DomainError),   // internal
    #[error("register is forbidden")] RegisterIsForbidden,             // -> 401
    #[error("resource is missing: {0}")] ResourceNotFound(String),     // -> 404
    #[error("unauthorized")] Unauthorized,                             // -> 401
}
```

Map in the application layer: `PasswordNotMatch` → `ApplicationError::Unauthorized` (via `?` from `password_manager.verify`). Token decode failure surfaces as `DomainError::AuthTokenError` → adapter maps `DomainError` (as the `#[from]` payload, not by matching variants in http-api) to 500 for `DatabaseError`/`PasswordManagerError`/`HashTokenError`/`AuthTokenError`; `PasswordNotMatch`/`Unauthorized` → 401; `ResourceNotFound` → 404 (body = message); `RegisterIsForbidden` → 401.

Keep the same `http-api::Error` enum variants (`JwtError`, `Validation`, `UnexpectedError`, `ApplicationError`, `ResourceNotFound`, `Unauthorized`) and the same `IntoResponse`/status mapping as today. Keep `Debug` with `error_chain_fmt`.

---

## 5. Fixes folded in (from CODE_REVIEW.md)

| ID | Fix | Where |
|---|---|---|
| C1 | Reject known default secrets / require non-empty secrets in `Config::new()`; remove `jwt.secret`/`hmac_secret` defaults from `configuration/config.yaml` (leave empty placeholders); document required env in README | `core/config.rs` |
| C2 | Drop `reset_token` from the `#[instrument]` span on the reset-password controller (`skip_all` only) | `http-api/controllers/reset_password.rs` |
| C3 | `LogMailer` logs `to` + `subject` only — never the body (reset-token link lives in the body); gate the mailer behind `mailer.provider` config (`"log"` now, `"smtp"` is a follow-up); production config must not rely on log-only silently | `core/infrastructure/mail/log.rs`, `core/config.rs` |
| H1 | History read uses `history_sync_timestamp` in both branches | `core/application/history/get_user_history_resource.rs` |
| H2 | `to_str().unwrap_or("")` for `x-request-id`/`user-agent` in the trace span hook | `http-api/routes.rs` |
| H3 | `JwtAuthToken::decode` requires `exp` + `iss` + `aud` (`validation.set_required_spec_claims(&["exp","iss","aud"])`) + unit test for a token missing claims | `core/infrastructure/security/jwt_auth_token.rs` |
| H4 | Add index on `users.password_reset_token_hash` (new migration); replace scan-all-users reset lookup with `get_by_password_reset_token_hash` | new migration, `core/domain/user/port.rs`, `core/infrastructure/user.rs`, `core/application/user/reset_user_password.rs` |
| H5 | Fix `docker-compose.prod.yml` (build file name, network) | repo root |
| M1 | Atomic sync via `*SyncRepository::sync_all` (see §4.4) | domain/application/infrastructure |
| M8 | Config path resolved from `CARGO_MANIFEST_DIR` (compile-time); single `configuration/config.yaml`; no `APP_CONFIG_DIR` or `APP_ENVIRONMENT` env vars | `core/config.rs` |

---

## 6. Tests

### 6.1 Core unit tests (rewrite, same coverage)
- `security/argon_password_manager.rs` — hash/verify, wrong password, bad hash.
- `security/hmac_sha256_token_hasher.rs` — hash/verify, invalid token, invalid hash.
- `security/secure_random_token_generator.rs` — non-empty, unique.
- `security/jwt_auth_token.rs` — encode/decode round-trip, wrong secret, **missing `iss`/`aud` rejected (H3 regression)**.
- `infrastructure/postgres/sync.rs` — **atomicity test: a sync that fails midway leaves zero partial rows (M1 regression)** (needs real Postgres, reuse harness).

### 6.2 HTTP integration tests (port `crates/web-api/tests/`)
Harness `tests/common/mod.rs`:
- Same per-test-DB strategy (`CREATE DATABASE rustatsu_test_{uuid}`, run migrations via `sqlx::migrate!`, drop with `DROP DATABASE ... WITH (FORCE)`).
- `TestState` now builds via `rustatsu_core::bootstrap::build(config)`; expose services through the new public API (`app_state.services.*` / controllers). `generate_jwt_with_user` calls `AuthService::login_or_create`.
- `tests/common/fake/mod.rs` — `insert_fake_manga` rewritten against `HistorySyncService::insert`.

Port these files with updated imports (DTO paths now `rustatsu_http_api::dto::*`; usecase access via services):
- `controller/auth.rs`, `controller/manga.rs`, `controller/me.rs`, `controller/home.rs`, `controller/forgot_password.rs`, `controller/reset_password.rs`, `controller/deep_link.rs`, `controller/resources/favourites.rs`, `controller/resources/history.rs`, `middleware/jwt_auth.rs`.

New regression tests to add:
- H2: request with non-UTF8 `user-agent` header → does not panic (expects 200/404, not 500/panic).
- H1: empty history returns `timestamp` = `history_sync_timestamp`.
- C1: `Config::new()` with default secrets → error.
- H4: reset-password with a token whose hash is not in DB → 404; expired token → 404.
- M1: POST `/resource/favourites` where one row violates a constraint → `favourites`/`mangas`/`tags` all unchanged (single tx).

---

## 7. Execution phases

Order matters; each phase must leave the workspace compiling (phases P0–P4 build the core lib; P5 the http-api; P6/7 tests + verify).

### P0 — Scaffold
1. Replace root `Cargo.toml` with workspace `members = ["crates/core", "crates/http-api"]`; keep `[workspace.package]` + `[workspace.dependencies]`; remove the `shared` path dep; add `rustatsu-core` path dep.
2. Create `crates/core/Cargo.toml` (deps: anyhow, async-trait, thiserror, serde, serde_json, secrecy, sqlx(postgres, migrate, runtime-tokio, chrono), chrono, config(yaml), serde-aux, tracing, futures, argon2, jsonwebtoken, base64, rand, hmac, sha2, subtle). Dev-deps: tokio(full).
3. Create `crates/http-api/Cargo.toml` (deps: rustatsu-core, axum, tower, tower-http(compression-full,trace,request-id,cors), tokio, tracing + subscriber/bunyan/log/panic, serde, serde_json, validator(derive), anyhow, thiserror, secrecy(serde), chrono. Dev-deps: rand, http-body-util, fake, uuid). `[[bin]] name = "rustatsu-sync"`.
4. Delete `crates/shared/`, `crates/core/application`, `crates/core/domain`, `crates/core/infrastructure`, `crates/web-api` **after** taking behavioral notes (they remain the reference until P6).

### P1 — `domain/` (reference `crates/core/domain/src/**`)
Write all models, ports, `DomainError`, and the new atomic-sync data structs (§2, §3). No logic — just types and trait signatures.

### P2 — `infrastructure/` (reference `crates/core/infrastructure/src/**`)
Postgres repos with **identical SQL/upserts/chunks** (§4.4) + `sync.rs` (single-tx `sync_all` for favourites + history), empty-`IN` guard for `list_by_ids`/`list_by_manga_ids` (return empty vec). Security adapters: JwtAuthToken with H3 required claims; ArgonPasswordManager; HmacSha256TokenHasher; SecureRandomTokenGenerator. `mail/log.rs` (C3). Register `mod` tree in `infrastructure/mod.rs` (private).

### P3 — `application/` (reference `crates/core/application/src/**`)
`ApplicationError` (§4.5); DTOs (`MangaDto`, `TagDto`, `CategoryDto`, `FavouriteDto`, `HistoryDto`, `MangaTagDto`, `UserDto`, `UserInput`, `UserResetPasswordInput`, `FavouriteResource{Input,Output}`, `HistoryResource{Input,Output}`, `ListMangaQuery`) with identical `From`/`to_*` conversions; inbound port traits; usecase impls with the H1/H4/M1 changes.

### P4 — `config.rs` + `bootstrap.rs` + `lib.rs`
Config structs (`ApplicationConfig{port,host,allow_registration,run_migration,hmac_secret,base_url}`, `DatabaseConfig`, `JwtConfig`, `CorsConfig`, new `MailerConfig`), config crate loading (config.yaml + env overrides with `__` separator), C1 guard. `bootstrap::build(config) -> Result<App>`: connect pool (`min 5 / max 30`, `connect_lazy_with`), run migrations if configured (`sqlx::migrate!("../../migrations")`), construct adapters → usecases → `App { services, config }`. `lib.rs` re-exports.

### P5 — `http-api/` (reference `crates/web-api/src/**` + `crates/shared/src/**`)
`dto/`, `model.rs`, `state.rs` (holds `Arc<dyn Service>` fields + config; built from bootstrap), `controllers/`, `middlewares/jwt_auth.rs`, `routes.rs` (identical paths + layers), `error.rs` (application-error-only), `telemetry.rs`, `lib.rs` (axum `run()`), `main.rs` (bin `rustatsu-sync`). Apply C2/H2 here.

### P6 — Tests
Port harness + tests (§6), add regression tests.

### P7 — Config/deploy files
Update `configuration/config.yaml` (remove secret defaults, add `mailer:` section), `docker-compose.yml` (H5, M8), `Containerfile`, `.dockerignore`, `.env.example`, README (required env vars).

---

## 8. Verification & risks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # needs a Postgres for integration tests (see .env / docker-compose)
cargo build --release
cargo machete                      # or cargo udeps: no unused deps (drop now-unused ones)
```

- **`.sqlx` offline cache (blocker):** `sqlx::query_as!`/`query!` need the offline cache or a live DB at compile time. After writing P2, run `cargo sqlx prepare --workspace` (with `DATABASE_URL` set / migrations applied) and commit the updated `.sqlx/*.json`. If no DB is available during development, temporarily build with `SQLX_OFFLINE=false` + live DB, or `cargo sqlx prepare` in CI.
- **Migration (H4):** add `YYYYMMDDHHMMSS_add_password_reset_token_hash_index.{up,down}.sql` (`CREATE INDEX idx_users_password_reset_token_hash ON users(password_reset_token_hash);` / `DROP INDEX ...`).
- **Contract drift risk:** diff old vs new `shared/model/*.rs` serde attrs and controllers' status codes before deleting old crates. Keep the old crates until P6 tests pass, then delete.
- **M1 behavior change:** sync becomes atomic — the response re-fetch after write still runs on the read repos (two separate DB round-trips, unchanged from today).
- **C1 note:** removing `config.yaml` secret defaults changes dev startup — document that `JWT_SECRET` / `APPLICATION_HMAC_SECRET` env vars are now required.

## 9. Out of scope (follow-ups, not this pass)

- Real SMTP mailer (`lettre`) — only `MailerConfig` plumbing + `LogMailer` now.
- M2 stale-client conflict resolution, M3/M4 pagination caps, M6 unique→409, M7 argon2 params/RC deps, M9 JWT→401, M11 validation (deferred).
- Splitting `infrastructure` into per-adapter crates (single private module is intentional).
- Rate limiting on `/auth` + `/forgot-password` (L19).
