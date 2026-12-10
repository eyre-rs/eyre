# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## [Unreleased] - ReleaseDate

## [1.0.0](https://github.com/eyre-rs/eyre/compare/eyre-v0.6.14...eyre-v1.0.0) - 2026-12-10

### Added

- introduce an `"anyhow"` compatibility layer feature flag ([#138](https://github.com/eyre-rs/eyre/pull/138))

### Fixed

- correct typos in comments and doc strings ([#291](https://github.com/eyre-rs/eyre/pull/291))
- typos in documentation files ([#210](https://github.com/eyre-rs/eyre/pull/210))
- consistent naming and duplicated tests
- import consistency
- typo in doc comment
- empty doc comments disallowed by clippy
- remove duplicate thiserror reference
- *(docs)* enclose inline code in backticks ([#170](https://github.com/eyre-rs/eyre/pull/170))
- use RUST_WORKSPACE_WRAPPER in compile probe
- compile probe and nightly backtraces
- warnings from new clippy lints
- remove ambiguity between options and results trait methods
- remove `anyhow` feature flag from `OptionExt` location test  ([#148](https://github.com/eyre-rs/eyre/pull/148))
- fix images in repo

### Other

- Added changelog ([#302](https://github.com/eyre-rs/eyre/pull/302))
- Don't emit trailing semicolon from `bail!`
- Add safety comments to downcast-related code
- Eliminate pointer->reference->pointer during downcast
- Use std `backtrace` on `stable` ([#284](https://github.com/eyre-rs/eyre/pull/284))
- Bump edition to 2024 ([#279](https://github.com/eyre-rs/eyre/pull/279))
- Add default type parameter value of `T = ()` to `eyre::Result<T>` ([#273](https://github.com/eyre-rs/eyre/pull/273))
- Remove pyo3 feature ([#278](https://github.com/eyre-rs/eyre/pull/278))
- Rename the `WrapErr` trait to `ResultExt` ([#270](https://github.com/eyre-rs/eyre/pull/270))
- switch from `once_cell` to `std::sync::OnceLock` ([#218](https://github.com/eyre-rs/eyre/pull/218))
- Update the MSRV to 1.85 ([#276](https://github.com/eyre-rs/eyre/pull/276))
- Remove unnecessary `cfg` due to MSRV increase ([#275](https://github.com/eyre-rs/eyre/pull/275))
- Remove `format_err!` macro ([#274](https://github.com/eyre-rs/eyre/pull/274))
- [**breaking**] remove alias exports `DefaultContext` and `EyreContext` ([#181](https://github.com/eyre-rs/eyre/pull/181))
- [**breaking**] remove `anyhow` from default features ([#180](https://github.com/eyre-rs/eyre/pull/180))
- update broken link ([#220](https://github.com/eyre-rs/eyre/pull/220))
- Fix broken links
- Make cargo.toml consistent
- Add simple-eyre to workspace
- Use doc_auto_cfg for docs.rs
- Use workspace authors info
- Remove doc(html_root_url)
- Bump pyo3 dependency to fix the CI error
- Exclude development scripts from published package
- Add release-plz to CI ([#242](https://github.com/eyre-rs/eyre/pull/242))
- Redo eyre version bump
- Undo eyre version bump (DO NOT PUBLISH EYRE)
- re-bump eyre version
- Undo eyre version bump
- Merge branch 'clippy' into pyo3
- Update pyo3
- Clippy fixes
- emit rustc-check-cfg info and fix doc_lazy_continuation clippy warning ([#200](https://github.com/eyre-rs/eyre/pull/200))
- Merge branch 'master' into fix-nightly-backtraces
- Merge branch 'master' into fix-ambiguous-methods
- Remove empty doc comments
- Merge branch 'master' into fix-nightly-backtraces
- Merge branch 'master' into bump-owo-colors-for-everyone
- Don't evaluate 1-argument `ensure!` condition twice ([#166](https://github.com/eyre-rs/eyre/pull/166))
- Merge branch 'master' into bump-owo-colors-for-everyone
- Pin trybuild to maintain MSRV
- Fix ci breaking due to new dependencies and rustc changes (backport to master) ([#163](https://github.com/eyre-rs/eyre/pull/163))
- Merge branch 'master' into fix-ambiguous-methods
- Merge remote-tracking branch 'origin/master' into color-eyre
- Merge branch 'master' into color-eyre
- Bump version 1.0.0 ([#146](https://github.com/eyre-rs/eyre/pull/146))
- Merge remote-tracking branch 'origin/master' into color-eyre
- Add color-eyre to workspace
- Add 'color-eyre/' from commit '4a7b4d6988c6b0da5e04e29c9d6e10595b5dc302'
- Update version in setup instructions to 0.6
- Fix broken link in README ([#75](https://github.com/eyre-rs/eyre/pull/75))
- Replace `Help` trait with `Section` in README ([#52](https://github.com/eyre-rs/eyre/pull/52))
- port color-eyre to new eyre with global hook ([#29](https://github.com/eyre-rs/eyre/pull/29))
- add support for conditional capture of span traces ([#33](https://github.com/eyre-rs/eyre/pull/33))
- depend on next version of eyre ([#27](https://github.com/eyre-rs/eyre/pull/27))
- Simplify sections features ([#22](https://github.com/eyre-rs/eyre/pull/22))
- Try to isolate debug mode perf regression ([#20](https://github.com/eyre-rs/eyre/pull/20))
- Add custom section support for reports ([#18](https://github.com/eyre-rs/eyre/pull/18))
- Add support for custom color-backtrace config ([#17](https://github.com/eyre-rs/eyre/pull/17))
- bump version for new release
- Bump major version to deal with breaking change
- bump version to update eyre dep
- create new release to clean up docs and images ([#2](https://github.com/eyre-rs/eyre/pull/2))
- final push hopefully
- organize consistently
- update docs
- Fix dependency in readme
- Fix inconsistent examples
- Turn on rust syntax highlighting
- Add full example to readme
- Fix more links
- One minor tweek
- More docs
- document main types
- Fix all doc links
- better images again
- Update documentation
### Added
- feature flag for `anyhow` compatibility traits [by LeoniePhiline](https://github.com/eyre-rs/eyre/pull/138)

## [0.6.14] - 2026-08-12
### Fixed
- One-argument `ensure!` evaluated only once [#166](https://github.com/eyre-rs/eyre/pull/166)
- Fix compile probe and nightly backtraces [#160](https://github.com/eyre-rs/eyre/pull/160)
- Fix soundness issue in `Report::downcast_mut` [#286](https://github.com/eyre-rs/eyre/pull/286)
- Remove unnecessary semicolons in `bail!` [#294](https://github.com/eyre-rs/eyre/pull/294)

### Added
- Default type parameter value `T = ()` to `Result<T>` [#273](https://github.com/eyre-rs/eyre/pull/273)
- More support for backtraces in `stable` [#284](https://github.com/eyre-rs/eyre/pull/284)

### Removed
- Removed support for `pyo3` feature [#278](https://github.com/eyre-rs/eyre/pull/278)

~~## [0.6.13] - 2026-08-11~~ Yanked

## [0.6.12] - 2024-01-31
### Fixed
- Unsound cast to invalid type during Report downcast [by ten3roberts](https://github.com/eyre-rs/eyre/pull/143)

## [0.6.11] - 2023-12-13
### Fixed
- stale references to `Error` in docstrings [by birkenfeld](https://github.com/eyre-rs/eyre/pull/87)

### Added
- one-argument ensure!($expr) [by sharnoff](https://github.com/eyre-rs/eyre/pull/86)
- documentation on the performance characteristics of `wrap_err` vs `wrap_err_with` [by akshayknarayan](https://github.com/eyre-rs/eyre/pull/93)
    - tl;dr: `wrap_err_with` is faster unless the constructed error object already exists
- eyre::Ok for generating eyre::Ok() without fully specifying the type [by kylewlacy](https://github.com/eyre-rs/eyre/pull/91)
- `OptionExt::ok_or_eyre` for yielding static `Report`s from `None` [by LeoniePhiline](https://github.com/eyre-rs/eyre/pull/125)

~~## [0.6.10] - 2023-12-07~~ Yanked

## [0.6.9] - 2023-11-17
### Fixed
- stacked borrows when dropping [by TimDiekmann](https://github.com/eyre-rs/eyre/pull/81)
- miri validation errors through now stricter provenance [by ten3roberts](https://github.com/eyre-rs/eyre/pull/103)
- documentation on no_std support [by thenorili](https://github.com/eyre-rs/eyre/pull/111)

### Added
- monorepo for eyre-related crates [by pksunkara](https://github.com/eyre-rs/eyre/pull/104), [[2]](https://github.com/eyre-rs/eyre/pull/105)[[3]](https://github.com/eyre-rs/eyre/pull/107)
- CONTRIBUTING.md [by yaahc](https://github.com/eyre-rs/eyre/pull/99)

## [0.6.8] - 2022-04-04
### Added
- `#[must_use]` to `Report`
- `must-install` feature to help reduce binary sizes when using a custom `EyreHandler`

## [0.6.7] - 2022-02-24
### Fixed
- missing track_caller annotation to new format arg capture constructor

## [0.6.6] - 2022-01-19
### Added
- support for format arguments capture on 1.58 and later

## [0.6.5] - 2021-01-05
### Added
- optional support for converting into `pyo3` exceptions

## [0.6.4] - 2021-01-04
### Fixed
- missing track_caller annotations to `wrap_err` related trait methods

## [0.6.3] - 2020-11-10
### Fixed
- missing track_caller annotation to autoref specialization functions

## [0.6.2] - 2020-10-27
### Fixed
- missing track_caller annotation to new_adhoc function

## [0.6.1] - 2020-09-28
### Added
- support for track_caller on rust versions where it is available


<!-- next-url -->
[Unreleased]: https://github.com/eyre-rs/eyre/compare/v0.6.11...HEAD
[0.6.11]: https://github.com/eyre-rs/eyre/compare/v0.6.9...v0.6.11
[0.6.9]:  https://github.com/eyre-rs/eyre/compare/v0.6.8...v0.6.9
[0.6.8]:  https://github.com/eyre-rs/eyre/compare/v0.6.7...v0.6.8
[0.6.7]:  https://github.com/eyre-rs/eyre/compare/v0.6.6...v0.6.7
[0.6.6]:  https://github.com/eyre-rs/eyre/compare/v0.6.5...v0.6.6
[0.6.5]:  https://github.com/eyre-rs/eyre/compare/v0.6.4...v0.6.5
[0.6.4]:  https://github.com/eyre-rs/eyre/compare/v0.6.3...v0.6.4
[0.6.3]:  https://github.com/eyre-rs/eyre/compare/v0.6.2...v0.6.3
[0.6.2]:  https://github.com/eyre-rs/eyre/compare/v0.6.1...v0.6.2
[0.6.1]:  https://github.com/eyre-rs/eyre/releases/tag/v0.6.1
