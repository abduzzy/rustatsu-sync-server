# Rustatsu Sync — Code Review

Generated: 2026-08-01

Clean-architecture Axum port of the Kotatsu sync server. Layering is genuinely well done —
domain depends only on `anyhow`/`async-trait`/`thiserror`, all repos/security/mailer are
properly inverted via `Arc<dyn Trait>` and composed in `crates/web-api/src/state.rs`.
SQL is bind-parameterized everywhere, no `unsafe`, no N+1 reads. The issues below are mostly
around **secrets and the password-reset flow**.

## Critical

- [x] **C1 — Committed default secrets, inherited by production** — Resolved: `configuration/config.yaml` ships empty secrets; `Config::new()` guards reject empty values at startup.
- [ ] **C2 — Reset tokens are written to logs** — `crates/web-api/src/controllers/reset_password.rs:38`
      - `fields(reset_token = %request.reset_token.expose_secret())` logs the raw token into the tracing span.
      - Fix: drop the field from the span (`skip_all` only).
- [ ] **C3 — "Mailer" is a no-op that logs the email body** — `crates/core/infrastructure/src/notification/log_mailer.rs:14-21`
      - `LogMailer` is the *only* `Mailer` impl, wired unconditionally in `state.rs:85`. It logs `to`,
        `subject`, and full `body` — the body contains the reset link with the token. Emails are never sent.
      - Combined with C2, reset tokens leak to logs twice in production.
      - Fix: implement a real SMTP/mailer or gate `LogMailer` behind a dev-only flag.

## High

- [ ] **H1 — Copy-paste bug: history returns favourites sync time** — `crates/core/application/src/history/usecase/get_user_history_resource.rs:43-45`
      - Empty-history branch reads `user.favourites_sync_timestamp`; the non-empty branch correctly uses
        `history_sync_timestamp` (line 70).
- [ ] **H2 — Non-UTF8 header panics on every request** — `crates/web-api/src/routes.rs:76,80`
      - `val.to_str().unwrap()` on `x-request-id`/`user-agent` in the span hook aborts request handling.
      - Fix: use `to_str().unwrap_or("")` (same pattern already used in `middlewares/jwt_auth.rs`).
- [ ] **H3 — JWT `iss`/`aud` not required** — `crates/core/infrastructure/src/security/jwt_auth_token.rs:65-67`
      - `Validation::default()` requires only `exp`. A token signed with the (public) secret but omitting
        `iss`/`aud` passes.
      - Fix: add `validation.set_required_spec_claims(&["exp", "iss", "aud"])` + a unit test for a token
        missing those claims.
- [ ] **H4 — Reset flow scans every user** — `crates/core/application/src/user/usecase/reset_user_password.rs:22-41`
      - Loads all users with active tokens (`list_by_active_password_reset_token`, no LIMIT) and HMAC-verifies
        each in memory; verify errors swallowed with `.unwrap_or(false)` (line 35). No rate limiting on the routes.
      - File's own TODO at line 21 acknowledges this.
      - Fix: accept email in the request to narrow to a single indexed query by token hash; add rate limiting.
- [ ] **H5 — `docker-compose.prod.yml` references nonexistent Dockerfile** — `docker-compose.prod.yml:5`
      - Only `Containerfile` exists; `build.dockerfile: Dockerfile` fails. Also `network: host` combined with
        a container network.

## Medium

- [ ] **M1 — No transactional boundary on sync** — `crates/core/application/src/user/usecase/insert_user_favourite_resource.rs:31-68`
      - Runs 5+ separate repo transactions (manga, tag, manga_tag, favourite/category); a mid-sync failure
        leaves partial data. Same in `insert_user_history_resource.rs:29-47`.
- [ ] **M2 — Stale-client overwrite** — all upserts use `ON CONFLICT ... DO UPDATE SET <every column>`
      - `manga/postgresql_repository.rs:51-65`, `category:42-54`, `tag:38-46`, `favourite:40-49`, `history:45-58`.
      - No timestamp-based conflict resolution; a stale client sync clobbers newer values / NULLs optional columns.
- [ ] **M3 — Empty `IN ()` produces invalid SQL** — `crates/core/infrastructure/src/manga/postgresql_repository.rs:111-118`,
      `crates/core/infrastructure/src/tag/postgresql_repository.rs:70-77`
      - `WHERE id in ();` on empty input. Currently guarded only at call sites; make the repos handle empty input.
- [ ] **M4 — Unbounded pagination** — `crates/core/infrastructure/src/manga/postgresql_repository.rs:148-173` +
      `crates/web-api/src/controllers/manga.rs:46-55`
      - `LIMIT $1 OFFSET $2` with only `min = 0` validation; a client can pass `limit = i64::MAX`.
      - O(N) offset pagination; consider a `WHERE id > $last_id` keyset and a max-limit cap.
- [ ] **M5 — `filds` typo drops span field** — `crates/core/infrastructure/src/manga/postgresql_repository.rs:82`
      - `#[instrument(..., filds(manga_id = %id), ...)]` — misspelled `fields`; the `manga_id` field is silently
        not recorded (compiles with a parse warning). Also `secure_random_token_generator.rs:9` span name typo
        `"security::genereate_token"`.
- [ ] **M6 — All DB errors → HTTP 500** — `crates/web-api/src/error.rs:47-63`
      - A unique-constraint violation (duplicate email on registration) surfaces as 500 instead of 409.
      - Fix: map `sqlx::Error::Database` unique-violation to a typed error → 409.
- [ ] **M7 — Argon2 below OWASP minimum + RC deps** — `crates/core/infrastructure/src/security/argon_password_manager.rs:13`
      - `Params::new(15000, 2, 1, None)` = ~14.6 MiB vs OWASP ≥ 19 MiB (19456 KiB), t=2.
      - Workspace pins `argon2 = "0.6.0-rc.8"`, `hmac = "0.13.0-rc.6"`, `sha2 = "0.11.0"` — pre-releases.
      - `Params::new(...).unwrap()` — potential panic.
- [x] **M8 — Fragile config path** — Resolved: config path resolved from `CARGO_MANIFEST_DIR`; single `configuration/config.yaml`.
- [ ] **M9 — `Error::JwtError` maps to 500** — `crates/web-api/src/error.rs:73`
      - Direct `AuthTokenError` paths return bare 500 with no body; should be 401.
- [ ] **M10 — Guarded `.unwrap()`s** — `crates/shared/src/model/response.rs:173,265`
      - Safe by construction (a `.filter().any()` precedes) but fragile to refactors.
- [ ] **M11 — `MangaPagination` `i64` limit/offset, no validation** — `crates/core/domain/src/manga/model.rs:17-20`
      - Negative values flow straight into SQL `LIMIT/OFFSET`.

## Low / Nitpicks

- [x] **L1 — `Usecase` vs `UseCase` suffix split** — `check_user_by_id.rs:8`, `get_manga_by_id.rs:12`, `list_manga.rs:12`,
      favourite/history usecases use `Usecase`; user usecases use `UseCase`. Mirrored in `state.rs:45-55`. Pick one.
- [x] **L2 — `CheckUserByIdUsecase` misnomer** — `crates/core/application/src/user/usecase/check_user_by_id.rs:14`
      - Returns a full `UserDto`, not a boolean "check".
- [x] **L3 — Duplicated insert logic** — `insert_user_favourite_resource.rs:31-53` vs `insert_user_history_resource.rs:29-47`
      - ~80% identical (manga insert, tags insert, manga_tags insert). Extract a shared helper.
      - Extracted `collect_sync_assets` in `crates/core/src/application/sync.rs`; both usecases now call it.
- [x] **L4 — Tag-fetch + mapping duplicated ×4** — `get_manga_by_id.rs:28-34`, `list_manga.rs:42-48`,
      `get_user_favourite_resource.rs:68-74`, `get_user_history_resource.rs:57-63`
- [x] **L5 — Quadratic tag-join loops** — `crates/shared/src/model/response.rs:122-149,165-185,224-255,299-326`
      - O(M×T) filter/join; could be a `HashMap<i64, Vec<TagResponse>>` group-by (O(M+T)).
- [x] **L6 — `nsfw`/`content_rating` redundant & inconsistent** — `crates/core/application/src/manga/model.rs:12-13`
      - Request DTOs derive `content_rating` from `nsfw` (`shared/request.rs:87-97,220-230`); response DTOs derive
        `nsfw` from `content_rating == "ADULT"` (`shared/response.rs:68-72,242-246`); favourite response passes
        `nsfw` through directly (`response.rs:140`). Drift possible; derive in one place.
- [x] **L7 — Plain-`String` passwords in domain models** — `crates/core/domain/src/user/model.rs:4,14,31`
      - `secrecy::SecretString` used at the app boundary but destroyed via `expose_secret()` when building
        domain models (`login_or_create_user.rs:41-50`, `reset_user_password.rs:44-46`).
- [x] **L8 — Mixed timestamp units** — `get_user_favourite_resource.rs:56,83`, `get_user_history_resource.rs:45,71`
      (millis) vs `request_reset_password.rs:46,56` (seconds); bare unannotated `i64` fields in domain models.
      A units typo would be silent.
- [x] **L9 — Untyped `(i64, Tag)` join tuples** — `crates/core/domain/src/tag/repository.rs:8`; flows through
      `manga/model.rs:78,83`, `favourite/model.rs:55`, `history/model.rs:60`. A `MangaTag` domain model already exists.
- [x] **L10 — Reset-token internals leak into DTO** — `crates/core/application/src/user/model.rs:10-11`
      (`password_reset_token_hash`/`password_reset_token_expires_at`), dropped later in `web-api/src/model.rs:10-17`.
- [x] **L11 — `UserDto` 1:1 clone of entity; `MangaDto` reverse `From` missing** — `manga_tag/model.rs:8-15`
- [ ] **L12 — Silent 1020/120-char truncation** — `crates/core/application/src/manga/model.rs:21-36`
      - `From<MangaDto> for Manga` truncates strings; no validation/warning. Reverse `From` does not truncate.
- [ ] **L13 — `DomainError::DatabaseError` is a leaky abstraction** — `crates/core/domain/src/shared/error.rs:5-6`
      - Names a persistence concern and uses `anyhow::Error` payloads; a typed `RepositoryError` would be cleaner.
- [ ] **L14 — Warnings for normal cases** — `list_manga.rs:31-32` (empty list), `request_reset_password.rs:71` (rate-limit path)
- [ ] **L15 — `spawn_blocking_with_tracing` dead code** — `crates/web-api/src/telemetry.rs:31-38`
- [x] **L16 — Containerfile issues** — Resolved: single `config.yaml` copied; no default secrets baked into image.
- [x] **L17 — `.dockerignore` doesn't exclude `configuration/`** — Resolved: single `config.yaml` has no secrets; `.dockerignore` no longer needs to exclude config files.
- [ ] **L18 — All errors logged at ERROR** — `crates/web-api/src/error.rs:40`, including expected 401s (log spam).
- [ ] **L19 — No rate limiting** on `/auth` and `/forgot-password` — `crates/web-api/src/routes.rs:122-130`.
- [x] **L20 — Two extraction styles in controllers** — `Extension<Arc<User>>` (me.rs, resources/*) vs
      `State<SharedAppState>` (everything else). Also inconsistent response types across controllers.
      - Standardized extractor syntax (`Extension(user): Extension<Arc<User>>`, `State(...): State<...>`,
        plain `Json(request)`/`Query(query)`/`Path(path)`), dropped all inline `axum::Json`/`axum::extract::Json`
        qualifications, and unified non-JSON success responses: `/forgot-password` → 204 and
        `/reset-password` → 200 (was a text body).
- [ ] **L21 — Unescaped reset token in deep-link HTML** — `crates/web-api/src/controllers/deep_link.rs:19-44`
      (low risk: URL-safe base64, but token echoed into `text/html`).
- [ ] **L22 — Migrations run inline on startup, no timeout** — `crates/web-api/src/state.rs:67-71`.
- [x] **L23 — Test gaps** — no expired-JWT test, no concurrency test (unique-email race), no CORS/body-limit
      tests; `tests/controller/auth.rs:50-56` pins axum's default 422 rejection rather than app validation.
      - Added: expired-JWT → 401 (`tests/middleware/jwt_auth.rs`); CORS allowed/denied/preflight
        (`tests/controller/cors.rs`); 413 on >50 MB body (`tests/controller/resources/favourites.rs`);
        unique-email race → one 200 + one 409 (`tests/controller/auth.rs`).         The race test uses
        `tokio::spawn` (per-task `init_router` + `ConnectInfo`); a `tokio::join!` version always returned
        `[200, 200]` because the synchronous Argon2 hash serializes both requests on the single async task.
        The 422-rejection test pins axum's default validation rejection — kept as a documented behavior check.
- [ ] **L24 — Chunk sizes inconsistent** — `chunks(300)` vs `chunks(1000)` (`manga_tag/postgresql_repository.rs:25`).
- [ ] **L25 — Missing comma in `#[instrument]`** — `crates/core/application/src/user/usecase/request_reset_password.rs:23`
      (`fields(...) level = ...` compiles but is inconsistent).
- [ ] **L26 — Write-then-read on sync endpoints** — `favourites.rs:26-39`, `history.rs:22-37` insert then re-fetch
      the full resource (2 DB round-trips per write).
- [ ] **L27 — `LogMailer::send` always returns `Ok(())`** — a failing email silently "succeeds".

## Strengths (keep)

- Clean hexagonal layering with correct dependency inversion; testable `Arc<dyn Trait>` usecases.
- Unified typed error chain (`DomainError → ApplicationError → web Error`) with `#[from]`/`#[source]`.
- `#[instrument]` with `skip_all` + selective fields — good span hygiene (except the reset-token leak, C2).
- Batch queries with chunked upserts; `Option`-returning lookups; user-id injected server-side
  (`to_favourite(user_id)` etc.) so clients can't set whose data is written.
- Real-Postgres integration test harness (`tests/common/mod.rs`) with per-test DB isolation + migrations.
- `secrecy::SecretString` at the application input boundary.
- `.sqlx` offline cache → schema drift breaks the build at compile time.

## Suggested fix order

1. C1 secrets guard (resolved) + C2/C3 reset-token logging + real mailer (or dev-gated LogMailer)
2. C2/C3 reset-token logging + real mailer (or dev-gated LogMailer)
3. H1 history timestamp bug
4. H3 JWT required claims
5. H2 routes.rs header unwrap
6. H4 reset-token indexed lookup + rate limiting
7. M1/M2 transactional sync + conflict resolution
8. M3/M4 empty-IN + pagination caps
9. Remaining cleanup (naming, duplication, quadratic joins, unit consistency)
