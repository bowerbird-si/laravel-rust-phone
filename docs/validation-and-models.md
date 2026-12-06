# Validation and models

Validate Laravel for Rust requests with `PhoneRule` and store canonical E.164 or raw text columns using `E164PhoneNumber` and `RawPhoneNumber`.

`laravel-rust-phone` uses explicit typed rules and columns rather than global service providers, facades or runtime rule strings.

## Validate requests with `PhoneRule`

Attach `PhoneRule::new()` (or `PhoneRule::default()`) to any field on a `#[derive(Validate)]` struct:

```rust
use laravel::validation::Validate;
use laravel_rust_phone::{PhoneNumberType, PhoneRule};
use serde::Deserialize;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct StoreContact {
    #[validate(
        required,
        PhoneRule::new()
            .countries(["BE", "NL"])
            .mobile()
            .message("Please enter a valid mobile number for :attribute.")
    )]
    phone: String,
    phone_country: Option<String>,
}
```

### Country hints and restrictions

- **Implicit companion field:** by default, `PhoneRule` reads `<field>_country` (for `phone`, that is `phone_country`), uses it as the **first** parsing hint and adds it to the allowed regions (unless `.international()` is set). `null`, `""` and `"0"` supply no hint; arrays and objects fail validation cleanly instead of panicking.
- **Explicit country field:** `.country_field("billing.country")` looks up a root-relative path instead of `<field>_country`. When an explicit `country_field` is missing from the request, the rule does **not** fall back to `<field>_country`.
- **`countries([...])` vs `default_countries([...])`:** `.countries(["BE", "NL"])` provides parsing hints **and** restricts accepted numbers to those regions. `.default_countries(["BE"])` replaces an absent `.countries(...)` list completely (including the region allowlist, unless `.international()` is set), which is useful on a shared base rule you clone across forms.
- **`international()`:** lifts the region allowlist for valid international numbers (those with an explicit calling code), while still using your companion field and configured countries as hints for national input.

### Number types and leniency

| Builder method | Effect |
| --- | --- |
| `.mobile()` | Restricts to `PhoneNumberType::Mobile` (also matches `FixedLineOrMobile`) |
| `.fixed_line()` | Restricts to `PhoneNumberType::FixedLine` (also matches `FixedLineOrMobile`) |
| `.allow_types(iter)` | Accepts only the listed `PhoneNumberType` values |
| `.block_types(iter)` | Rejects any of the listed `PhoneNumberType` values |
| `.lenient()` | Switches from strict region validity to possible-length matching while keeping country and type checks |
| `.message(template)` | Overrides the default message (`"The :attribute field must be a valid phone number."`); Laravel expands `:attribute`. `PHONE_VALIDATION_KEY` (`"validation.phone"`) is exported for looking up localized templates |
| `.into_rule()` | Converts `PhoneRule` into a boxed runtime rule for dynamic rule collections |

> **Configuration error:** populating **both** `allow_types` (including `.mobile()` / `.fixed_line()`) and `block_types` on the same rule returns a validation configuration error instead of a normal field rejection.

### Input coercion rules

- Strings are parsed normally (preserving leading zeros).
- Exact integer-valued JSON numbers are accepted, while fractional numbers (such as `32470123456.5`) are rejected.
- Booleans coerce to `"1"` or `""`, neither of which is a valid phone number.
- Arrays and objects fail validation normally.

### Migrating PHP string tokens with `parameters`

When porting existing PHP rules such as `'phone:BE,NL,mobile'`, pass trusted configuration tokens to `.parameters(...)`:

```rust
let rule = PhoneRule::new().parameters(["BE", "NL", "mobile", "!voip"]);
```

Tokens accept type names, `!type` exclusions, `lenient`, `international`, request field paths (including wildcard paths reusing numeric list indexes) and literal country codes. Precedence is: type/mode keywords first, then matching request field names, then literal region codes. Never pass untrusted user input into `parameters`.

For collections of contacts, attach `PhoneRule` inside a nested `#[derive(Validate)]` item struct or via `Rules::new().each::<ContactInput>("members")`.

## Store phone numbers on models

Enable one of `database-sqlite`, `database-postgres` or `database-mysql` in `Cargo.toml` to get nullable SQL `Decode` and Laravel `Value` conversions on `E164PhoneNumber` and `RawPhoneNumber`.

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

### `E164PhoneNumber`: canonical storage

Construct with `E164PhoneNumber::from_input(Option<&str>, hints)` or `E164PhoneNumber::from_number(phone_number)`, or parse stored text directly with `E164PhoneNumber::from_stored(Option<&str>)`:

- **Writes:** formats the value to canonical E.164 (`+32470123456`) before binding to SQL. Requires the number to format, though not necessarily to have a detectable region or pass strict `is_valid()` (validate first with `PhoneRule`).
- **Reads:** requires a detectable international region in the stored text (returning `CastError::InvalidStoredNumber` for local-only text or unresolvable regions), while preserving the exact stored spelling (such as legacy `"+32 470 12 34 56"`) inside `.number().map(|n| n.raw_number())` and exposing canonical `"+32470123456"` through `.text()`.
- **Missing values:** `None`, `""` and `"0"` are all treated as absent on `from_input`, `from_stored`, SQL reads and SQL writes (writing SQL `NULL` and JSON `null`).

### `RawPhoneNumber` and `CastCountries`: preserve user input

Construct with `RawPhoneNumber::new(Option<String>)` or `RawPhoneNumber::from(phone_number)` when you want to keep spaces, hyphens or leading zeros exactly as typed, alongside a separate country column:

- Call `.text()` to read the stored string without parsing.
- Call `.number(hints)` when you need a resolved `Option<PhoneNumber>`. National text with no usable hint returns `CastError::MissingCountry`.
- Use `CastCountries::new("phone").parameters(["billing_country", "BE"]).resolve(|field| ...)` to resolve country hints in priority order: named attributes or literal region codes first, then `<attribute>_country`, filtering out unsupported codes.

### Exact SQL and JSON behavior for empty and `"0"` values

| Value | `E164PhoneNumber` SQL | `E164PhoneNumber` JSON | `RawPhoneNumber` SQL | `RawPhoneNumber` JSON | `RawPhoneNumber::number()` |
| --- | --- | --- | --- | --- | --- |
| `None` | `NULL` | `null` | `NULL` | `null` | `Ok(None)` |
| `Some("")` | `NULL` | `null` | `""` (preserved) | `null` | `Ok(None)` |
| `Some("0")` | `NULL` | `null` | `"0"` (preserved) | `null` | `Ok(None)` |
| `Some("0470 12 34 56")` | `"+32470123456"` (with `"BE"`) | `"+32470123456"` | `"0470 12 34 56"` | `"0470 12 34 56"` | `Ok(Some(PhoneNumber))` (with `"BE"`) |

On `RawPhoneNumber`, explicit `""` and `"0"` remain intact in SQL and `.text()`, while JSON serialization emits `null` for `None`, `""` and `"0"`.

## Next steps

- See all of these patterns running together in the [Cookbook](cookbook.md).
- Look up `CastError` and `Error` handling in [Troubleshooting](troubleshooting.md).
