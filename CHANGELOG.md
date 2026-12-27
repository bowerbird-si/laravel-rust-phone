# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-phone = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-phone = "0.5"
```

If you use only `laravel-rust-phone-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-phone = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-phone = "0.4"
```

If you use only `laravel-rust-phone-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).
- Framework 0.4 compatibility: fix: migrate InputValue pattern matches to accessor methods.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-phone = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-phone = "0.3"
```

If you use only `laravel-rust-phone-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-11

Requires `laravel-rust` 0.3 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.3 (was 0.2).
- Use Laravel for Rust's unified `Row` API for phone model casts.

### Security

- Updated the locked `serde_json` dependency for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

### Migration from 0.1

Before

```toml
[dependencies]
laravel-rust = { version = "0.2", default-features = false }
laravel-rust-phone = "0.1"
```

After

```toml
[dependencies]
laravel-rust = { version = "0.3", default-features = false }
laravel-rust-phone = "0.2"
```

Keep your existing database driver feature. Phone fields and stored values do not
need to change. If you implement your own database casts, update their `Decode`
implementations to accept `&laravel::db::Row` instead of `&laravel::db::AnyRow`.

## [0.1.0] - 2026-12-04

### Added

- Phone parsing, country and type checks, strict and lenient validation, formatting,
  dialing, comparison, and Serde support.
- A Laravel validation rule and typed E.164 and raw model columns.
- A PHP migration guide, a request-to-storage test, and 179 shared PHP fixtures.
