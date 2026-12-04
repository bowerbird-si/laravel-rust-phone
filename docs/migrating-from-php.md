# Migrating from PHP

Each propaganistas/laravel-phone call and its Rust equivalent.

| PHP | Rust |
| --- | --- |
| `phone($number, $countries)` | `phone(number).with_countries(countries)` |
| `phone($number, $countries, $format)` | `phone(number).with_countries(countries).format(format)` |
| `PhoneNumber::toJson()` | `serde_json::to_string(&number)` |
| `serialize($phone)` / `unserialize($encoded)` | Serialize and deserialize a canonical E.164 string through Serde. |

PHP's object serialization stores an array with a `number` field. Convert old
serialized objects to E.164 text before importing them. Rust's JSON
representation is always a string, including for numbers made entirely of digits.
Use Rust extension traits for application-specific methods that PHP adds with
`macro()` or `mixin()`.


Use `PhoneRule` as a typed validator rule. The `parameters` builder accepts the
options from PHP's string rule. Defaults are local to the rule, and
`validation.phone` templates come from the application. Malformed country
fields return a normal field error.

Pass region hints explicitly when constructing an E.164 column or resolving
a raw value. A missing raw value stores SQL NULL. Historical empty strings
and `"0"` still read as missing. Raw serialization preserves the submitted
text even when country resolution would fail.

The Rust parser normalizes Unicode decimal digits such as Devanagari, which
the pinned PHP parser rejects. Both parsers limit input to 250 characters after
trimming ASCII whitespace.
