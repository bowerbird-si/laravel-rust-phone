# PHP conformance

The oracle is Laravel Phone 6.1.0 running on the PHP image pinned in `parity.toml`.
Composer locks the package, Laravel and the PHP libphonenumber implementation.

Each file under `cases/` lists inputs. Each case has a stable `id`, a shared
`ability` from `parity.toml`, and an `input` object. An optional `error` declares
the expected PHP exception category. The generator fails on an unexpected
exception or error category. Fixtures record the same inputs with the value or
error PHP returned in `expected`, plus a `generated_by` provenance header.
The fixture count is the sum of the cases across all generated JSON files.

Run `scripts/kit parity regenerate` to update the fixtures and
`scripts/kit parity check` to verify byte-identical regeneration. Use the case
ID in any assertion failure. Changes to the shared fixture format need a
version bump in the provenance header and coordination with the Go port.
