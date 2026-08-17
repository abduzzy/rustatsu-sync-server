//! Driven adapters. `pub(crate)` — visible only inside this crate (never
//! `pub mod`, so external crates such as `rustatsu-http-api` cannot reach it).
pub(crate) mod backup;
pub(crate) mod mail;
pub(crate) mod postgres;
pub(crate) mod security;
