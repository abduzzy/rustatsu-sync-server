# Documentation

| Document | What it covers |
|---|---|
| [prd.md](prd.md) | Who the product is for, what it must do, what it won't do |
| [architecture.md](architecture.md) | Crates, layers, request flow, deployment shape |
| [design.md](design.md) | HTTP API, sync rules, database, web API |
| [backup-format.md](backup-format.md) | The app's `.bk.zip` format and the import/export rules |
| [operations.md](operations.md) | Configuration, upgrading, backup, rollback, development |
| [gap-analysis.md](gap-analysis.md) | Differences from the Kotlin server and known defects |
| [releases/](releases/README.md) | Release notes, and how to make a release |
| [adr/](adr/) | Decisions and the reasons behind them |
| [archive/](archive/README.md) | Superseded plans and reviews |

Sections marked **Planned** describe agreed work that is not in the code yet.
Everything else describes the code as of 2026-12-26.

The older feature specs are still in [`spec/`](../spec/). Where they disagree with
these documents, these documents win.
