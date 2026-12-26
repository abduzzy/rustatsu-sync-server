# Design

## HTTP API

The Android app calls five of these: `/auth`, `/forgot-password`, `/reset-password`, and
`POST` on both `/resource` paths. The password reset link opens `/deeplink/reset-password`.

Slashes at the start or end of a path are ignored. The app joins paths to the address as typed, so an
address ending in `/`, like its own presets, gives `//auth`.

The app rejects a whole sync response if a field is missing or unknown to it. Don't add fields
to the `/resource` responses; use `/api/v1` for anything new.

Unknown fields in uploads are ignored, so a newer app keeps syncing. Each one is logged once per
server start as a warning, with its name and the app version but no values.
`crates/http-api/tests/controller/app_contract.rs` checks this.

### Public

| Request | Success | Errors |
|---|---|---|
| `POST /auth` `{email, password}` | `200 {token}`; registers unknown emails if allowed | `400` invalid, `401` wrong password or registration off, `409` duplicate email, `429` |
| `POST /forgot-password` `{email}` | `204`, also for unknown emails | `400`, `429`, and nothing else: mail problems are only logged |
| `POST /reset-password` `{reset_token, password}` | `200` | `400`, `404` bad or expired token, `429` |
| `GET /deeplink/reset-password?token=` | `200` HTML that opens the app, or links to the web page | `400` |
| `GET /health` | `200` if the database answers | `503` |
| `GET /manga?offset=&limit=` | `200` list; both parameters required, limit 0–100 | `400`, `429` |
| `GET /manga/{id}` | `200` manga | `404`, `429` |

### Signed in (`Authorization: Bearer <token>`)

| Request | Success | Errors |
|---|---|---|
| `GET /me` | `200 {id, email, nickname}` | `401`, `429` |
| `GET /resource/history` | `200 {history, timestamp}` | `401`, `429` |
| `POST /resource/history` | `200` full data, or `204` if identical | `401`, `413` over 200 MB, `422` wrong JSON shape, `429` |
| `GET /resource/favourites` | `200 {categories, favourites, timestamp}` | `401`, `429` |
| `POST /resource/favourites` | `200` full data, or `204` if identical | as above |

Rate limits: 5 per minute on `/auth`; 5 per 10 minutes on each password endpoint; 100 per
minute on the manga endpoints, and 100 per minute on the signed-in ones. Each client address
is counted separately, and a whole IPv6 /64 network counts as one client. Behind a reverse
proxy, set `APPLICATION__TRUSTED_PROXIES`; otherwise everyone shares the proxy's limit.

Error responses are plain text that can be shown to users. The app does that for login and
password reset.

### Differences from Kotlin that are deliberate

| Case | Kotlin | Rust |
|---|---|---|
| Wrong password or registration off | `400` | `401` |
| Forgot password | `200` with text | `204` |
| Bad reset token | `400` | `404` |
| New password length | 2–24 | 8–32 |
| Token lifetime | 30 days | 24 hours |
| `GET /` | `Alive` | Web app |

The app accepts any 2xx as success. When a token expires, it logs in again with the
password stored on the phone, so the shorter lifetime isn't visible to users.

## Sync rules

The app always uploads its **complete** list and then applies whatever the server
returns. Deleting sets `deleted_at` to a time in milliseconds; `0` means not deleted. The
app permanently clears deleted rows about 4 days later. The server keeps them.

| Data | Identified by | On conflict today |
|---|---|---|
| Manga, tags | ID, shared by all users | Latest upload wins |
| Manga–tag links | Manga and tag | Added, never removed |
| Categories | ID and user | Latest upload wins |
| Favourites | Manga, category and user | Latest upload wins |
| History | Manga and user | Upload wins unless the stored `updated_at` is newer |

Category IDs are only unique within one user. Tags are uploaded with every manga.

### Web changes

Favourites have no "last changed" time, so a phone holding an old copy undoes a removal
made elsewhere. `history`, `favourites` and `categories` therefore have a `web_changed_at`
column (milliseconds, default 0). Only web removals and imports set it.

When a phone uploads a row that already exists:

1. If the upload wouldn't change whether the row is deleted, today's rules apply.
2. If it would, take the latest of the upload's `created_at`, `updated_at` (history only)
   and `deleted_at`. If that is later than `web_changed_at`, today's rules apply.
3. Otherwise the stored row is kept.

| Example | Result |
|---|---|
| Removed on web; phone uploads its old live copy | Stays removed; the phone is told to remove it |
| Removed on web; reader adds it again on the phone | Added, because `created_at` is newer |
| Restored by import; phone uploads its old deletion | Stays restored |
| Restored by import; reader deletes it on the phone later | Deleted |
| Never touched on web (`web_changed_at = 0`) | Same as today |

This relies on phone clocks being roughly right, as history sync already does.

## Web API

Under `/api/v1`, using the same login token. The app never calls these.

| Request | Purpose |
|---|---|
| `GET /api/v1/history` | One page of live history, newest first; `progress` is 0–1 and `chapters` the manga's total, or `null` if unknown. `tag` keeps one tag, in any letter case |
| `DELETE /api/v1/history/{manga_id}` | Remove from history |
| `GET /api/v1/favourites` | One page of live favourites, category after category; `category` picks a single one, and `unread=true` those not in the history |
| `DELETE /api/v1/favourites/{category_id}/{manga_id}` | Remove from one category |
| `GET /api/v1/categories` | Live categories with their manga count and first three covers |
| `GET /api/v1/manga/{manga_id}` | The reader's own progress, first and last read, and categories; empty if not in the library |
| `GET /api/v1/stats` | Counts by reading status, month, source, author and tag, favourites not in the history, and when the app last synced each list (`history_synced_at`, `favourites_synced_at`) |
| `POST /api/v1/password` | Change the password: `{current_password, new_password}` |
| `GET /api/v1/backup` | Download a `.bk.zip` |
| `POST /api/v1/backup/preview` | Upload a backup and get counts; writes nothing |
| `POST /api/v1/backup/import` | Upload the backup and apply it |

**Lists are paged**, 60 rows at a time: `page` counts from 1, and a page past the end becomes
the last one. `total` counts the rows on all pages. `q` searches titles, authors and sources.
The app's own `/resource` endpoints are not paged, because the app expects its whole library.

**`nsfw=false` leaves out 18+ manga** from the lists, counts, covers and stats, along with
categories that hold nothing else. The web app sends it when "Show 18+ manga" is off in its
settings. That choice is kept in the browser, so it can differ between computers.

`stats` takes the start of each month in `months`, because only the browser knows the reader's
time zone. A wrong current password gets `400`, not `401`, which would sign the browser out;
password changes are limited to 5 per minute.

**"Not started" means not in the live history**, so a manga removed from the history counts again.
Tags are matched by name in any letter case, because each source gives the same tag its own ID.
`state` and `chapters` are as old as the phone's last upload of that manga.

**IDs are JSON strings here.** Manga, tag and chapter IDs are 64-bit, while JavaScript
numbers are exact only up to 2^53. In one captured history upload, 92,743 of 92,767 IDs
were beyond that limit. Deletes name a single row, so the browser never sends a whole
library back.

Deletes answer `204`, or `404` if the row is already gone. Backup files are sent as the raw
request body; a file that can't be used gets `400` with the reason, or `413` over 50 MB. Backup
requests are limited to 20 per minute, on top of the limit for signed-in requests.

The file is uploaded for both preview and import, so the server stores nothing in between.
The import re-checks everything rather than trusting the preview.

### What the web app keeps loaded

The web app uses Pinia Colada (`web/src/stores/`) to avoid loading the same data again.

| Data | Loaded again |
|---|---|
| Pages of history and favourites, categories, stats, your reading of a manga | After 5 minutes, when opened or when the browser tab gets focus; and after an import or a removal |
| Manga details | After 1 hour |
| Account name | On sign-in or a browser reload |

- Categories can't be created on the web: the app numbers its own, so the numbers could clash.
- Removing a manga loads the current page again, because the rows after it move up.
- Leaving a page stops its unfinished download.
- Everything is kept in memory only, and cleared at sign-in, so another person never sees it.
- A sync from a phone can take up to 5 minutes to show. Reloading the browser page shows it at once.

## Database

```mermaid
erDiagram
  users ||--o{ history : has
  users ||--o{ categories : has
  users ||--o{ favourites : has
  categories ||--o{ favourites : groups
  mangas ||--o{ history : in
  mangas ||--o{ favourites : in
  mangas ||--o{ manga_tags : has
  tags ||--o{ manga_tags : has
```

| Table | Primary key | Notes |
|---|---|---|
| `users` | `id` | Unique email, matched ignoring case and stored in lower case since 2026-12-26; older accounts that differ only by case stay separate, and an exact match wins; sync times in ms; reset token hash, expiry in **seconds** |
| `mangas` | `id` | ID comes from the app; shared between users |
| `tags` | `id` | Shared between users |
| `manga_tags` | `manga_id, tag_id` | |
| `categories` | `id, user_id` | |
| `favourites` | `manga_id, category_id, user_id` | Needs an existing category |
| `history` | `user_id, manga_id` | `percent` is 0–1, or -1 when unknown |

Text is shortened to fit its column before saving, for example 1020 characters for manga
titles and URLs, 255 for category titles and 250 for tag titles.

## Security

- Passwords: Argon2id, 64 MiB, 3 passes, 4 lanes.
- Login tokens: signed JWT with required expiry, issuer and audience. The user is loaded
  from the database on every request.
- The request log leaves out the query string, and the web reset page gets its token after `#`,
  so reset tokens don't reach the logs.
- Reset tokens: 32 random bytes, valid 15 minutes, stored only as an HMAC-SHA256 hash and
  cleared after use. Only one can be active at a time.
- Changing a password doesn't cancel existing login tokens; they last up to 24 hours.
- The `log` mailer writes the recipient and subject but not the reset link. With that
  default, password reset can't be completed.
