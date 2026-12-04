# Use rlibphonenumber with the oracle's metadata release

The PHP oracle uses libphonenumber 9.0.44 data through giggsey/libphonenumber-for-php-lite.
The Rust core pins rlibphonenumber 2.2.17, which embeds the corresponding metadata release
and provides region-specific validation, possible-length validation and both dialing formats.
The core keeps backend types private so changing engines does not change application types.

A comparison against 1,004 distinct PHP example numbers checked region, type, validity, and
E.164, international, national and RFC 3966 formatting. phonenumber 0.3.10+9.0.33 differed
on 32 examples, including seven canonical numbers that changed digits. Giving that same engine
the Google 9.0.44 metadata removed seven formatting differences but left the seven canonical
changes and 18 other differences. For example, it formatted the Russian toll-free number
`+78001234567` as `+7001234567`. The two rlibphonenumber releases tested gave zero differences
with 2.2.17 and one national-format difference with 2.2.18 (metadata 9.0.45).
The shared PHP cases exercise the public API, including dialing, separately from this selection
comparison.
