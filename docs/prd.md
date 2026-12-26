# Product requirements

## Summary

Rustatsu Sync is a self-hosted sync server for the Kotatsu-Redo Android manga reader.
It is a Rust and PostgreSQL port of the Kotlin sync server, plus a web app for viewing
and managing the same data.

## Users

- **Reader:** uses the Android app on one or more devices and wants the same history
  and favourites on each. May also want to see them in a browser.
- **Server owner:** runs the container, controls who can register, and handles upgrades
  and database backups.

The server already has users, so every change has to work with existing data and with
the app version they have installed.

## Goals

1. The Android app works with this server without changes to the app.
2. Sync never loses data because of a partial write or an out-of-date device.
3. Readers can view and manage history and favourites in a browser.
4. Readers can move data in and out using the app's own backup files.
5. One small container plus PostgreSQL is enough to run it.

## Requirements

### Sync (available)

- S1. Register or log in with email and password in one step.
- S2. Sync history, and favourites with their categories.
- S3. Reset a forgotten password by email.
- S4. Limit request rates on login, password reset and data endpoints. *Available.*
- S5. The owner can turn off registration.

### Web app

- W1. Log in with the same account. *Available.*
- W2. Browse and search history, with reading progress. *Available.*
- W3. Browse favourites by category. *Available.*
- W4. View manga details and open the source page. *Available.*
- W5. Remove an item from history or from a category. *Available.*
- W6. A web removal or restore isn't undone by older data on a phone. *Available.*
- W7. Export a `.bk.zip` that the app can restore. *Available.*
- W8. Import an app backup, with a preview and a confirmation step. *Available.*
- W9. On import, name the sections in the file that are being skipped. *Available.*
- W10. See categories and reading statistics. *Available.*
- W11. Change the password while signed in. *Available.*
- W12. Hide 18+ manga in one browser without removing anything. *Available.*
- W13. Stay fast with a large library: lists load one page at a time. *Available.*
- W14. See when history and favourites last synced. *Available.*
- W15. See your own progress, reading dates and categories on a manga's page. *Available.*
- W16. Find favourites that aren't in the history yet. *Available.*
- W17. See the most read tags, and the history for one tag. *Available.*
- W18. See how many chapters a manga has and whether it is still ongoing. *Available.*

### Constraints

- C1. Existing sync endpoints keep their paths and JSON format.
- C2. Database migrations only add to the schema.
- C3. Upgrading doesn't force anyone to sign in again. This needs the owner to keep the
  same `JWT__SECRET`.
- C4. New passwords are 8–32 characters.

## Out of scope

- Reading manga in the browser.
- Backing up bookmarks, app settings, sources, trackers, statistics or saved filters.
  The app never sends them to a sync server. Storing whole backup files was also considered and
  declined ([ADR 0006](adr/0006-backup-scope.md)).
- Migrating accounts from the Kotlin server's MySQL database.
- Editing categories or favourites order on the web.
- Changes to the Android app.

## Done when

- The app syncs in both directions against the new version using existing accounts.
- A web removal is still in effect after a phone with older data syncs.
- A web export restores in the app, and an app backup imports on the web, with history,
  categories and favourites matching.
- No 64-bit ID changes value on any path through the web app.
