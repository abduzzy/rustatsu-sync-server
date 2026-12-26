# Rustatsu Sync Server

A self-hosted sync server for the [Kotatsu-Redo](https://github.com/Kotatsu-Redo/Kotatsu-Redo) Android
manga reader, with a web app for your history and favourites. It is a Rust and PostgreSQL port of
the Kotlin [kotatsu-syncserver](https://github.com/KotatsuApp/kotatsu-syncserver), and also a
personal project for learning Axum and the Rust ecosystem.

- Works with the app as it is: enter your server's address in the app's sync settings.
- One program and a PostgreSQL database. The web app is built in.
- Sync uploads up to 200 MB, for large libraries.

## Documentation

See [docs/](docs/README.md) for requirements, architecture, API design, operations and known
gaps. Read [Upgrading](docs/operations.md#upgrading-from-an-older-version) before updating an existing
server.

## Tech Stack

- Language: Rust
- Web Framework: Axum
- Database: PostgreSQL
- Security: Argon2id for password hashing
- Architecture: Hexagonal / Clean Architecture in a two-crate workspace:
  - `rustatsu-core`: domain, application (usecases + inbound ports) and infrastructure (PostgreSQL adapters, security, mailer)
  - `rustatsu-http-api`: Axum web layer (controllers, middlewares, DTOs); binary `rustatsu-sync`

## Differences from the Kotlin server

> [!WARNING]
> The configuration isn't compatible with the original server, and there is no tool to move its MySQL data here.

- PostgreSQL instead of MySQL/MariaDB.
- A web app, with import and export of the app's backup files.
- Fewer database queries for each sync.
- No built-in secrets: the server doesn't start until you set `APPLICATION__HMAC_SECRET` and
  `JWT__SECRET`.
- New passwords are 8 to 32 characters.

The [API differences](docs/design.md#differences-from-kotlin-that-are-deliberate) are in the docs.

## Usage

The easiest way to run Rustatsu is using Docker. You can pull the image directly from Docker Hub:

```sh
docker pull abduzzy/rustatsu-sync:latest
```

Generate two secrets with `openssl rand -base64 32`, save them, and reuse them every time
you recreate the container. Then run:

```sh
docker run -d \
  --name rustatsu-sync \
  -p 8000:8000 \
  -e DATABASE__HOST=your_db_host \
  -e DATABASE__PORT=5432 \
  -e DATABASE__USERNAME=postgres \
  -e DATABASE__PASSWORD=password \
  -e DATABASE__DATABASE_NAME=rustatsu \
  -e APPLICATION__PORT=8000 \
  -e APPLICATION__HOST=0.0.0.0 \
  -e APPLICATION__BASE_URL=http://127.0.0.1:8000 \
  -e APPLICATION__RUN_MIGRATION=true \
  -e APPLICATION__HMAC_SECRET=your_saved_hmac_secret \
  -e JWT__SECRET=your_saved_jwt_secret \
  -e RUST_LOG=info \
  abduzzy/rustatsu-sync:latest
```

### Use Docker Compose

You can use the provided [docker-compose.yaml](https://raw.githubusercontent.com/kido1611/rustatsu-sync-server/refs/heads/main/docker-compose.yaml) file to start using rustatsu.

```yaml docker-compose.yaml
services:
  rustatsu:
    image: abduzzy/rustatsu-sync:latest
    ports:
      - "8000:8000"
    environment:
      - DATABASE__HOST=postgresql
      - DATABASE__PORT=5432
      - DATABASE__USERNAME=postgres
      - DATABASE__PASSWORD=password
      - DATABASE__DATABASE_NAME=rustatsu
      - APPLICATION__PORT=8000
      - APPLICATION__HOST=0.0.0.0
      - APPLICATION__BASE_URL=http://127.0.0.1:8000
      # - APPLICATION__ALLOW_REGISTRATION=true
      # - APPLICATION__RUN_MIGRATION=true
      #
      # Required. Put both in a `.env` file next to this one, generated with
      # `openssl rand -base64 32`. Keep them the same between restarts.
      - APPLICATION__HMAC_SECRET=${APPLICATION__HMAC_SECRET:?set it in .env}
      - JWT__SECRET=${JWT__SECRET:?set it in .env}
      # - JWT__ISS=rustatsu
      # - JWT__AUD=rustatsu
      #
      # Behind a reverse proxy, set its address so rate limits work per person.
      # - APPLICATION__TRUSTED_PROXIES=172.16.0.0/12
      - RUST_LOG=warn
    restart: always
    depends_on:
      - postgresql
  postgresql:
    image: postgres:17.3-alpine3.20
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      POSTGRES_DB: rustatsu
    restart: unless-stopped
    volumes:
      - "pgdata:/var/lib/postgresql/data"
volumes:
  pgdata:
```

### Configuration

The app loads defaults from `configuration/config.yaml`. All secrets and
environment-specific values are supplied via environment variables using
`__` as the nested-key separator (e.g., `DATABASE__HOST` → `database.host`).

| Variable | Description | Default |
|---|---|---|
| `DATABASE__HOST` | PostgreSQL host | `127.0.0.1` |
| `DATABASE__PORT` | PostgreSQL port | `5432` |
| `DATABASE__USERNAME` | Database user | *(empty — required)* |
| `DATABASE__PASSWORD` | Database password | *(empty — required)* |
| `DATABASE__DATABASE_NAME` | Database name | `rustatsu` |
| `APPLICATION__PORT` | Server port | `8000` |
| `APPLICATION__HOST` | Server host | `127.0.0.1` |
| `APPLICATION__BASE_URL` | Public base URL for email links | `http://127.0.0.1:8000` |
| `APPLICATION__TRUSTED_PROXIES` | Reverse proxy addresses or CIDR ranges, separated by commas. Needed for correct rate limits behind a proxy | *(empty)* |
| `APPLICATION__ALLOW_REGISTRATION` | Allow user registration | `true` |
| `APPLICATION__RUN_MIGRATION` | Auto-run migrations on start | `true` |
| `APPLICATION__HMAC_SECRET` | **Required.** HMAC secret for token hashing | *(empty — required)* |
| `JWT__SECRET` | **Required.** JWT signing secret | *(empty — required)* |
| `JWT__ISS` | JWT issuer | `rustatsu` |
| `JWT__AUD` | JWT audience | `rustatsu` |
| `MAILER__PROVIDER` | Mailer provider (`log` or `smtp`) | `log` |
| `MAILER__HOST` | SMTP host | *(empty)* |
| `MAILER__PORT` | SMTP port | `587` |
| `MAILER__USERNAME` | SMTP username | *(empty)* |
| `MAILER__PASSWORD` | SMTP password | *(empty)* |
| `MAILER__FROM` | Sender email address | *(empty)* |
| `MAILER__USE_TLS` | Encrypt SMTP: implicit TLS on port 465, STARTTLS on others | `true` |
| `CORS__ALLOWED_ORIGINS` | Allowed CORS origins, separated by commas. The built-in web app doesn't need this | `https://rustatsu.abdusy.dev` |
| `RUST_LOG` | Logging level (`error`, `warn`, `info`, `debug`) | `warn` |

The `log` mailer only writes the recipient and subject to the log, so nobody receives a password
reset email. Set `MAILER__PROVIDER=smtp` and the other `MAILER__*` values to send real ones.

### Project layout

```
crates/
  core/       # rustatsu-core: domain, application (usecases + inbound ports), infrastructure
  http-api/   # rustatsu-http-api: Axum web layer + rustatsu-sync binary
configuration/
  config.yaml        # shared defaults (secrets must be provided via env vars)
migrations/          # sqlx migrations
web/                 # Vue 3 + Nuxt UI SPA (embedded into the binary)
```

## Web UI

The server ships a web interface for browsing and managing your library. It is a Vue 3
single-page app built with [Nuxt UI](https://ui.nuxt.com) and served by the same program, so
there is nothing extra to deploy. It has its own API under `/api/v1`; the app's sync endpoints
are separate and unchanged.

### Features

- **History:** newest first, with reading progress and chapter counts. Search it and remove
  entries.
- **Favourites:** by category, with pinned manga marked. Search them, show only those you haven't
  started, and remove entries.
- **Categories and Stats:** an overview of your categories, the latest syncs, reading
  progress, months, tags, sources, authors and favourites you haven't started.
- **Manga details:** your progress, reading dates and categories, plus the cover, author, rating,
  status, tags and a link to the original page.
- **Backup:** export a `.bk.zip` the Kotatsu app can restore, or import one after a preview. It
  covers history, categories and favourites.
- **Settings:** change your password, and choose whether this browser shows 18+ manga.
- **Password reset** by email.
- Works on phones and desktops, in light and dark mode. Lists load 60 manga at a time.

What you remove or import here reaches your phones at their next sync.

### Dev workflow

Run the API server (against your configured PostgreSQL):

```sh
cargo run
```

In a second terminal, start the Vite dev server (proxies all requests to
`http://127.0.0.1:8000`, so the SPA and API share an origin):

```sh
npm --prefix web run dev
```

Open http://127.0.0.1:5173. Editing a file hot-reloads the SPA; API calls are
forwarded to the running Rust server.

### Demo

To try the web app without the Rust server or a database, run it with made-up manga:

```sh
npm --prefix web install
npm --prefix web run demo
```

Open the address it prints and sign in with any email and password. In the terminal, press `s` and
Enter to sync a made-up phone, or `x` and Enter to start over. Nothing is saved. Export gives a
placeholder file, and any chosen `.zip` counts as a sample backup.

### Production build

The built SPA is embedded into the `rustatsu-sync` binary via `rust-embed`, so
the container image stays a single `distroless/static` image with no extra
files.

```sh
npm --prefix web run build
cargo build --release
```

> If the frontend has not been built, `cargo build`/`cargo test` still work:
> a stub `web/dist/index.html` is generated (via `crates/http-api/build.rs`)
> so no Node installation is required to build or test the server.

`just` shortcuts:

```sh
just web-install   # npm install
just web-dev       # Vite dev server (needs the API running on :8000)
just web-demo      # try the web app with made-up manga
just web-build     # build web/dist
just web-test      # run the web tests
just build         # web-build + cargo build --release
```

Page addresses such as `/history`, `/settings` and `/manga/{id}` return the web app when a browser
opens them. The same addresses without `Accept: text/html` belong to the API.

## License

This project is licensed under the GNU General Public License v3.0.

- Original Project: [kotatsu-syncserver](https://github.com/KotatsuApp/kotatsu-syncserver) (GPL-3.0)
