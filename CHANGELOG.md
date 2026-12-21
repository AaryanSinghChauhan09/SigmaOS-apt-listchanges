# Changelog

## Unreleased

### Added

- ship changelog.Debian.gz in .deb payload (2026-12-20, `20cae8c`)
- add .deb packaging for the SigmaOS Debian overlay (2026-12-20, `73fb931`)
- Add changelog state tracking and renderers (2026-12-09, `17e6e20`)
- real apt-listchanges CLI + fix Unknown urgency ordering (2026-12-04, `6f8d085`)

### Fixed

- strip ELF payload and repair changelog test (2026-12-20, `fdab8d2`)
- reference common-licenses/GPL-3 in copyright (2026-12-20, `28dadf1`)
- enforce forbid(unsafe_code) in bin, add SPDX, replace dummy test with AAA tests (2026-12-19, `b0f30a5`)
- --help prints usage to stdout and exits 0 (2026-12-14, `4d37531`)

### Changed

- Refresh AI-AGENT-STATUS.md (2026-12-09, `bb26ead`)
- apt-listchanges: reject paren-lines as headers, join wrapped bullets (2026-12-09, `52d2490`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `80f06c4`)
