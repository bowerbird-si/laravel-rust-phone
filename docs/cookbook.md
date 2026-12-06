# Cookbook

Tested Rust recipes for multi-country Laravel forms, international hotlines, SQLite models, dialing abroad, standalone parsing and extension traits.

Runnable versions of these recipes are compiled and verified in `crates/laravel-rust-phone/tests/cookbook.rs`.

## Multi-country signup form with mobile validation

Validate a phone field against an explicit country allowlist (`BE`, `NL`, `FR`), read a companion `phone_country` field automatically, require a mobile line and supply a localized error message.

```rust
use laravel::validation::Validate;
use laravel_rust_phone::PhoneRule;
use serde::Deserialize;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct SignupForm {
    #[validate(
        required,
        PhoneRule::new()
            .countries(["BE", "NL", "FR"])
            .mobile()
            .message("Enter a valid mobile number for :attribute.")
    )]
    phone: String,
    phone_country: Option<String>,
}
```

When the user submits `phone: "06 12 34 56 78"` with `phone_country: "FR"`, the companion field supplies the first hint and passes mobile validation. Submitting a Belgian fixed line (`"02 555 01 23"`, `"BE"`) fails with the custom message.

## International hotline with national fallback hints

Accept valid international numbers from **any** country while still allowing local callers in Belgium or the Netherlands to omit the calling code by combining `.countries(...)` with `.international()`.

```rust
use laravel::validation::Validate;
use laravel_rust_phone::PhoneRule;
use serde::Deserialize;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct CallbackRequest {
    #[validate(
        required,
        PhoneRule::new()
            .countries(["BE", "NL"])
            .international()
    )]
    phone: String,
}
```

`"0470 12 34 56"` resolves via the `"BE"` hint, while `"+44 20 7946 0958"` succeeds even though `"GB"` is not in `.countries(...)`. Without `.international()`, `"+44 20 7946 0958"` would be rejected because `.countries(...)` acts as an allowlist.

## Store canonical E.164 and raw text on a SQLite model with `CastCountries`

Enable `features = ["database-sqlite"]` on `laravel-rust-phone` to save both a normalized E.164 column (for fast lookups) and the exact raw input (for display), then resolve the raw column back into a `PhoneNumber` using `CastCountries` when reloading the row.

```rust
use laravel::model::model;
use laravel_rust_phone::{CastCountries, E164PhoneNumber, RawPhoneNumber};

#[model]
struct Customer {
    id: i64,
    phone: E164PhoneNumber,
    raw_phone: RawPhoneNumber,
    billing_country: Option<String>,
    phone_country: Option<String>,
}

// Saving after validation:
let canonical = E164PhoneNumber::from_input(Some("0470 12 34 56"), ["BE"])?;
let customer = Customer::create()
    .phone(canonical)
    .raw_phone(RawPhoneNumber::new(Some("0470 12 34 56".into())))
    .billing_country(None::<String>)
    .phone_country(Some("BE"))
    .await?;

// Resolving the raw column after reloading from SQLite:
let loaded = Customer::find_or_fail(customer.id).await?;
let hints = CastCountries::new("phone")
    .parameters(["billing_country", "NL"])
    .resolve(|field| match field {
        "billing_country" => loaded.billing_country.clone(),
        "phone_country" => loaded.phone_country.clone(),
        _ => None,
    });
let resolved = loaded
    .raw_phone
    .number(hints)?
    .ok_or_else(|| laravel::Error::msg("missing raw phone number"))?;
assert_eq!(resolved.format_e164()?, "+32470123456");
assert_eq!(loaded.phone.text(), Some("+32470123456"));
```

`CastCountries` checks explicit attributes and literal region codes in order (`billing_country`, then `"NL"`), then checks `<attribute>_country` (`phone_country`).

## Format a number for international and mobile dialing

Format a stored Belgian number so a caller in the Netherlands or the United States sees the right out-of-country dialing prefix or mobile click-to-call string.

```rust
use laravel_rust_phone::{Error, phone};

fn dialing_examples() -> Result<(), Error> {
    let support = phone("+32 2 555 01 99");

    assert_eq!(support.format_international()?, "+32 2 555 01 99");
    assert_eq!(support.format_for_country("NL")?, "00 32 2 555 01 99");
    assert_eq!(support.format_for_country("US")?, "011 32 2 555 01 99");
    assert_eq!(
        support.format_for_mobile_dialing_in_country("NL", true)?,
        "+32 2 555 01 99"
    );
    assert_eq!(support.format_rfc3966()?, "tel:+32-2-555-01-99");
    Ok(())
}
```

`format_for_mobile_dialing_in_country` can return `Ok("")` when a number (such as a domestic-only short code or toll-free line) cannot be dialed on mobile from the requested origin country.

## Standalone parsing, equality and JSON serialization

Use `laravel-rust-phone-core` (or `laravel-rust-phone` without Laravel setup) to parse, compare ignoring extensions and round-trip JSON payloads.

```rust
use laravel_rust_phone::{PhoneNumber, phone};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct DirectoryEntry {
    name: String,
    phone: PhoneNumber,
}

let primary = phone("0470 12 34 56").with_countries(["BE"]);
let with_ext = phone("+32 470 12 34 56 ext. 42");
assert!(primary.equals(&with_ext));

let json = serde_json::to_string(&DirectoryEntry {
    name: "Support".into(),
    phone: primary,
})?;
assert_eq!(json, r#"{"name":"Support","phone":"+32470123456"}"#);

// Deserialization accepts any string without validating; validate explicitly:
let decoded: DirectoryEntry = serde_json::from_str(&json)?;
assert!(decoded.phone.is_valid());
```

Because `PhoneNumber::deserialize` does not validate incoming text, always check `.is_valid()` after deserializing untrusted JSON outside a `PhoneRule`.

## Replace PHP `PhoneNumber::macro` with a Rust extension trait

In Rust, add domain-specific helpers (such as masking a number for logs or generating a WhatsApp handle) with an extension trait on `PhoneNumber`:

```rust
use laravel_rust_phone::{Error, PhoneNumber, phone};

trait PhoneExt {
    fn masked(&self) -> Result<String, Error>;
    fn whatsapp_digits(&self) -> Result<String, Error>;
}

impl PhoneExt for PhoneNumber {
    fn masked(&self) -> Result<String, Error> {
        let e164 = self.format_e164()?;
        let keep = e164.len().saturating_sub(4);
        Ok(format!("{}{}", "*".repeat(keep), &e164[keep..]))
    }

    fn whatsapp_digits(&self) -> Result<String, Error> {
        let e164 = self.format_e164()?;
        Ok(e164.trim_start_matches('+').to_owned())
    }
}

let number = phone("0470 12 34 56").with_countries(["BE"]);
assert_eq!(number.masked()?, "********3456");
assert_eq!(number.whatsapp_digits()?, "32470123456");
```

## Next steps

- Review all parsing, formatting and Serde rules in [Parsing and formatting](parsing-and-formatting.md).
- Look up error variants and SQL/JSON edge cases in [Troubleshooting](troubleshooting.md).
