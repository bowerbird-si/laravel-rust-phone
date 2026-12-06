# Getting started

Install `laravel-rust-phone` or `laravel-rust-phone-core`, normalize a national number into E.164, validate a request field and store it on a model.

## Choose a crate and features

Add `laravel-rust-phone` to a Laravel for Rust application:

```toml
[dependencies]
laravel-rust-phone = "0.1"
```

If you store `E164PhoneNumber` or `RawPhoneNumber` columns on Laravel models, enable the database driver feature matching your app (`database-sqlite`, `database-postgres` or `database-mysql`):

```toml
[dependencies]
laravel-rust-phone = { version = "0.1", features = ["database-sqlite"] }
```

`laravel-rust-phone` re-exports the entire `laravel-rust-phone-core` API. If you do not use Laravel for Rust, depend on `laravel-rust-phone-core = "0.1"` directly for zero framework dependencies.

## Parse and format your first number

```rust
use laravel_rust_phone::{Error, phone};

fn main() -> Result<(), Error> {
    let number = phone("0470 12 34 56").with_countries(["BE"]);

    assert!(number.is_valid());
    assert_eq!(number.country().as_deref(), Some("BE"));
    assert_eq!(number.format_e164()?, "+32470123456");
    assert_eq!(number.format_international()?, "+32 470 12 34 56");
    assert_eq!(number.format_national()?, "0470 12 34 56");
    assert_eq!(number.raw_number(), "0470 12 34 56");

    Ok(())
}
```

Numbers that already include a valid international calling code (such as `+32 470 12 34 56`) parse independently ahead of any country hints. National numbers try your hints in order.

Parsing and validation are separate steps: a short international string such as `+32470123` can parse and format as E.164 while failing `is_valid()`. Always call `is_valid()` (or validate with `PhoneRule`) before accepting user input.

## Validate a Laravel request field

Attach `PhoneRule` directly to a `#[derive(Validate)]` request struct:

```rust
use laravel::validation::Validate;
use laravel_rust_phone::PhoneRule;
use serde::Deserialize;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct StoreContact {
    #[validate(required, PhoneRule::new())]
    phone: String,
    phone_country: String,
}
```

By default `PhoneRule::new()` inspects the sibling `<field>_country` field (`phone_country`) first, then any countries configured on the rule.

## Store canonical or raw numbers on a model

Enable a database driver feature, declare `E164PhoneNumber` (for normalized lookups) or `RawPhoneNumber` (to preserve spacing and leading zeros) on your `#[model]`, and construct the column after validation:

```rust
use laravel::model::model;
use laravel_rust_phone::{E164PhoneNumber, RawPhoneNumber};

#[model]
struct Contact {
    id: i64,
    phone: E164PhoneNumber,
    raw_phone: RawPhoneNumber,
    phone_country: Option<String>,
}
```

```rust
let contact = Contact::create()
    .phone(E164PhoneNumber::from_input(
        Some(&input.phone),
        [&input.phone_country],
    )?)
    .raw_phone(RawPhoneNumber::new(Some(input.phone)))
    .phone_country(Some(input.phone_country))
    .await?;
```

## Next steps

- Learn all formatting options, number types, dialing plans and Serde rules in [Parsing and formatting](parsing-and-formatting.md).
- Configure country fields, allowlists/blocklists, PHP rule tokens and `CastCountries` in [Validation and models](validation-and-models.md).
- Browse complete, tested scenarios in the [Cookbook](cookbook.md).
- Check error variants and SQL/JSON edge cases in [Troubleshooting](troubleshooting.md).
