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
