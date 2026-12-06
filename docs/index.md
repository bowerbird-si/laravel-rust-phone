# laravel-rust-phone

Parse, validate, format, and store phone numbers in Rust and Laravel for Rust with E.164 normalization.

Port of [propaganistas/laravel-phone](https://github.com/Propaganistas/Laravel-Phone) 6.1.0 across 179 PHP-generated fixtures. Use `laravel-rust-phone` in Laravel for Rust apps for typed request validation and nullable SQL/JSON model columns, or depend directly on `laravel-rust-phone-core` when you need framework-free parsing and formatting.

## Start

| If you want to… | Read |
| --- | --- |
| Install the crate, parse your first number and choose a database feature | [Getting started](getting-started.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Parse local and international numbers, inspect types, format for dialing and use Serde | [Parsing and formatting](parsing-and-formatting.md) |
| Configure `PhoneRule` validation and store `E164PhoneNumber` or `RawPhoneNumber` columns | [Validation and models](validation-and-models.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy tested recipes for multi-country forms, SQLite models, dialing abroad and extension traits | [Cookbook](cookbook.md) |

## Reference

| If you want to… | Read |
| --- | --- |
| Look up `Error` and `CastError` variants, SQL/JSON edge cases and common fixes | [Troubleshooting](troubleshooting.md) |

## Migrating

| If you want to… | Read |
| --- | --- |
| Map PHP Laravel Phone helpers, string rules and Eloquent casts to Rust | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
