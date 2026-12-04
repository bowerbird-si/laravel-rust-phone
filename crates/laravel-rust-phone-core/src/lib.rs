//! Phone numbers with ordered region hints, validity checks and standard formatting.
//!
//! ```
//! use laravel_rust_phone_core::phone;
//!
//! let number = phone("0470 12 34 56").with_countries(["BE"]);
//! assert!(number.is_valid());
//! assert_eq!(number.format_e164()?, "+32470123456");
//! # Ok::<(), laravel_rust_phone_core::Error>(())
//! ```

mod formats;
mod number;

pub use formats::{Error, PhoneNumberFormat, PhoneNumberType};
pub use number::{ParsedNumber, PhoneNumber, is_valid_country, phone};
