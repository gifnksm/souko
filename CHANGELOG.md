# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog], and this project adheres to
[Semantic Versioning].

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/
[Semantic Versioning]: https://semver.org/spec/v2.0.0.html

<!-- next-header -->

## [Unreleased] - ReleaseDate

### Added

* Add a `--bare` option to `souko clone`.

### Changed

* Minimum Supported Rust Version (MSRV) bumped to 1.100 (was 1.95)
* HTTP(S) clone URLs now require ASCII hostnames. Use Punycode for
  internationalized domain names.
* `souko clone` now uses decoded URL paths for local directory names, so names
  like `日本語` are stored as written. HTTP(S) query strings and fragments are
  omitted from the destination path.
* `souko clone` now rejects repository URLs with `..` path segments.
* If the requested repository is already cloned at the destination,
  `souko clone` now succeeds without modifying the existing clone.

## [0.5.0] - 2026-12-25

### Added

* `souko list` now detects SHA-256 repositories.
* Publish statically linked musl binaries for x86-64 and ARM64 Linux.

### Changed

* **(Breaking)** `souko clone` now requires `git` on `PATH`. It uses `git clone`
  to honor your Git and SSH settings, use your credential helpers, and display
  Git's clone progress in the terminal.
* Switch repository detection to `gix-discover`, removing the libgit2 build
  dependency.
* Minimum Supported Rust Version (MSRV) bumped to 1.95 (was 1.94.0)

### Removed

* **(Breaking)** Remove the `vendored-openssl` Cargo feature. Souko's Cargo
  dependencies no longer include OpenSSL. Drop `vendored-openssl` from any build
  commands that enable it.
* **(Breaking)** Remove the `vendored-libgit2` Cargo feature. Drop it from any
  build commands that enable it.

## [0.4.7] - 2026-12-12

### Security

* Update `serde_json` from 1.0.154 to 1.0.157 to resolve three audit findings.
  The affected code paths were unreachable in `souko` v0.4.6.
  * [RUSTSEC-2026-0649] allowed invalid JSON when deserializing a map into
    `RawValue`. The optional `raw_value` feature was disabled.
  * [RUSTSEC-2026-0650] allowed JSON deserialized into `serde_json::Value` to
    bypass the nesting limit and overflow the stack. The affected path requires
    the optional `raw_value` feature, which was disabled in v0.4.6. `souko`
    deserializes repository cache files directly into the typed `JsonCache`
    struct and creates `Value` only by serializing Rust data for templates.
  * [RUSTSEC-2026-0659] could cause undefined behavior through an invalid UTF-8
    error message when reading a non-ASCII JSON key into a map with boolean
    keys. The repository cache maps use strings and paths as keys.
* Update `serde`, `serde_core`, and `serde_derive` from 1.0.229 to 1.0.230 in
  `Cargo.lock` to remove the yanked versions. Cargo's fallback resolver could
  select 1.0.229 on Rust versions older than 1.71, where the dependency chain
  failed to build. `souko` v0.4.6 already required Rust 1.94.0, so supported
  builds were unaffected. See [serde-rs/serde#3088].

[RUSTSEC-2026-0649]: https://rustsec.org/advisories/RUSTSEC-2026-0649.html
[RUSTSEC-2026-0650]: https://rustsec.org/advisories/RUSTSEC-2026-0650.html
[RUSTSEC-2026-0659]: https://rustsec.org/advisories/RUSTSEC-2026-0659.html
[serde-rs/serde#3088]: https://github.com/serde-rs/serde/issues/3088

## [0.4.6] - 2026-12-06

### Security

* Update the transitive dependency `pin-project-lite` from 0.2.18 to 0.2.19 for
  the release audit, removing the yanked version from `Cargo.lock`. The upstream
  soundness bug ([taiki-e/pin-project-lite#100]) does not affect `souko` because
  `tracing` does not combine `project_replace` and `PinnedDrop` in the same
  `pin_project!` invocation.

[taiki-e/pin-project-lite#100]: https://github.com/taiki-e/pin-project-lite/issues/100

## [0.4.5] - 2026-11-26

### Security

* Update `url` from 2.5.8 to 2.5.9 to address [RUSTSEC-2026-0592], a stack
  overflow when computing the origin of deeply nested `blob:` URLs. `souko` does
  not compute URL origins, so this vulnerability does not affect its operation.

[RUSTSEC-2026-0592]: https://rustsec.org/advisories/RUSTSEC-2026-0592.html

## [0.4.4] - 2026-11-19

### Security

* Replace the unmaintained `chrono` dependency with `jiff` in response to
  [RUSTSEC-2026-0543].

[RUSTSEC-2026-0543]: https://osv.dev/vulnerability/RUSTSEC-2026-0543

## [0.4.3] - 2026-11-01

### Added

* Embed dependency information in binaries published on GitHub Releases using
  [`cargo auditable`], enabling dependency inspection and vulnerability
  scanning.
* Generate signed build provenance attestations for release assets using GitHub
  artifact attestations.

[`cargo auditable`]: https://github.com/rust-secure-code/cargo-auditable

### Changed

* Linux binaries published on GitHub Releases are now built on Ubuntu 26.04
  instead of Ubuntu 24.04.
* Adopt [Trusted Publishing](https://crates.io/docs/trusted-publishing) for
  releases on crates.io.
* Minimum Supported Rust Version (MSRV) bumped to 1.94.0 (was 1.88.0)

### Removed

* Stop publishing prebuilt binaries for `i686-unknown-linux-gnu`.

### Security

* Update the transitive dependency `libz-sys` from 1.1.29 to 1.1.31 to address
  [RUSTSEC-2026-0418] (build-time environment variable disclosure). When built
  with `cc` 1.6.0 or later on Unix, affected versions can write environment
  variables, including secrets, to Cargo build output stored under `target/` and
  included in CI caches.

[RUSTSEC-2026-0418]: https://rustsec.org/advisories/RUSTSEC-2026-0418

## [0.4.2] - 2026-07-31

### Fixed

* Use `zip` release assets for `cargo binstall` on Windows
* Statically link the C runtime for Windows MSVC builds so the `souko`
  executable does not depend on Visual C++ runtime DLLs

## [0.4.1] - 2026-07-31

### Changed

* Distribute Windows release archives as `.zip` instead of `.tar.gz`

## [0.4.0] - 2026-07-16

### Added

* Per-root `souko list` traversal options can now be configured in `[[root]]`
  entries ([#672](https://github.com/gifnksm/souko/pull/672))
  * `visit_hidden_dirs`
  * `visit_repo_subdirs`
  * `include_bare_repo`

### Fixed

* Relative `[[root]].path` values in `config.toml` are now resolved relative to
  the directory containing the configuration file
  ([#684](https://github.com/gifnksm/souko/pull/684))
* Single-character URL schemes are now accepted in query configuration and
  parsing, matching RFC 3986 ([#689](https://github.com/gifnksm/souko/pull/689))

### Changed

* **(Breaking)** `souko` is now a binary-only crate and no longer exposes a
  library target, so it can no longer be used as a dependency from other Rust
  crates ([#664](https://github.com/gifnksm/souko/pull/664))

## [0.3.2] - 2026-04-03

### Changed

* The zsh `souko-cd-widget` now uses a path-first tab-separated selector format
  so labels can contain tabs without breaking path extraction
  ([#660](https://github.com/gifnksm/souko/pull/660))
  * Default `SOUKO_LIST_TEMPLATE` changed from `label<TAB>path` to
    `path<TAB>label`
  * `sk`/`fzf` integration now displays and searches all label fields after the
    first tab while extracting the destination path from the first field
  * If you customized `SOUKO_LIST_TEMPLATE`, update it to the new
    `path<TAB>label` contract
  * README shell integration examples were updated to match the new selector
    contract

## [0.3.1] - 2026-04-03

### Fixed

* Fix sheldon commands in README
  ([#659](https://github.com/gifnksm/souko/pull/659))

## [0.3.0] - 2026-04-03

### Added

* `souko list --template <FORMAT>`: new template-based output format for
  customizing list output ([#643](https://github.com/gifnksm/souko/pull/643),
  [#644](https://github.com/gifnksm/souko/pull/644))
  * Useful for integrating with picker tools such as fzf and skim
  * Available template variables include `root_name`, `repo_relative_path`,
    `repo_canonical_path`, etc.
  * Unknown variable names in templates are detected and reported as errors when
    running `souko list` (during `--template` argument validation)
* Added shell integration documentation and a zsh plugin for selecting a
  repository with `sk` or `fzf` and changing to it from the current shell
  ([#658](https://github.com/gifnksm/souko/pull/658))
  * Documented fuzzy-finder-based repository navigation in the README
  * Added `souko.plugin.zsh` and `souko-cd-widget` with configurable selector
    and key binding options

### Fixed

* `query.scheme_alias` and `query.custom_scheme` fields in `config.toml` can now
  be omitted without causing a parse error
  ([#645](https://github.com/gifnksm/souko/pull/645))

### Changed

* Rust edition bumped to 2024
  ([#650](https://github.com/gifnksm/souko/pull/650))
* Error message wording and contribution guidelines were updated to clarify the
  project's error display policy
  ([#651](https://github.com/gifnksm/souko/pull/651))
* **(Breaking)** Migrate from xtask to just-based task runner
  ([#632](https://github.com/gifnksm/souko/pull/632),
  [#633](https://github.com/gifnksm/souko/pull/633))
* **(Breaking)** Replace xtask dist flow with dedicated build-dist script
  ([#634](https://github.com/gifnksm/souko/pull/634),
  [#652](https://github.com/gifnksm/souko/pull/652))
* Minimum Supported Rust Version (MSRV) bumped to 1.88.0 (was 1.78.0)
* Updated dependencies

## [0.2.2] - 2024-12-27

### Changed

* Minimum Supported Rust Version (MSRV) bumped to 1.78.0 (was 1.74.0)
  ([#491](https://github.com/gifnksm/souko/pull/491))
* Updated dependencies

## [0.2.1] - 2024-09-11

### Fixed

* Output paths on Windows no longer include the UNC prefix (`\\?\`)
  ([#462](https://github.com/gifnksm/souko/pull/462))

### Changed

* Minimum Supported Rust Version (MSRV) bumped to 1.74.0 (was 1.70.0)
  ([#463](https://github.com/gifnksm/souko/pull/463))
* Updated dependencies

## [0.2.0] - 2023-09-17

### Added

* `vendored-libgit2` and `vendored-openssl` feature flags, which allow building
  without system libraries ([#297](https://github.com/gifnksm/souko/pull/297))

### Changed

* **(Breaking)** System `libgit2` and `openssl` are now used by default instead
  of vendored copies ([#308](https://github.com/gifnksm/souko/pull/308))
  * To build without system dependencies, pass
    `--features vendored-libgit2,vendored-openssl`

## [0.1.2] - 2023-09-03

### Added

* Repository cache ([#295](https://github.com/gifnksm/souko/pull/295))

## [0.1.1] - 2023-09-02

### Fixed

* `query` and `root` sections in `config.toml` are now optional
  ([#293](https://github.com/gifnksm/souko/pull/293))

## [0.1.0] - 2023-09-02

* First release

<!-- next-url -->
[Unreleased]: https://github.com/gifnksm/souko/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/gifnksm/souko/compare/v0.4.7...v0.5.0
[0.4.7]: https://github.com/gifnksm/souko/compare/v0.4.6...v0.4.7
[0.4.6]: https://github.com/gifnksm/souko/compare/v0.4.5...v0.4.6
[0.4.5]: https://github.com/gifnksm/souko/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/gifnksm/souko/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/gifnksm/souko/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/gifnksm/souko/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/gifnksm/souko/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/gifnksm/souko/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/gifnksm/souko/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/gifnksm/souko/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/gifnksm/souko/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/gifnksm/souko/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/gifnksm/souko/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/gifnksm/souko/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/gifnksm/souko/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/gifnksm/souko/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gifnksm/souko/commits/v0.1.0
