# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`rsemu-dev-k210` was split out of [`rsemu`](https://github.com/rsemu/rsemu) after
rsemu 0.0.29. For the history of this code before 0.1.0, see
[rsemu's changelog](https://github.com/rsemu/rsemu/blob/master/CHANGELOG.md).

## [Unreleased]
## [0.2.4](https://github.com/rsemu/rsemu-dev-k210/compare/v0.2.3...v0.2.4) - 2026-12-20

### Added

- *(machine)* add five touchscreen K210 boards
- *(machine)* add Maix Dock and Cube K210 boards

### Other

- *(machine)* require GT911 reset support for WonderK PRO
## [0.2.3](https://github.com/rsemu/rsemu-dev-k210/compare/v0.2.2...v0.2.3) - 2026-12-13

### Other

- build sibling crates only for components that need them
- publish releases using crates.io trusted publishing
- link optional devices from reduced feature builds
- import split crates directly in K210
- align contributor guidance with the split repositories
- show a runnable catalog example and the local checkout layout
- link clock changes to the core scheduler guide
## [0.2.2](https://github.com/rsemu/rsemu-dev-k210/compare/v0.2.1...v0.2.2) - 2026-12-13

### Added

- *(machine)* register the family version with the catalog
- expose the crate version for snapshot metadata

### Other

- require rsemu-core 0.2.3 for versioned registration
## [0.2.1](https://github.com/rsemu/rsemu-dev-k210/compare/v0.2.0...v0.2.1) - 2026-12-12

### Other

- move the K210, M5StickV and Maix Amigo board tests from rsemu
- point the usage snippet at the 0.2 series
## [0.2.0](https://github.com/rsemu/rsemu-dev-k210/compare/v0.1.0...v0.2.0) - 2026-12-11

### Other

- start the 0.2 series with rsemu-core 0.2
- ask for every rsemu crate at 0.2
## [0.1.0](https://github.com/rsemu/rsemu-dev-k210/releases/tag/v0.1.0) - 2026-12-09

### Added

- First release as a crate of its own, split out of [rsemu](https://github.com/rsemu/rsemu) (`docs/split/design.md`, Phase B). The code's history is rsemu's: see its changelog.
