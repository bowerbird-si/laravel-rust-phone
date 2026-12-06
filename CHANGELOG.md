# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- **Breaking:** Model casts use Laravel for Rust's unified database row API for the
  upcoming `laravel-rust` 0.3 release ([laravel/rust-framework#960](https://github.com/laravel/rust-framework/pull/960)).

### Migration from 0.1

When upgrading to the phone package release for Laravel for Rust 0.3, update your
application's framework dependency from `laravel-rust = "0.2"` to
`laravel-rust = "0.3"`. Keep your existing database driver feature. Phone fields
and stored values do not need to change.

## [0.1.0] - 2026-12-04

### Added

- Phone parsing, country and type checks, strict and lenient validation, formatting,
  dialing, comparison, and Serde support.
- A Laravel validation rule and typed E.164 and raw model columns.
- A PHP migration guide, a request-to-storage test, and 179 shared PHP fixtures.
