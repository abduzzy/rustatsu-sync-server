# Backup format

Based on `backups/` in the Kotatsu-Redo source at commit `0da6dc7e8`.

## File

A ZIP named like `kotatsu_20261226-1430.bk.zip`. Entries have no extension, and each one
holds a UTF-8 JSON array.

| Entry | Contents | Export | Import |
|---|---|---|---|
| `index` | One object: `app_id`, `app_version`, `created_at` | Yes | Date shown in the preview |
| `history` | History, each with its manga | Yes | Yes |
| `categories` | Categories | Yes | Yes |
| `favourites` | Favourites, each with its manga | Yes | Yes |
| `settings`, `reader_grid`, `bookmarks`, `sources`, `scrobbling`, `statistics`, `saved_filters` | App-only data | No | Skipped, with a notice |

The app restores whichever entries are present, so a file with only the first four works.
It processes entries in file order. Write them in the order above so categories exist
before favourites.

## Fields

All times are in milliseconds. Fields with a default may be missing from a file.

**History:** `manga_id`, `created_at`, `updated_at`, `chapter_id`, `page`, `scroll`,
`percent` (default -1), `chapters` (default 0), `manga`

**Category:** `category_id`, `created_at`, `sort_key`, `title`, `order` (default `NEWEST`),
`track` (default true), `show_in_lib` (default true)

**Favourite:** `manga_id`, `category_id`, `sort_key` (default 0), `pinned` (default false),
`created_at`, `manga`

**Manga:** `id`, `title`, `alt_title`, `url`, `public_url`, `rating` (default: the app's
"unknown" value), `nsfw` (default false), `content_rating`, `cover_url`, `large_cover_url`,
`state`, `author`, `source`, `tags`

**Tag:** `id`, `title`, `key`, `source`, `pinned` (default false)

### Different from the sync JSON

- Manga and tags use `id`, not `manga_id` and `tag_id`.
- There is no `deleted_at`. Backups hold live rows only.
- IDs are JSON numbers, because the app expects them. The server reads and writes them as
  64-bit integers, and the browser never parses the file.
- The app writes and accepts `NaN` and infinity, which aren't valid JSON. Import treats
  them, and `null`, as a missing value and uses the default (0 for `scroll`).

## Export rules

- Include only the signed-in user's live rows.
- Leave out favourites whose category is deleted, since the app couldn't show them.
- Use Kotatsu-Redo's `app_id` and `app_version` in `index`. The app reads only the date.

## Import rules

Import merges. It never deletes, and it runs in one transaction.

| Case | Result |
|---|---|
| Not on the server | Added |
| History on both | The newer `updated_at` wins |
| Favourite on both | Server copy kept |
| Deleted on the server, present in the file | Restored, with its original dates |
| Category with the same ID, and the same title or creation time | The same category, renamed or not; server copy kept |
| Any other category | Matched by title; its favourites follow |
| No title match, but its ID is taken | Added with a new ID; its favourites follow |
| Favourite whose category is missing from the file, and missing or deleted on the server | Skipped and counted |
| Manga already on the server | Server copy kept, because all users share it |

Rows added or restored get `web_changed_at` set to the import time, so an older phone
deletion can't remove them. Phones receive the result at their next sync.

When history was deleted on the server, the newer of the two reading positions is restored.

New category IDs start 1,000 above the highest existing one, so they don't clash with a
category just created on a phone. They must fit in 32 bits, because the app reads them as
`Int`.

### Limits

- 50 MB upload and 200 MB unzipped, counted while reading rather than taken from the
  ZIP's own headers.
- Only the entry names above are read, ignoring case as the app does. Names that differ only
  by case are rejected. Nothing is written to disk.
- Two backups are handled at a time, because a large one can use a few hundred MB of memory.
  Others wait.
- A broken `history`, `categories` or `favourites` entry rejects the whole file.
