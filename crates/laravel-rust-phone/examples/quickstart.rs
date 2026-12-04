//! Quick start from the README.

use laravel_rust_phone::{Error, phone};

fn main() -> Result<(), Error> {
    let number = phone("0470 12 34 56").with_countries(["BE"]);

    assert!(number.is_valid());
    assert_eq!(number.format_e164()?, "+32470123456");
    assert_eq!(number.format_international()?, "+32 470 12 34 56");
    assert_eq!(number.format_national()?, "0470 12 34 56");

    Ok(())
}
