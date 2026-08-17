# Config Refactor Spec

## Goal

Replace the current multi-file `figment`-based config system with a single-file `config`-crate approach, using environment variables for overrides.

## Background

The current system uses 3 YAML files (`base.yaml`, `local.yaml`, `production.yaml`) loaded via `figment` (unmaintained) with layered merging. Env vars use `__` as a nested-key separator. The `APP_ENVIRONMENT` var selects which env YAML to load, and `APP_CONFIG_DIR` locates the config directory.

This is over-engineered for the project's needs and relies on an unmaintained dependency.

## Changes

### 1. Replace `figment` with `config` crate

| File | Change |
|------|--------|
| `Cargo.toml` (workspace) | Remove `figment = "0.10.19"`, add `config = "0.15"` |
| `crates/core/Cargo.toml` | Replace `figment` dep with `config` |
| `crates/http-api/Cargo.toml` | Remove `figment.workspace = true` |

### 2. Consolidate 3 YAML files into 1

Delete: `configuration/base.yaml`, `configuration/local.yaml`, `configuration/production.yaml`

Create: `configuration/config.yaml`

```yaml
database:
  username: ""
  password: ""
  database_name: rustatsu
  host: 127.0.0.1
  port: 5432
application:
  port: 8000
  host: 127.0.0.1
  allow_registration: true
  run_migration: true
  hmac_secret: ""
  base_url: "http://127.0.0.1:8000"
jwt:
  secret: ""
  iss: rustatsu
  aud: rustatsu
mailer:
  provider: log
  host: ""
  port: 587
  username: ""
  password: ""
  from: ""
  use_tls: true
cors:
  allowed_origins:
    - https://rustatsu.abdusy.dev
```

Secrets are empty by default — `guard_secrets()` rejects empty values at startup, requiring them via env vars.

### 3. Rewrite `crates/core/src/config.rs`

- Remove `figment` imports, `Environment` enum, `APP_ENVIRONMENT` / `APP_CONFIG_DIR` logic
- Use `config::Config::builder()` with `File::new(path, FileFormat::Yaml)` and `Environment::default().separator("__")`
- Keep the same `Config` structs and `guard_secrets()` logic
- `Config::new()` signature: `Result<Self, anyhow::Error>`
- Remove the `KNOWN_DEFAULT_*` constants (`KNOWN_DEFAULT_DB_USER`, `KNOWN_DEFAULT_DB_PASS`, `KNOWN_DEFAULT_JWT_SECRET`, `KNOWN_DEFAULT_HMAC_SECRET`) — the config file no longer ships default secrets, so the empty-value guard in `guard_secrets()` is sufficient
- Use `settings.try_deserialize()` for deserialization (not `try_into()`)

### 4. Keep `__` as env var separator

The `config` crate's `Environment` source with `__` separator correctly maps env vars to struct fields with underscores:

| Env Var | Maps to |
|---------|---------|
| `DATABASE__HOST` | `database.host` |
| `APPLICATION__HMAC_SECRET` | `application.hmac_secret` |
| `JWT__SECRET` | `jwt.secret` |

Using `_` as separator would break fields like `hmac_secret` (splits to `application.hmac.secret` instead of `application.hmac_secret`).

### 5. Remove `APP_ENVIRONMENT` and `APP_CONFIG_DIR`

- No more environment selection logic
- No more config directory env var
- Config file path is hardcoded to `configuration/config.yaml` (relative to compile-time manifest dir)

### 6. Update all downstream files

| File | Changes |
|------|---------|
| `.env` | Keep `DATABASE__DATABASE_NAME` format |
| `.env.example` | Keep `APPLICATION__HMAC_SECRET` / `JWT__SECRET` format, remove `APP_ENVIRONMENT` / `APP_CONFIG_DIR` |
| `docker-compose.yaml` | Keep `__` env var format, remove `APP_CONFIG_DIR` |
| `Containerfile` | Keep `__` env var format, remove `APP_CONFIG_DIR`, copy single `config.yaml` |
| `.dockerignore` | Remove `configuration/local.yaml` entry |
| `.github/workflows/ci.yaml` | Keep `__` env var format, add `APPLICATION__HMAC_SECRET` / `JWT__SECRET` for tests |
| `.github/workflows/build.yaml` | Keep `__` env var format, add `APPLICATION__HMAC_SECRET` / `JWT__SECRET` for tests |
| `README.md` | Update config table and examples |
| `CODE_REVIEW.md` | Mark C1, M8, L16, L17 as resolved |
| `HEXAGONAL_REWRITE_PLAN.md` | Update config references |
| `GAP_ANALYSIS.md` | Update config references |

### 7. Update tests in `config.rs`

- Update `base_config()` helper to use new loading path
- Set test secrets in `base_config()` (config.yaml has empty secrets)
- Remove tests that test `APP_ENVIRONMENT` / `APP_CONFIG_DIR` behavior (no longer applicable)

## Acceptance Criteria

1. `cargo build` succeeds with `config` crate replacing `figment`
2. `cargo test` passes (config tests updated)
3. Single `configuration/config.yaml` exists; old YAML files deleted
4. App starts with env vars providing all required secrets
5. App refuses to start when `APPLICATION__HMAC_SECRET` or `JWT__SECRET` is empty
6. No references to `figment`, `APP_ENVIRONMENT`, `APP_CONFIG_DIR`, or old YAML files remain in source code

## Risks

- **Integration tests need env vars**: The `local.yaml` previously provided dev secrets. Now tests need `APPLICATION__HMAC_SECRET` and `JWT__SECRET` env vars set (handled in CI workflows).
- **`config` crate v0.15 API**: Verified that `Environment::default().separator("__")` and `File::new(path, FileFormat::Yaml)` work correctly.</think>Now let me run the full build and all core tests one more time to confirm everything is clean










<tool_call>bash
<arg_key>command</arg_key>
<arg_value>cargo build 2>&1 | tail -5 && cargo test -p rustatsu-core --lib 2>&1 | tail -5
