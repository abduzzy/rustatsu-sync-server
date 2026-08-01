//! Atomic sync (UnitOfWork realization)
//!
//! Generic transaction-bound `dyn` repositories hit sqlx lifetime walls in
//! Rust. Instead, the domain defines coarse-grained atomic-sync ports
//! ([`crate::domain::favourite::port::FavouriteSyncRepository`] and
//! [`crate::domain::history::port::HistorySyncRepository`]) whose `sync_all`
//! methods are implemented by the Postgres adapter as a single
//! `BEGIN` … `COMMIT` across all writes, rolling back on any error.
