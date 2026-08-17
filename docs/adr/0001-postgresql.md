# 0001. Use PostgreSQL

**Status:** Accepted (recorded later; already in the code)

## Context

The Kotlin server uses MySQL or MariaDB. This port was a fresh start with no need to share a database.

## Decision

Use PostgreSQL through sqlx, with SQL checked at compile time.

## Consequences

- Upserts, transactions and schema changes are well supported.
- Kotlin server databases can't be used directly. No migration is planned.
- The `.sqlx` folder has to be regenerated when queries change.
