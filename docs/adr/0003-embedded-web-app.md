# 0003. Embed the web app in the server binary

**Status:** Accepted (recorded later; already in the code)

## Context

The server ships as one small container. A separately hosted web app would need its own deployment and CORS setup.

## Decision

Build a Vue 3 and Nuxt UI single-page app and compile it into the binary with `rust-embed`.

## Consequences

- One image to deploy, and the web app and API always match.
- Same origin, so CORS isn't needed.
- Release builds need Node. Plain Rust builds use a placeholder page.
- The login token is in `localStorage`, so a script injection bug could expose it.
