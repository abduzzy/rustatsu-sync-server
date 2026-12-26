//! HEXAGON INNER — inbound port traits, usecase implementations, DTOs and the
//! application error type. Depends only on `crate::domain` (+ chrono, secrecy,
//! thiserror, tracing).

pub mod backup;
pub mod category;
pub mod error;
pub mod favourite;
pub mod history;
pub mod library;
pub mod manga;
pub mod manga_tag;
pub mod sync;
pub mod tag;
pub mod text;
pub mod user;
