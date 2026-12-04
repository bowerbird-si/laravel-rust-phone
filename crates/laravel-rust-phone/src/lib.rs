//! Parse, validate, format, and store phone numbers in Laravel for Rust.
//!
//! A port of [propaganistas/laravel-phone](https://github.com/Propaganistas/Laravel-Phone) to Laravel for Rust.
//!
//! ```
//! assert_eq!(laravel_rust_phone::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub use laravel_rust_phone_core::*;

mod casts;
pub use casts::{CastCountries, CastError, E164PhoneNumber, RawPhoneNumber};
mod rule;
pub use rule::{PHONE_VALIDATION_KEY, PhoneRule};

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_phone::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
