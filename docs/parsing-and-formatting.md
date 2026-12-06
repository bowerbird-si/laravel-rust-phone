# Parsing and formatting

Parse local and international phone numbers, inspect regions and line types, format for display or dialing, compare numbers and serialize with Serde.

Everything on this page is exported by both `laravel_rust_phone_core` and `laravel_rust_phone`.

## Construct and resolve numbers

Create a `PhoneNumber` with `phone(raw)` or `PhoneNumber::new(raw)`, then attach optional country hints and leniency:

```rust
use laravel_rust_phone::phone;

let number = phone("0470 12 34 56")
    .with_countries(["BE", "NL"])
    .lenient(false);
```

- **Input trimming and limit:** the parser trims PHP-style ASCII whitespace around the raw string and rejects inputs longer than 250 Unicode scalar values after trimming (`Error::Parse`). Unicode decimal digits (such as Devanagari digits) are accepted.
- **Hint order and normalization:** `with_countries(iter)` replaces any existing hints, normalizes ISO 3166-1 alpha-2 codes to uppercase, deduplicates them and silently ignores unknown region codes (unknown hints do not return `Error::UnknownCountry`).
- **International precedence:** if the raw string already carries a calling code that parses on its own (for example `+31 6 12345678`), that international parse wins ahead of `with_countries`.
- **Strict vs lenient mode:** strict mode (`.lenient(false)`, the default) picks the first hint for which the number passes full numbering-plan validation. `.lenient(true)` picks the first hint for which the number has a possible length without checking carrier-specific prefixes.
- **Original text:** `raw_number()` always returns the original string passed to `phone(...)`, even when parsing fails.

## Inspect parsed parts, regions and validity

| Method | Return type | Behaviour |
| --- | --- | --- |
| `parse()` | `Result<ParsedNumber, Error>` | Returns calling code (`calling_code()`), national significant number preserving leading zeros (`national_number()`), and optional extension (`extension()`) |
| `is_valid()` | `bool` | Checks numbering-plan validity (or possible length when `.lenient(true)` is set); separate from `parse()` |
| `country()` | `Option<String>` | Resolved region code such as `Some("BE")`, or `Some("001")` for non-geographic international services (`+800`, etc.) |
| `is_of_country(iter)` | `bool` | Re-resolves the original raw input against the supplied hints and checks whether it resolves to one of them; leaves the original `PhoneNumber` unchanged |
| `is_valid_country(code)` | `bool` | Free function checking whether a code is a recognized geographic hint or dialing origin (`"001"` returns `false`) |

`parse()` and formatting can succeed on an international number that fails `is_valid()` (for example a truncated number with a valid country calling code). Call `is_valid()` whenever you need numbering-plan validation.

## Classify number types

Call `number_type()` or `is_of_type(iter)` to check the line type of a parsed number:

```rust
use laravel_rust_phone::{PhoneNumberType, phone};

let number = phone("0470 12 34 56").with_countries(["BE"]);
assert_eq!(number.number_type()?, PhoneNumberType::Mobile);
assert!(number.is_of_type([PhoneNumberType::Mobile])?);
assert_eq!(PhoneNumberType::FixedLine.php_name(), "FIXED_LINE");
```

Available `PhoneNumberType` variants:

- **Full-number classifications:** `FixedLine`, `Mobile`, `FixedLineOrMobile`, `TollFree`, `PremiumRate`, `SharedCost`, `Voip`, `PersonalNumber`, `Pager`, `Uan`, `Voicemail`, `Unknown`.
- **Short-service configuration names:** `Emergency`, `ShortCode`, `StandardRate`. These parse from PHP names and are accepted in configuration lists, though the full-number classifier never returns them.
- **Ambiguous plans:** in numbering plans where fixed and mobile ranges overlap (such as the US and Canada), `number_type()` returns `PhoneNumberType::FixedLineOrMobile`. `is_of_type([PhoneNumberType::Mobile])` and `is_of_type([PhoneNumberType::FixedLine])` both match `FixedLineOrMobile`.
- **Parsing from strings:** `PhoneNumberType` implements `FromStr` case-insensitively on PHP names (for example `"fixed_line"`, `"FIXED_LINE"`, `"toll_free"`), returning `Error::UnknownType` on unknown input.

## Format numbers for storage, display and dialing

| Method | Example output (`0470 12 34 56`, `BE`) | Typical use |
| --- | --- | --- |
| `format_e164()` | `+32470123456` | Canonical database keys, deduplication, API payloads |
| `format_international()` | `+32 470 12 34 56` | Display to users in any country |
| `format_national()` | `0470 12 34 56` | Display to users in the same country |
| `format_rfc3966()` | `tel:+32-470-12-34-56` | HTML `<a href="...">` click-to-call links (retains extensions) |
| `format(PhoneNumberFormat)` | Dispatches to one of the four above | Dynamic format selection (`"e164".parse::<PhoneNumberFormat>()`) |
| `format_for_country(origin)` | `00 32 470 12 34 56` (from `"NL"`) | Out-of-country dialing prefix for a caller located in `origin` |
| `format_for_mobile_dialing_in_country(origin, formatted)` | `+32 470 12 34 56` or `""` | Mobile-ready dial string from `origin`; returns `Ok("")` if undialable |

Both `format_for_country` and `format_for_mobile_dialing_in_country` return `Error::UnknownCountry` if `origin` is not a valid geographic region (including `"001"`).

## Equality, `Display`, `Debug` and Serde

- **Equality (`equals` / `not_equals`):** compares canonical E.164 values and ignores extensions. If either operand cannot be parsed, `equals` returns `false` (even for identical unparseable strings).
- **`Display`:** formats as canonical E.164 when parseable, falling back to `raw_number()` when unparseable.
- **`Debug`:** redacts phone number contents so raw numbers do not leak into debug logs.
- **Serde (`Serialize` / `Deserialize`):**
  - **Serialization** writes the canonical E.164 JSON string (always quoted, never numeric) and returns a serialization error if the number cannot be parsed.
  - **Deserialization** reads any JSON string into a `PhoneNumber` without country hints and **does not validate** it. Call `is_valid()` or use `PhoneRule` when accepting external JSON.

## Next steps

- Wire request validation and SQL/JSON model columns in [Validation and models](validation-and-models.md).
- See standalone and Laravel recipes in the [Cookbook](cookbook.md).
