# mysql-transfer-rs

Native Rust re-implementation of the Python `mysql-transfer` tool, with a
SwiftUI macOS frontend.

- **Plan 1** — Rust core (`transfer-core`) + CLI (`transfer-cli`).
- **Plan 2** — UniFFI binding crate + SwiftUI macOS app.

Built task-by-task from the specs/plans in the sibling `transfer-db` repo
(`docs/superpowers/`).
