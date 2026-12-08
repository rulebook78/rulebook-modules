# Changelog

This project follows [Semantic Versioning](https://semver.org). No release has been tagged yet.

## Unreleased

### Added
- `max-holders`, `max-balance`, `lockup` and `country-filter` compliance modules.
- Test stack built on OpenZeppelin Stellar Contracts 0.8.0.
- Integration tests running the compiled Wasm, with a transfer cost guard.
- `rulebook-host`, the scenario runner used by rulebook-simulator.
- `scripts/deploy-testnet.sh` deploys and configures all four modules and optionally registers them on the
  compliance contract; it refuses networks other than testnet, local and futurenet. Run on testnet on
  2026-12-08 with `BIND=0`.
- Documentation site source in `docs/` (GitBook, `docs/SUMMARY.md`, `.gitbook.yaml`).
- Planned Wave issues (`docs/wave-issues.md`) and `scripts/create-issues.sh`.

### Changed
- `.env.example` lists the variables the deploy script actually reads.
