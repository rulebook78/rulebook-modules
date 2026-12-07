# Contributing

1. Pick an issue (see `docs/ISSUES.md`) and comment before starting.
2. Branch from `main`. Use Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `ci:`, `chore:`).
3. Before opening a pull request, run:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
cargo test --workspace
```

4. Write `Closes #<issue>` in the pull request.

## Adding a module

- One crate per module under `contracts/`, implementing `ComplianceModule`.
- Key all state by token. Authenticate the bound compliance contract in every hook that writes.
- Decide and test the behaviour for `Forced` and `Recovery` transfers.
- Give each rejection reason its own error code in `contracts/shared`.
- Add a page under `docs/modules/` with the not-legal-advice notice.

Never commit keys, seed phrases or `.env` files. Use testnet or local networks only.
