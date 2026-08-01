# Rustatsu Sync Server

A Rust-based port of the Kotatsu sync server, originally written in Kotlin.
This project serves as a personal deep dive into the Axum framework and the Rust ecosystem, with implementing Clean Architecture principles.

- kotatsu-syncserver: [https://github.com/KotatsuApp/kotatsu-syncserver](https://github.com/KotatsuApp/kotatsu-syncserver)

## Tech Stack

- Language: Rust
- Web Framework: Axum
- Database: PostgreSQL
- Security: Argon2id for password hashing
- Architecture: Hexagonal / Clean Architecture in a two-crate workspace:
  - `rustatsu-core`: domain, application (usecases + inbound ports) and infrastructure (PostgreSQL adapters, security, mailer)
  - `rustatsu-http-api`: Axum web layer (controllers, middlewares, DTOs); binary `rustatsu-sync`

## Changes

> [!WARNING]
> Incompatible with the original Kotatsu configuration.

1. Database migration: switched to PostgreSQL (Kotatsu uses MySQL/MariadB).
2. Security update: ~~user password are hashed using Argon2id (Kotatsu uses MD5)~~.
3. Performance optimization: refactored the manga saving logic to reduce database overhead.
   Used HashMaps and HashSets to deduplicate data before execution, the system significantly reduces query usage and improves overall query time.
4. Secret handling: no secrets are committed to the repository. `APPLICATION__HMAC_SECRET` and
   `JWT__SECRET` are **required** — the server refuses to start with an empty value or with the
   well-known defaults that shipped in older versions.
5. Configuration: a single `configuration/config.yaml` provides defaults; all secrets and
   environment-specific values are supplied via environment variables.

## Usage

The easiest way to run Rustatsu is using Docker. You can pull the image directly from Docker Hub:

```sh
docker pull abduzzy/rustatsu-sync:latest
```

then run with:

```sh
docker run -d \
  --name rustatsu-sync \
  -p 8080:8080 \
  -e DATABASE__HOST=your_db_host \
  -e DATABASE__PORT=5432 \
  -e DATABASE__USERNAME=postgres \
  -e DATABASE__PASSWORD=password \
  -e DATABASE__DATABASE_NAME=rustatsu \
  -e APPLICATION__PORT=8000 \
  -e APPLICATION__HOST=0.0.0.0 \
  -e APPLICATION__BASE_URL=http://127.0.0.1:8000 \
  -e APPLICATION__RUN_MIGRATION=true \
  -e APPLICATION__HMAC_SECRET=$(openssl rand -base64 32) \
  -e JWT__SECRET=$(openssl rand -base64 32) \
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
      # - APPLICATION__RUN_MIGRATION=TRUE
      #
      # Required: HMAC secret can be generated with: `openssl rand -base64 32`
      # - APPLICATION__HMAC_SECRET=<your-hmac-secret>
      #
      # Required: JWT signing secret
      # - JWT__SECRET=<your-jwt-secret>
      # - JWT_ISS=rustatsu
      # - JWT_AUD=rustatsu
      - RUST_LOG=info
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
| `MAILER__USE_TLS` | Use STARTTLS for SMTP | `true` |
| `CORS__ALLOWED_ORIGINS` | Allowed CORS origins (repeatable) | `https://rustatsu.abdusy.dev` |
| `RUST_LOG` | Logging level (`error`, `warn`, `info`, `debug`) | `warn` |

> **C1**: `APPLICATION__HMAC_SECRET` and `JWT__SECRET` are mandatory. The server
> aborts at startup when they are empty.
> **C3**: the `log` mailer is the default — it logs `to` + `subject` only (never
> the body). Use `MAILER__PROVIDER=smtp` in production with a real SMTP provider.

### Project layout

```
crates/
  core/       # rustatsu-core: domain, application (usecases + inbound ports), infrastructure
  http-api/   # rustatsu-http-api: Axum web layer + rustatsu-sync binary
configuration/
  config.yaml        # shared defaults (secrets must be provided via env vars)
migrations/          # sqlx migrations
```

## License

This project is licensed under the GNU General Public License v3.0.

- Original Project: [kotatsu-syncserver](https://github.com/KotatsuApp/kotatsu-syncserver) (GPL-3.0)
