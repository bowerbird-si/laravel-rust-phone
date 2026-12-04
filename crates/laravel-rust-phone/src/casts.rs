use std::{error, fmt};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{Error, PhoneNumber, is_valid_country};

/// Failure converting a phone number into or out of a model column.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CastError {
    /// A raw number cannot be resolved with the available region context.
    MissingCountry,
    /// The stored E.164 column does not contain a number with a known region.
    InvalidStoredNumber,
    /// The submitted number could not be formatted for storage.
    Phone(Error),
}

impl fmt::Display for CastError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCountry => formatter.write_str("missing country context for raw phone number"),
            Self::InvalidStoredNumber => {
                formatter.write_str("stored phone number has no international region")
            }
            Self::Phone(error) => error.fmt(formatter),
        }
    }
}

impl error::Error for CastError {}

impl From<Error> for CastError {
    fn from(error: Error) -> Self {
        Self::Phone(error)
    }
}

/// Ordered region hints used by PHP's `PhoneNumberCast`.
#[derive(Clone, Debug)]
pub struct CastCountries {
    attribute: String,
    parameters: Vec<String>,
}

impl CastCountries {
    /// Configure hints for the phone attribute, such as `"phone"`.
    pub fn new(attribute: impl Into<String>) -> Self {
        Self {
            attribute: attribute.into(),
            parameters: Vec::new(),
        }
    }

    /// Append literal countries or names of other model attributes in order.
    pub fn parameters(mut self, parameters: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.parameters.extend(parameters.into_iter().map(Into::into));
        self
    }

    /// Resolve hints from supplied attributes and then the implicit `<attribute>_country` field.
    ///
    /// The lookup closure can read model attributes or traverse their dotted paths.
    pub fn resolve(&self, mut lookup: impl FnMut(&str) -> Option<String>) -> Vec<String> {
        let implicit = format!("{}_country", self.attribute);
        self.parameters
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(implicit.as_str()))
            .map(|parameter| match lookup(parameter) {
                Some(value) if !matches!(value.as_str(), "" | "0") => value,
                _ => parameter.to_owned(),
            })
            .filter(|value| is_valid_country(value))
            .collect()
    }
}

/// A nullable E.164 model value, corresponding to PHP's `E164PhoneNumberCast`.
///
/// Construct from submitted text with hints, or read an existing SQL text
/// value with [Self::from_stored]. Missing values bind as SQL NULL.
#[derive(Clone, Default)]
pub struct E164PhoneNumber(Option<E164Value>);

#[derive(Clone)]
struct E164Value {
    number: PhoneNumber,
    canonical: String,
}

impl fmt::Debug for E164PhoneNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("E164PhoneNumber")
            .field("present", &self.0.is_some())
            .finish()
    }
}

impl E164PhoneNumber {
    /// Normalize a submitted phone number to E.164 for storage.
    pub fn from_number(number: PhoneNumber) -> Result<Self, CastError> {
        let canonical = number.format_e164()?;
        Ok(Self(Some(E164Value { number, canonical })))
    }

    /// Normalize submitted text using explicit ordered country hints.
    ///
    /// Absent input, an empty string, and the string `"0"` yield a missing column value.
    pub fn from_input(
        value: Option<&str>,
        countries: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Result<Self, CastError> {
        present(value)
            .map(|value| Self::from_number(PhoneNumber::new(value).with_countries(countries)))
            .transpose()
            .map(Option::unwrap_or_default)
    }

    /// Read stored international text, preserving its original spelling.
    ///
    /// A number without a resolved region is rejected on read, even if its
    /// digits could be normalized on write. Strict validity is a separate check.
    pub fn from_stored(value: Option<&str>) -> Result<Self, CastError> {
        let Some(value) = present(value) else {
            return Ok(Self::default());
        };
        let number = PhoneNumber::new(value);
        if number.country().is_none() {
            return Err(CastError::InvalidStoredNumber);
        }
        Self::from_number(number)
    }

    /// Return the phone value, including any original formatting.
    pub fn number(&self) -> Option<&PhoneNumber> {
        self.0.as_ref().map(|value| &value.number)
    }

    /// Return the canonical E.164 text for storage and model serialization.
    pub fn text(&self) -> Option<&str> {
        self.0.as_ref().map(|value| value.canonical.as_str())
    }
}

impl Serialize for E164PhoneNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.text().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for E164PhoneNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Option::<String>::deserialize(deserializer)?;
        Self::from_stored(value.as_deref()).map_err(serde::de::Error::custom)
    }
}

/// A nullable raw model value, corresponding to PHP's `RawPhoneNumberCast`.
///
/// Storage keeps the submitted spelling. Resolve national text with the
/// model's country attributes at read time.
#[derive(Clone, Default)]
pub struct RawPhoneNumber(Option<String>);

impl fmt::Debug for RawPhoneNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RawPhoneNumber")
            .field("present", &self.0.is_some())
            .finish()
    }
}

impl RawPhoneNumber {
    /// Store the exact submitted text, with `None` representing SQL NULL.
    pub fn new(value: Option<String>) -> Self {
        Self(value)
    }

    /// Return the exact stored text, including an explicit empty string.
    pub fn text(&self) -> Option<&str> {
        self.0.as_deref()
    }

    /// Resolve the model's phone value using ordered country hints.
    ///
    /// Legacy empty strings and `"0"` read as missing. A national value with
    /// no usable hint returns [CastError::MissingCountry].
    pub fn number(
        &self,
        countries: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Result<Option<PhoneNumber>, CastError> {
        let Some(raw) = present(self.text()) else {
            return Ok(None);
        };
        let number = PhoneNumber::new(raw).with_countries(countries);
        let country = number.country().ok_or(CastError::MissingCountry)?;
        Ok(Some(number.with_countries([country])))
    }
}

impl From<PhoneNumber> for RawPhoneNumber {
    fn from(value: PhoneNumber) -> Self {
        Self::new(Some(value.raw_number().to_owned()))
    }
}

impl Serialize for RawPhoneNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        present(self.text()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RawPhoneNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<String>::deserialize(deserializer).map(Self)
    }
}

fn present(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !matches!(*text, "" | "0"))
}

#[cfg(any(
    feature = "database-mysql",
    feature = "database-postgres",
    feature = "database-sqlite"
))]
mod database {
    use std::borrow::Cow;

    use laravel::db::{AnyRow, Decode, Value};

    use super::{E164PhoneNumber, RawPhoneNumber};

    impl Decode for E164PhoneNumber {
        const NULLABLE: bool = true;

        fn decode(row: &AnyRow, index: usize) -> laravel::Result<Self> {
            let text = Option::<String>::decode(row, index)?;
            Ok(Self::from_stored(text.as_deref())?)
        }
    }

    impl<'a> From<&'a E164PhoneNumber> for Value<'a> {
        fn from(phone: &'a E164PhoneNumber) -> Self {
            Value::Text(phone.text().map(Cow::Borrowed))
        }
    }

    impl From<E164PhoneNumber> for Value<'static> {
        fn from(phone: E164PhoneNumber) -> Self {
            Value::Text(phone.0.map(|value| Cow::Owned(value.canonical)))
        }
    }

    impl Decode for RawPhoneNumber {
        const NULLABLE: bool = true;

        fn decode(row: &AnyRow, index: usize) -> laravel::Result<Self> {
            Option::<String>::decode(row, index).map(Self::new)
        }
    }

    impl From<RawPhoneNumber> for Value<'static> {
        fn from(phone: RawPhoneNumber) -> Self {
            Value::Text(phone.0.map(Cow::Owned))
        }
    }

    impl<'a> From<&'a RawPhoneNumber> for Value<'a> {
        fn from(phone: &'a RawPhoneNumber) -> Self {
            Value::Text(phone.text().map(Cow::Borrowed))
        }
    }
}
