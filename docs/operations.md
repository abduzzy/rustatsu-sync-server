# Operations

## Configuration

Defaults come from `configuration/config.yaml`. An environment variable `A__B` overrides
`a.b`. Note the **double** underscore: `JWT_ISS` is ignored, `JWT__ISS` works. The README
lists every variable.

You must set:

| Variable | Why |
|---|---|
| `DATABASE__HOST`, `DATABASE__USERNAME`, `DATABASE__PASSWORD` | Database access; username and password are empty by default |
| `JWT__SECRET` | Signs logins. Startup fails if empty |
| `APPLICATION__HMAC_SECRET` | Protects reset tokens. Startup fails if empty |
| `APPLICATION__HOST=0.0.0.0` | In a container. The default only accepts local connections |
| `APPLICATION__BASE_URL` | Your public address. Used in reset links |

Generate each secret with `openssl rand -base64 32`, then store it and **reuse it**. Don't
generate it inside the start command. A new `JWT__SECRET` signs web users out, and phones
log in again by themselves. A new `APPLICATION__HMAC_SECRET` cancels pending reset links.

For password reset to work, set `MAILER__PROVIDER=smtp` and the other `MAILER__*` values.
Port 465 uses TLS from the start; other ports use STARTTLS. If mail can't be sent, the reason
is in the server log, and the person can simply try again.

**Behind a reverse proxy**, set `APPLICATION__TRUSTED_PROXIES` to its address or range, and
make sure it sends `X-Forwarded-For`. Otherwise all users share one rate limit. List only your
own proxies: a trusted address can claim to be anyone.

`CORS__ALLOWED_ORIGINS` takes a comma-separated list. You only need it if a site on another
address calls this API; the built-in web app doesn't.

The server reads `configuration/config.yaml` from the folder it runs in. If there isn't one,
it uses the copy in the source folder it was built from.

## Upgrading from an older version

This covers updating to 3.0.0 from v1.0.6 or any 2.0.x version. It was tested with a database from
v1.0.6 and one from the published v2.0.9 image: history, favourites and logins were kept.
Changes that affect the owner:

| Before | Now |
|---|---|
| Built-in default secrets | None. Set both, or the server won't start |
| `base.yaml` plus `local.yaml` or `production.yaml` | One `config.yaml` |
| `APP_ENVIRONMENT=production` | Ignored |
| Container listens on `0.0.0.0` | `127.0.0.1` unless you set `APPLICATION__HOST` |
| Default database `kotatsu`, port 3307 | `rustatsu`, port 5432. Set both if you relied on the old ones |
| `GET /` returns `Alive` | Returns the web app. Update health checks that look for the text |

If the old server used the built-in secrets, replace them: they were public.

v1.0.6 and v2.0.0 accepted passwords of 1–7 characters. Logging in now needs at least 8, so
anyone with a shorter password has to reset it by email first.

Steps:

1. Back up the database (below) and note the image tag you're running.
2. Set the variables above.
3. Start the new version. Migrations run by themselves, with a 60-second limit.
4. Check the log for errors, sign in on the web, then sync one phone.

## Backup and restore

```sh
pg_dump -Fc -h HOST -U USER -d DATABASE -f rustatsu.dump
createdb -h HOST -U USER rustatsu_restored
pg_restore -h HOST -U USER -d rustatsu_restored rustatsu.dump
```

Restore into a new database, check it, then point the server at it. The web app's export
is for one reader's library and doesn't replace this.

## Health check

`GET /health` answers `200` when the server can reach its database, otherwise `503`. The image
runs `./rustatsu-sync healthcheck` for this every 30 seconds.

## Accounts that differ only by the case of the email

Older versions could create two accounts for `Reader@…` and `reader@…`. Both keep working if the
email is typed exactly as before; any other spelling opens the older account. This read-only query
lists them:

```sql
SELECT lower(email) AS email, array_agg(email ORDER BY id) AS accounts,
       array_agg((SELECT count(*) FROM history h WHERE h.user_id = u.id) ORDER BY id) AS history_rows
FROM users u GROUP BY lower(email) HAVING count(*) > 1;
```

To merge a pair, export a backup from one on the web page and import it into the other.

## When a sync fails with status 400

Look for the warning `request body refused:` just before it. It never quotes the data.

| Reason in the log | Meaning |
|---|---|
| `it could not be read completely` | The upload was cut off: the phone lost its connection, or a proxy stopped it |
| `the JSON ends too early`, `it isn't valid JSON` | It arrived damaged |
| `a field is missing or has the wrong type, at …` | The app sends something this server doesn't expect (status 422) |

## Large libraries

The app uploads the whole history, or all favourites, in one request each time: about 1.8 KB for
each manga. The server accepts up to 200 MB, which is roughly 110,000 favourites. A proxy in
front of it may have a lower limit of its own; a sync it refuses fails with status 413, and the
app doesn't show why.

## When a sync sends everything back

An upload that matches the stored data is answered with `204` and nothing else. Otherwise the
answer is `200` with the whole list, and the log says why: `sending the full data back,
differences: manga.tags: 25`. It shows field names and row counts, never values.

One `200` after changes elsewhere is normal. So is `manga.tags` after someone opens a manga whose
tags changed at its source: the server keeps the old tags and sends them back. If the same
difference returns on every sync, the phone isn't saving what the server sends.

## When history arrives but favourites don't

They are two separate syncs, and Android decides when each one runs. Favourites may come minutes
later. The **Stats** page shows when each one last arrived with data, by the phone's clock. The app
doesn't show sync errors, so if they never come:

1. In the app's sync settings, the line under **Sync** must name both favourites and history. If
   not, tap it and turn the missing one on.
2. Keep the app open for a few minutes and look for `/resource/favourites` in the server log.
3. If nothing arrives, the reason is on the phone: connect it by USB and look at
   `adb shell dumpsys content` and `adb logcat`.

## When a cover doesn't show

The server stores only the cover's address, and the browser loads the picture from the manga's own
site. When that fails, the web app shows the first letter of the title. Open the address in
`mangas.cover_url` to see why; usually the site has removed the picture. The address changes only
when a phone uploads that manga again with a new one.

## When the app changes

A log warning like `unknown field in sync upload, ignored: history[].manga.new_field` means a
newer app sends something this server doesn't store. Sync keeps working, but that field is
dropped, so check whether the server needs an update. It needs `RUST_LOG` at `warn` or lower.

## Checking for damaged manga IDs

Before 2026-12-26, the web app's remove button could save manga under a rounded ID (G1). This query only reads.
Each row it returns is a damaged copy next to its original; no rows means no damage.

```sql
SELECT bad.id AS rounded_id, good.id AS original_id, good.title
FROM mangas bad
JOIN mangas good
  ON good.id::float8 = bad.id::float8
 AND good.source = bad.source AND good.url = bad.url
WHERE length(rtrim(bad.id::text, '0')) < length(rtrim(good.id::text, '0'));
```

Don't delete the damaged rows by hand: history and favourites may point to them.

## Rollback

Migrations are recorded in the database, and an older version refuses to start if it finds
one it doesn't know. To go back:

1. Stop the server.
2. Restore the backup from before the upgrade into a new database.
3. Start the old image against it.

Anything synced after the upgrade is missing from that backup, but phones still have their
own copies and upload them again.

## Development

```sh
cp .env.example .env    # set DB login and both secrets
cargo run --bin rustatsu-sync
just web-install && just web-dev      # http://127.0.0.1:5173
```

- The server uses the database in `DATABASE__DATABASE_NAME`. `DATABASE_URL` is only for `sqlx-cli`,
  query checks and some tests, and may name a different one.
- `cargo test` needs PostgreSQL and a user that can create databases.
- The sync tests in `core` run only when `DATABASE_URL` is exported in your shell. They create
  and drop their own databases. Also set `SQLX_OFFLINE=true`, unless that database already has
  the tables.
- After changing a checked SQL query, run `just prepare` and commit `.sqlx`. This needs
  `sqlx-cli` 0.9, to match the library: `cargo install sqlx-cli --version ^0.9`.
- `just web-test` runs the web tests.
- `just web-demo` runs the web app with made-up manga, without the server or a database. Vite allows
  one dev server per project, so stop `just web-dev` first.
- CI runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`, and builds and tests
  the web app.
