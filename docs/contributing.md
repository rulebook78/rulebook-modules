# Contributing to rulebook-modules

Thanks for helping. Rulebook takes part in the [Stellar Wave](https://www.drips.network/wave/stellar) on
Drips: scoped issues earn points when the pull request that closes them is merged.

## Find work

1. Pick an open issue. The planned ones are listed in [`docs/wave-issues.md`](wave-issues.md), each
   with a complexity (`trivial` 100, `medium` 150, `high` 200 points), acceptance criteria and a test
   command.
2. Comment on the issue to ask for it, and wait until a maintainer assigns it to you. One open assignment
   per contributor at a time.
3. Ask questions on the issue. Keep the discussion there so the next contributor can read it.

## Set up

```bash
git clone https://github.com/<you>/rulebook-modules
cd rulebook-modules
rustup target add wasm32v1-none
stellar contract build
cargo test --workspace
```

Requirements: Rust 1.91 or later and Stellar CLI 27.1.0. Details in
[`docs/developer/setup.md`](developer/setup.md).

## Make the change

- Branch from `main`: `feat/<issue>-short-name`, `fix/<issue>-short-name`.
- Commits follow Conventional Commits: `feat(lockup): ...`, `fix(max-holders): ...`, `docs: ...`,
  `test: ...`, `ci: ...`, `chore: ...`. One logical change per commit.
- Follow the module rules in [`docs/guides/developer.md`](guides/developer.md): state keyed by token,
  hooks authenticate the compliance contract, fail closed, decide `Forced` and `Recovery`, one error code
  per reason, no `unwrap()` outside tests, no floats, bounded loops.
- Add or update tests and the docs page of every module you touch.

## Before opening a pull request

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
cargo test --workspace
```

CI runs the same steps (job `check`) plus the simulator host check.

## Pull request

- Title in Conventional Commit form.
- Body: what changed, why, how you tested it, and `Closes #<issue>` so Wave points are tracked.
- Keep it to the issue's scope. Open a new issue for anything else you find.
- A maintainer reviews within the Wave. Address comments with new commits; do not force-push during review.

## Never commit

Keys, seed phrases, `.env` files or real investor data. Use testnet or local networks only. Report
security problems privately; see [SECURITY.md](security.md).

## License

By contributing you agree that your contribution is licensed under [Apache-2.0](https://github.com/rulebook78/rulebook-modules/blob/main/LICENSE).
