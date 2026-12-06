# Troubleshooting

Look up every `Error` and `CastError` variant, inspect SQL and JSON edge cases, and resolve common validation, parsing and storage issues.

## Error reference

### Core errors (`laravel_rust_phone::Error`)

| Variant | When it happens | Fix |
| --- | --- | --- |
| `Error::Parse` | Input cannot be parsed with the supplied hints, or exceeds 250 Unicode scalar values after trimming | Supply country hints via `.with_countries([...])` for national input, or trim/reject oversized input |
| `Error::UnknownCountry` | Unsupported dialing origin passed to `format_for_country` or `format_for_mobile_dialing_in_country` (including `"001"`) | Validate origin codes with `is_valid_country(code)` before formatting |
| `Error::UnknownType` | Unrecognized string passed to `str::parse::<PhoneNumberType>()` | Use a supported PHP name such as `"mobile"`, `"fixed_line"`, `"voip"` or `"toll_free"` |
| `Error::UnknownFormat` | Unrecognized string passed to `str::parse::<PhoneNumberFormat>()` | Use `"e164"`, `"international"`, `"national"` or `"rfc3966"` |

Unknown country codes passed to `.with_countries([...])` are ignored rather than returning `Error::UnknownCountry`.

### Model cast errors (`laravel_rust_phone::CastError`)

| Variant | When it happens | Fix |
| --- | --- | --- |
| `CastError::MissingCountry` | `RawPhoneNumber::number(hints)` is called on national text with no usable country hint | Select the companion country column in your SQL query and pass it (or `CastCountries`) into `.number(hints)` |
| `CastError::InvalidStoredNumber` | `E164PhoneNumber` reads nonempty stored text whose region cannot be detected (such as a legacy national number without `+`) | Normalize legacy rows to E.164 in a migration, or read the column as `RawPhoneNumber` with a country hint |
| `CastError::Phone(Error)` | Formatting fails while constructing or writing an `E164PhoneNumber` | Validate submitted input with `PhoneRule` before calling `E164PhoneNumber::from_input` |

## Common symptoms and fixes

### `format_e164()` succeeds, but `PhoneRule` or `is_valid()` rejects the number

- **Cause:** Parsing and formatting only check that a string has a recognizable calling code and structure. Strict validity checks the country's numbering plan (length and carrier prefix). For example, `+32470123` parses and formats as `+32470123`, but `is_valid()` is `false`.
- **Fix:** Validate user input with `PhoneRule` or `number.is_valid()`. If you only want length checks (for internal or test numbers), enable `.lenient()` on `PhoneRule` or `.lenient(true)` on `PhoneNumber`.

### `PhoneRule` returns a configuration error instead of a 422 field failure

- **Cause:** Both an allowlist (`allow_types`, `mobile`, `fixed_line`) and a blocklist (`block_types`, `!type` in `parameters`) were populated on the same `PhoneRule`.
- **Fix:** Choose either an allowlist or a blocklist on each rule, not both.

### `PhoneRule` ignores `phone_country` after setting `country_field(...)`

- **Cause:** Calling `.country_field("billing.country")` replaces the implicit `<field>_country` lookup completely. If `billing.country` is absent, `PhoneRule` does not fall back to `phone_country`.
- **Fix:** Pass the exact root-relative path of the country field submitted by that form, or omit `.country_field(...)` when using the default `<field>_country` sibling.

### Valid international numbers fail when `.countries(["BE"])` or `phone_country` is set

- **Cause:** `.countries([...])`, `.default_countries([...])` and a companion country field such as `phone_country` supply parsing hints for national input **and** restrict accepted numbers to those regions.
- **Fix:** Chain `.international()` onto the rule when you want to accept any valid international number while keeping your configured countries and companion field as hints for local input.

### `RawPhoneNumber` serializes `""` or `"0"` as JSON `null`

- **Cause:** By design for PHP Laravel Phone parity, `RawPhoneNumber` preserves explicit `""` and `"0"` in SQL and `.text()`, but treats `None`, `""` and `"0"` as absent during JSON serialization (`null`) and `.number(hints)` (`Ok(None)`).
- **Fix:** Read `.text()` in Rust if you need to inspect raw empty/`"0"` strings, or avoid storing sentinel `"0"` strings in phone columns.

### `serde_json::from_str` accepts an invalid phone number

- **Cause:** `PhoneNumber`'s `Deserialize` implementation stores any string into an unchecked `PhoneNumber` without country hints. Deserialization is not validation.
- **Fix:** Validate incoming request payloads with `PhoneRule` (on a `String` field) or check `number.is_valid()` explicitly after deserialization.

### `format_for_mobile_dialing_in_country` returns `Ok("")`

- **Cause:** The target number cannot be dialed on a mobile handset from the given origin country (for example, a domestic-only toll-free or short number from abroad).
- **Fix:** Check `formatted.is_empty()` and fall back to `format_international()` or hide the click-to-dial action.

### SQLite / Postgres / MySQL trait bounds fail to compile on a `#[model]`

- **Cause:** None of the database driver features are enabled by default.
- **Fix:** Enable the feature matching your database driver (`database-sqlite`, `database-postgres` or `database-mysql`) on `laravel-rust-phone` in `Cargo.toml`.

## Next steps

- Review all validation and model rules in [Validation and models](validation-and-models.md).
- Compare PHP Laravel Phone differences in [Migrating from PHP](migrating-from-php.md).
