# Gap Analysis: Rust port vs Legacy Kotlin server

Analyzed: 2026-08-01
Re-verified: 2026-08-02 (against the current working tree — several items resolved)
Scope: `/opt/projects/rust/rustatsu-sync` (new Rust, workspace crates) vs `/opt/projects/rust/rustatsu-sync/legacy/kotatsu-syncserver` (old Kotlin/Ktor).

This document records what still exists in the legacy Kotlin server but is missing,
weakened, or behaviorally different in the Rust port. Revisit when planning
feature-parity work.

---

## 1. Fully missing features

### 1.1 SMTP mail (no real email delivery)
- Legacy: `SmtpMailSender` (Jakarta Mail) with SSL on port 465 / STARTTLS on any
  other port, username/password auth, HTML + text `multipart/alternative` body.
  Selectable via `kotatsu.mail_provider = console|smtp`; configured with
  `SMTP_HOST/PORT/USERNAME/PASSWORD/FROM` env vars. Sending is fire-and-forget
  (failures never surface to the HTTP response).
- Rust: `SmtpMailer` added (`crates/core/src/infrastructure/mail/smtp.rs`) using
  `lettre` with `tokio1-rustls-tls`. Configurable via `mailer.provider = "smtp"`
  with host/port/username/password/from/use_tls fields in config.
  The `build_mailer` function in `bootstrap.rs` selects the provider.
  `LogMailer` remains the default (`provider = "log"`).
- Impact: password-reset emails can now be delivered via SMTP when configured.

### 1.2 Rate limiting — fully implemented
- Legacy: Ktor token-bucket rate limit, keyed per remote host, returning `429`:
  - `globalApi`: 100 / 1 minute — all API routes (`/auth`, `/me`,
    `/resource/*`, `/manga*`) — NOT `/` and NOT `/deeplink/reset-password`.
  - `auth`: 5 / 1 minute — `POST /auth` only.
  - `forgotPassword`: 5 / 10 minutes — `POST /forgot-password` only.
  - `resetPassword`: 5 / 10 minutes — `POST /reset-password` only.
- Rust: all rate limits implemented:
  - `globalApi` 100/1min on `/me`, `/resource/*`, `/manga*` (added to `routes.rs`)
  - `auth` 5/1min on `POST /auth`
  - `forgotPassword` 5/10min on `POST /forgot-password`
  - `resetPassword` 5/10min on `POST /reset-password`
  - Per-IP in-memory fixed-window limiter; `HashMap` never evicts idle entries.

---

## 2. Data-integrity logic in sync (missing → risk of data loss)

### 2.1 Content-equality short-circuit / 204-on-identical
- Legacy: `POST /resource/favourites|history` compares the uploaded payload to
  stored data via `contentEquals` (ignoring `timestamp`). Returns `204 No Content`
  when identical (no DB write); otherwise `200` with the full merged server state.
- Rust: `content_equals` methods added to all response DTOs (`MangaResponse`,
  `TagResponse`, `FavouriteResponse`, `CategoryResponse`, `HistoryResponse`).
  The store handlers in `favourites.rs` and `history.rs` compare the re-read
  response to the request (order-insensitive for tags/favourites/history) and
  return `204 NO_CONTENT` when identical, avoiding the extra DB write.
  Note: the comparison normalizes `nsfw`/`content_rating` to match the derived
  `is_nsfw()` logic, and handles `Option<bool>` for `pinned`.

### 2.2 Deadlock retry
- Legacy: `withRetry` (up to 4 attempts) around every upsert path on
  `MySQLTransactionRollbackException`/`SQLIntegrityConstraintViolationException`
  — the documented fix for concurrent sync-write deadlocks.
- Rust: `sync_all` in both `PostgreSQLFavouriteSyncRepository` and
  `PostgreSQLHistorySyncRepository` now wraps the transaction in a
  retry loop (up to 4 attempts, exponential backoff 50ms/100ms/200ms/400ms)
  detecting PostgreSQL SQLSTATE `40P01` (deadlock) and `40001`
  (serialization failure). After exhausting retries, the error is
  mapped to `DomainError::DatabaseError` as before.

---

## 3. API contract (authoritative)

The Rust port follows standard HTTP semantics. Where it differs from the legacy
Kotlin server the difference is intentional (legacy used misleading/odd codes).
Planned changes are flagged inline.

### Guest routes

| Method/Path | Success | Errors |
|---|---|---|
| `GET /` | `200` text "Alive" | — |
| `POST /auth` | `200` `{token}` (login or register) | `400` validation (bad email / password not 8–32); `401` wrong password or registration disabled; `409` duplicate email (unique-constraint race); `429` rate limit (5/min) |
| `POST /forgot-password` | `204` (always — even unknown email or soft-limited) | `400` validation; `429` rate limit (5/10min) |
| `POST /reset-password` | `200` (password changed) | `400` validation (password not 8–32); `404` invalid/expired token; `429` rate limit (5/10min) |
| `GET /deeplink/reset-password?token=` | `200` HTML redirect page | `400` missing `token` (query rejection) |
| `GET /manga?offset=&limit=` | `200` `[manga]` | `400` missing/non-integer/negative offset or limit (both required, `>=0`) |
| `GET /manga/{id}` | `200` manga | `404` not found |

### Auth-protected routes (Bearer token)

| Method/Path | Success | Errors |
|---|---|---|
| `GET /me` | `200` `{id,email,nickname}` | `401` missing/invalid/expired token |
| `GET /resource/favourites` | `200` full state | `401` |
| `POST /resource/favourites` | `200` full merged state *(planned: `204` when payload identical — see §2.1)* | `401`; `413` body > 50MB |
| `GET /resource/history` | `200` full state | `401` |
| `POST /resource/history` | `200` full merged state *(planned: `204` when payload identical — see §2.1)* | `401`; `413` body > 50MB |

### Shared semantics

- `400` validation/malformed request; `401` auth failures (incl. invalid JWT,
  wrong password, registration disabled); `404` missing resource; `409`
  constraint conflict (e.g. duplicate email); `413` oversized body; `429`
  rate-limited; `500` server errors (DB, password/token hashing, unexpected).
- Unknown paths → `404` (`handler_404`).
- `HEAD` is handled automatically by axum for every `GET` route: the handler
  runs and the response body is stripped (same status code).
- Kept deltas (by design, not bugs): JWT lifetime 24 h (legacy 30 days),
  password rule 8–32 chars (legacy 2–24).
- DB dialect MySQL/MariaDB via Ktorm vs PostgreSQL via sqlx — intentional.

### Intentional status-code deltas vs legacy

| Route | Legacy Kotlin | Rust (correct HTTP) |
|---|---|---|
| `/auth` wrong password / register-forbidden | `400 "Wrong password"` (anti-enumeration) | `401` |
| `/forgot-password` | `200 "A password reset email was sent"` | `204` |
| `/reset-password` invalid/expired token | `400 "Invalid or expired token"` | `404` |

---

## 4. Security / quality regressions (present but weaker in Rust)

- **Argon2 parameters**: legacy 64 MiB memory / t=3 / p=4. Rust is now
  at 65536 KiB / t=3 / p=4 (matching legacy).
- **Legacy MD5 password migration**: legacy transparently verifies
  `$argon2id$`-prefixed hashes, else MD5 hex, and upgrades to Argon2id on
  successful login. Rust intentionally does not support MD5 migration — it is a
  declared non-goal; all passwords are Argon2id-only.
- **Default DB credentials removed**: `configuration/config.yaml` ships empty
  `database.username` and `database.password`; `Config::guard_secrets()` rejects
  empty values (requires `DATABASE_USERNAME`/`DATABASE_PASSWORD` env overrides).
- **Unbounded pagination**: `/manga` now validates `0 <= limit <= 100`
  (upper bound added).

---

## 5. Minor / architectural

- **Templating**: legacy uses Mustache `.hbs` files (`pages/reset-password.hbs`,
  `mail/forgot-password.hbs`); Rust inlines HTML via `format!` strings in
  `deep_link.rs` / `ForgotPasswordMail`. Functionally equivalent — low priority.

---

## Notes (verified implementation details, Rust)

- All legacy HTTP endpoints exist in Rust (`/`, `/auth`, `/forgot-password`,
  `/reset-password`, `/deeplink/reset-password`, `/manga`, `/manga/{id}`, `/me`,
  `/resource/favourites` GET/POST, `/resource/history` GET/POST) — nothing is
  missing at the route level.
- Rust reset-token storage uses HMAC-SHA256 (keyed, base64url no-pad) vs legacy
  plain SHA-256 hex — a security improvement.
- Rust deep-link page mirrors legacy; token is not validated on the deeplink
  page in either implementation.
- Legacy error text format is `"400: <message>"`; Rust errors differ.

---

## Resolved since 2026-08-01 (verified 2026-08-02 against the working tree)

These items were listed as gaps in the original analysis and are now fixed;
kept here for history. Do not re-implement.

- **History "newer wins" conflict rule** (previously the most serious
  regression): `insert_history` in `postgres/sync.rs` now guards
  `WHERE history.updated_at <= EXCLUDED.updated_at`, mirroring the legacy
  `existed.updatedAt > new.updatedAt → skip`. Note: the Rust guard is
  timestamp-only (`<=`), so equal timestamps still overwrite — the legacy also
  skipped on content-equality.
- **Transactions**: favourite and history sync are each wrapped in a single
  `begin()`/`commit()` transaction across manga/tags/manga_tags/categories/
  favourites/history + the user sync-timestamp update (`postgres/sync.rs`),
  with atomicity tests.
- **SMTP mail sender**: `SmtpMailer` added with `lettre` + rustls TLS.
  Configurable via `mailer.provider = "smtp"` with host/port/username/
  password/from/use_tls fields. `LogMailer` remains the default.
- **Rate limiting — globalApi**: `globalApi` 100/1min limit added to
  `/me`, `/resource/*`, and `/manga*` routes (completing §1.2).
- **Content-equality `204`**: `POST /resource/favourites|history` now
  compares the re-read response to the request (order-insensitive) and
  returns `204 NO_CONTENT` when identical (§2.1 resolved).
- **Deadlock retry**: `sync_all` in both favourite and history sync
  repositories now retries on SQLSTATE `40P01`/`40001` up to 4 times
  with exponential backoff (§2.2 resolved).
- **Argon2 parameters**: bumped to 65536 KiB / t=3 / p=4 (matching legacy).
- **DB credential guard**: `guard_secrets()` now rejects `kotatsu/kotatsu`
  default DB credentials (requires env overrides).
- **`/manga` limit upper bound**: `limit` is now clamped to `max=100`.
- **Rate limiting — auth routes** (partial): see §1.2; the `globalApi`
  100/min limit was missing (now resolved).
- **Argon2 params / dependency**: now 65536 KiB / t=3 / p=4 (matching legacy).
- **Default `jwt.secret` / `hmac_secret` removed**: `config.yaml` ships empty
  values and `Config::guard_secrets()` rejects empty and well-known defaults
  (CODE_REVIEW C1). DB credentials remain unguarded (see §4).
- **Reset token logged in clear**: `reset_password.rs` controller uses
  `#[tracing::instrument(skip_all)]`; the raw token is never logged (CODE_REVIEW
  C2).
- **JWT `iss`/`aud` not required**: `JwtAuthToken::decode` now calls
  `set_required_spec_claims(&["exp", "iss", "aud"])` plus issuer/audience
  validation (CODE_REVIEW H3), covered by a test.
- **`/manga` offset/limit optional**: both params are now required and validated
  `>= 0` (CODE_REVIEW M4/M11).
- **HEAD requests**: the original claim that HEAD was "not handled" was
  incorrect — axum auto-routes `HEAD` to the matching `GET` handler and strips
  the response body (same status code).
- **Empty `IN ()` SQL**: `list_by_ids` in `postgres/manga.rs` and
  `postgres/tag.rs` short-circuit on empty id lists.
- **`/forgot-password` soft-limit `warn!`**: now `info!` — the rate-limited path
  is expected behaviour.

---

## Recommended prioritization (remaining work)

All previously listed gaps have been addressed. Remaining work:

1. **SMTP mail sender** — implemented (`SmtpMailer` with `lettre` + rustls).
   Requires SMTP provider configuration in production.
2. **`globalApi` rate limit** — implemented on all API routes.
3. **Content-equality `204`** — implemented on `POST /resource/favourites|history`.
4. **Deadlock retry** — implemented on both sync repositories.
5. **Security hardening** — Argon2 params match legacy; DB cred guard active;
   `/manga` limit bounded to 100.
