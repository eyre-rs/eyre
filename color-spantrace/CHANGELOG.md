# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## [Unreleased] - ReleaseDate

## [0.4.0](https://github.com/eyre-rs/eyre/compare/color-spantrace-v0.3.0...color-spantrace-v0.4.0) - 2026-12-16

### Fixed

- typos in documentation files ([#210](https://github.com/eyre-rs/eyre/pull/210))

### Other

- Apply colors only when they are supported ([#238](https://github.com/eyre-rs/eyre/pull/238))
- Added changelog ([#302](https://github.com/eyre-rs/eyre/pull/302))
- Bump edition to 2024 ([#279](https://github.com/eyre-rs/eyre/pull/279))
- Rename the `WrapErr` trait to `ResultExt` ([#270](https://github.com/eyre-rs/eyre/pull/270))
- switch from `once_cell` to `std::sync::OnceLock` ([#218](https://github.com/eyre-rs/eyre/pull/218))
- Remove unnecessary `cfg` due to MSRV increase ([#275](https://github.com/eyre-rs/eyre/pull/275))
- [**breaking**] remove `anyhow` from default features ([#180](https://github.com/eyre-rs/eyre/pull/180))
- Make cargo.toml consistent
- Add simple-eyre to workspace
- Use doc_auto_cfg for docs.rs
- Unify lint config
- Remove doc(html_root_url)
- Delete unnecessary gitignore
- Bump pyo3 dependency to fix the CI error
- Exclude development scripts from published package

## [0.3.0] - 2025-05-30

~~## [0.2.2] - 2025-05-02 ~~ Yanked

## [0.2.1] - 2023-11-17
### Fixed
- Add license files [by erickt](https://github.com/eyre-rs/color-spantrace/pull/19)

## [0.2.0] - 2022-01-12
### Changed
- Updated dependency versions to match latest tracing versions

## [0.1.6] - 2020-12-02
### Fixed
- Ignore all io errors when resolving source files instead of only file not
  found errors

## [v0.1.5] - 2020-12-01
### Added
- Support custom color themes for spantrace format

<!-- next-url -->
[Unreleased]: https://github.com/eyre-rs/color-spantrace/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/eyre-rs/color-spantrace/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/eyre-rs/color-spantrace/compare/v0.1.6...v0.2.0
[0.1.6]: https://github.com/eyre-rs/color-spantrace/compare/v0.1.5...v0.1.6
[v0.1.5]: https://github.com/eyre-rs/color-spantrace/releases/tag/v0.1.5
