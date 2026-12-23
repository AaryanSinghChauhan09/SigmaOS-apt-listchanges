# SigmaOS-apt-listchanges Component Wiki

Debian changelog/news entry parser: header, metadata, urgency levels, bulleted changes (apt-listchanges-inspired)

## Component contract

- **Provides:** `apt-listchanges`, `sigmaos-apt-listchanges`
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-apt-listchanges-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## Debian-Track Readiness (Debian/Mint-style stability)

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-apt-listchanges`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Verify changelog parsing against Debian stable point releases; bump `COMPONENT.toml` `next_milestone` when a gate flips.

## Maintenance & R&D (Debian-like stability)

- Track Debian `apt-listchanges` stable releases and backport safe changelog parsing/urgency semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every changelog field/urgency level vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run parser tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: deterministic changelog rendering and urgent-change highlight rules for consistent user-facing update notices.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
