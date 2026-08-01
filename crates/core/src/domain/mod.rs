//! HEXAGON INNER — domain entities, outbound port traits and domain errors.
//!
//! This module depends on nothing internal: only `anyhow`, `async-trait` and
//! `thiserror`. Driven adapters (`crate::infrastructure`) implement the port
//! traits declared here.

pub mod category;
pub mod error;
pub mod favourite;
pub mod history;
pub mod manga;
pub mod manga_tag;
pub mod notification;
pub mod security;
pub mod tag;
pub mod transaction;
pub mod user;
