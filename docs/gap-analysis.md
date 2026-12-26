# Gap analysis

Compared on 2026-12-26, by reading the code:

- Kotlin server: `kotatsu-redo-sync-server` at `0ec77df`
- Android app: `Kotatsu-Redo` at `0da6dc7e8`
- This repository, including uncommitted changes

No tests were run for this review. Items fixed since then are listed under [Fixed](#fixed).

## Result

**No Kotlin endpoint is missing**, including all five that the app calls. What remains is
different behaviour, plus defects in code added since.

No known gaps remain.

## Fixed

- **G1 (2026-12-26). IDs.** The web app rounded IDs above 2^53, then uploaded the whole library
  to remove one item. It now uses `/api/v1`, with text IDs and single-row deletes.
  [operations.md](operations.md#checking-for-damaged-manga-ids) has a read-only check for
  damage done earlier.
- **G2 (2026-12-26). Progress.** A finished manga showed 1%. It now shows 100%, and unknown
  progress shows as "Unknown".
- **G9 (2026-12-26). Configuration path.** The container image exited at startup because it
  looked for `config.yaml` in the source folder. It now looks in the working directory first.
  Confirmed by building and starting the image before and after the change.
- **G10 (2026-12-26). CORS variable.** Setting `CORS__ALLOWED_ORIGINS` stopped startup. It now
  accepts a comma-separated list.
- **G3 (2026-12-26). Rate limits.** The limiter counted the client's port as well as its
  address, so each connection started from zero. It now counts by address (IPv6 by /64),
  forgets idle clients, and supports trusted proxies.
- **G4 (2026-12-26). Favourites coming back.** Phones can no longer undo a newer web change to
  history, favourites or categories. The web app sets this protection when
  it removes or restores something.
- **G5 (2026-12-26). Long text.** Manga, tag and category text is shortened to its column size
  instead of failing the sync.
- **G6 (2026-12-26). Blank errors.** Every error response now has readable text.
- **G7 (2026-12-26). Trimmed password.** Reset no longer trims the new password.
- **G8 (2026-12-26). Email.** Messages have text and HTML versions, port 465 works, and mail is
  sent in the background. If sending fails, the unused link is cleared so a retry works.
  Shutdown waits up to 8 seconds for mail still being sent.
- **G11 (2026-12-26). Skipped tests.** CI sets `DATABASE_URL`, and those tests now fail rather
  than skip if the database can't be used.
- **G12 (2026-12-26). Compose file.** Image name, variable names and required secrets corrected.
- **G13 (2026-12-26). Address ending in a slash.** Login, sync and password reset returned `404`
  with a blank message. Extra slashes are now ignored.
- **G14 (2026-12-26). Large page numbers.** The app sends `page` as 32-bit, but the server read
  16-bit, so one value above 32,767 rejected the whole history upload. It's now capped.
- **G15 (2026-12-26). Email case.** `Reader@…` and `reader@…` became two accounts. Case is now
  ignored. Existing pairs still work separately.
- **G16 (2026-12-26). Password reset on the web.** Added pages to ask for a link and choose a new
  password. The emailed page was also blank in Chrome when the app wasn't installed.
- **G17 (2026-12-26). Reset token in the log.** The request log included the emailed link's token.
- **G18 (2026-12-26). Checks.** Added `/health`, a container health check, web tests, and a CI job
  that builds and tests the web app.
- **G19 (2026-12-26). Repeated full replies.** One title longer than its column made the server send
  the whole history back, although nothing had changed. Shortened text now counts as matching.
- **G20 (2026-12-26). Upload limit.** 50 MB was enough for about 28,000 favourites. Sync uploads may
  now be 200 MB.
- **G21 (2026-12-26). Unexplained sync failures.** The log now says why an upload was refused, and
  what differed when everything is sent back.

## Tried with a real phone

On 2026-12-26, one phone synced 6,882 history entries and 19,692 favourites in 31 categories. The
first two history uploads were cut off by the phone after about a second; later ones worked. The
cause wasn't found. Favourites arrived well after the first history sync.

## Already matching Kotlin

Single-transaction sync, deadlock retry, `204` for identical data, "newer history wins",
Argon2id settings, one active reset link at a time, and the 15-minute reset expiry.

## Accepted differences

MD5 password upgrades aren't supported, because no accounts come from the Kotlin server.
The others are in [design.md](design.md#differences-from-kotlin-that-are-deliberate).
