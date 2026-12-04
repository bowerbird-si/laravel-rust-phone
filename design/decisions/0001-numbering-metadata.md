# Match the oracle’s metadata and keep phone text out of diagnostics

The PHP oracle uses libphonenumber 9.0.44 data through giggsey/libphonenumber-for-php-lite.
The Rust core pins phonenumbers-rs 0.1.2, which follows the same metadata release and
provides region-specific validation, possible-length validation and both dialing formats.
The core keeps backend types private so changing engines does not change application types.

A comparison against 1,004 distinct PHP example numbers checked region, type, validity, and
E.164, international, national and RFC 3966 formatting. phonenumber 0.3.10+9.0.33 differed
on 32 examples, including seven canonical numbers that changed digits. Giving that same engine
the Google 9.0.44 metadata removed seven formatting differences but left the seven canonical
changes and 18 other differences. For example, it formatted the Russian toll-free number
`+78001234567` as `+7001234567`.

rlibphonenumber 2.2.17 matched the sample but emits phone data at trace level. The release
audit reproduced that behavior. phonenumbers-rs performs the required operations without
a production logging dependency and matched the same 1,004 examples across all measured
fields. A test installs a trace-level logger and checks that
validating, formatting, and rejecting phone input do not emit its contents. Debug output
also omits phone data. Display and Serde still provide the documented representations.
