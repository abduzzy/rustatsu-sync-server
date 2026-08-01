//! rustatsu-core — hexagon inner: domain, application, driven infrastructure,
//! plus the config loader and the bootstrap composition root.
//!
//! The HTTP API driving adapter (`rustatsu-http-api`) may only depend on
//! `config`, `bootstrap` and `application`; `infrastructure` stays private.

pub mod application;
pub mod bootstrap;
pub mod config;
pub mod domain;

mod infrastructure;
