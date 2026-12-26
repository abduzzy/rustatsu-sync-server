# 0005. Separate API for the web app

**Status:** Accepted

## Context

The web app uses the phone's sync endpoints. Their 64-bit IDs lose precision in JavaScript, and removing one item means uploading everything.

## Decision

Add `/api/v1` for the web app with IDs as text and single-row deletes. Leave the sync endpoints unchanged.

## Consequences

- IDs stay exact, and a browser bug can't damage a whole library.
- The web API can change without affecting phones. It is paged, for example, while the app needs its
  whole library in one response.
- Two sets of JSON types to maintain.
- Rejected: a JavaScript parser with big-number support. It would fix the IDs but keep the risky full upload.
