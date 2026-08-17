# 0006. Back up only what the server stores

**Status:** Accepted

## Context

App backups have eleven sections. The app syncs only history, categories and favourites.

## Decision

Read and write the app's own `.bk.zip`, limited to those three sections plus `index`. Import merges, shows a preview first, and names skipped sections.

## Consequences

- Files work in both directions with the app.
- A web export doesn't replace a full app backup, and the web app has to say so.
- Rejected: storing the other sections. The app would never update them, and settings and tracker data can be sensitive.
