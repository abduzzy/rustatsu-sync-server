# 0002. Hexagonal layout in two crates

**Status:** Accepted (recorded later; already in the code)

## Context

The earlier four-crate layout duplicated types, and business rules were hard to test apart from HTTP and SQL.

## Decision

Keep domain, usecases and adapters in `rustatsu-core`, with adapters private. Keep everything HTTP in `rustatsu-http-api`.

## Consequences

- The compiler prevents controllers from reaching the database directly.
- The web API and backup features can reuse the usecase layer.
- Small features touch several files.
