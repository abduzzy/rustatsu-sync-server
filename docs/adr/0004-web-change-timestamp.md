# 0004. Protect web changes with a timestamp

**Status:** Accepted

## Context

The app uploads its whole library each time, and favourites carry no last-changed time. A phone with old data therefore undoes web removals and imports. The app can't be changed.

## Decision

Add `web_changed_at` to history, favourites and categories. An upload may change whether a row is deleted only if it is newer than the last web change. Full rules are in [design.md](../design.md#web-changes).

## Consequences

- Rows never touched on the web behave exactly as before.
- No change to the app or its JSON.
- Two phones can still overwrite each other's favourites, as they do today.
- Undoing a deletion on the phone keeps the original dates, so it can't bring back a row that was also removed on the web. Adding the manga again does.
- Rejected: always preferring deletions, which would break undo between phones.
- Rejected: changing `created_at` on web edits, which would alter dates and sorting in the app.
