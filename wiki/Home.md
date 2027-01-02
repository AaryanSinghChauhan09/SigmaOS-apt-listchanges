# SigmaOS-apt-listchanges

Debian changelog/news entry parser: header, metadata, urgency levels, bulleted changes (apt-listchanges-inspired).

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `apt-listchanges`, `sigmaos-apt-listchanges`
- **Depends on:** none declared
- **Test evidence:** `Compiles and passes AAA unit tests; tests/build-deb.sh PASS`
- **Next milestone:** Hardware and runtime integration

## Overview

`apt-listchanges`-compatible changelog filter for SigmaOS — parses `debian/changelog` text and prints entries whose urgency meets `--min`.

- **Category:** Package Management
- **Engine:** package_manager
- **Language:** Rust

## Usage

```sh
apt-listchanges [--min low|medium|high|emergency] [--file PATH|-]
```

Reads changelog text from `--file PATH` or stdin; urgency levels are `low < medium < high < emergency`; `--min` sets the reporting threshold.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Tests follow AAA pattern; where the component mirrors a standard Debian
tool, output is verified byte-identical against the reference
implementation.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-apt-listchanges_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian
overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-apt-listchanges` — deliberately **not** the
upstream archive name — so it cannot collide with the corresponding
Debian package. `tests/build-deb.sh` verifies the package. Flags:
`--debug`, `--output=DIR`, `--version=VER` (default `0.1.0-1` from
`Cargo.toml`).

## Debian-track readiness

Ships as `sigmaos-apt-listchanges` in the `trixie-sigmaos` apt overlay — open
release gates (signed publish, HTTPS hosting, installed-system
verification) are tracked in `STATUS.md` "Debian-track readiness".

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-pkgs-deb](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb) — overlay publish pipeline
- [SigmaOS-apt](https://github.com/AaryanSinghChauhan09/SigmaOS-apt) — apt front-end
- [SigmaOS-dpkg](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg) — dpkg core

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-apt-listchanges)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
