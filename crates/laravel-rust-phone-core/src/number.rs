use std::fmt;

use phonenumbers_rs::{
    PhoneNumber as BackendNumber,
    format::{format_number, format_number_for_mobile_dialing, format_out_of_country_calling_number},
    parse,
    validation::{
        country_code_for_region, is_possible_number, is_valid_number_for_region, national_significant_number,
        number_type, region_code_for_number,
    },
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{Error, PhoneNumberFormat, PhoneNumberType};

/// Submitted phone text and its parsing context, corresponding to PHP's `PhoneNumber`.
///
/// Constructing a value preserves the input. Check [Self::is_valid] when
/// accepting a number from a user. Formatting only requires a parseable value.
#[derive(Clone)]
pub struct PhoneNumber {
    raw: String,
    countries: Vec<String>,
    lenient: bool,
}

/// A parsed number corresponding to PHP's `PhoneNumber::toLibPhoneObject()`.
#[derive(Clone)]
pub struct ParsedNumber(BackendNumber);

impl fmt::Debug for PhoneNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("PhoneNumber").finish_non_exhaustive()
    }
}

impl fmt::Debug for ParsedNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ParsedNumber").finish_non_exhaustive()
    }
}

impl ParsedNumber {
    /// Return the numeric calling code, for example `32` for Belgium.
    pub fn calling_code(&self) -> u32 {
        self.0.country_code.unwrap_or_default()
    }

    /// Return the national significant digits, preserving leading zeros.
    pub fn national_number(&self) -> String {
        national_significant_number(&self.0)
    }

    /// Return the extension when one was present.
    pub fn extension(&self) -> Option<&str> {
        self.0.extension.as_deref()
    }
}

/// Construct submitted phone text, corresponding to the PHP `phone()` helper.
///
/// ```
/// use laravel_rust_phone_core::phone;
/// assert!(phone("+32470123456").is_valid());
/// ```
pub fn phone(number: impl Into<String>) -> PhoneNumber {
    PhoneNumber::new(number)
}

/// Check whether a country can be used as a dialing origin or parsing hint.
///
/// This is PHP's `PhoneNumber::isValidCountry()`. Use a case-insensitive
/// numbering-plan region, such as `"BE"` or `"XK"`.
pub fn is_valid_country(country: &str) -> bool {
    geographic_region(country).is_some()
}

fn geographic_region(country: &str) -> Option<String> {
    let candidate = country.to_ascii_uppercase();
    (candidate.len() == 2 && country_code_for_region(&candidate) != 0).then_some(candidate)
}

fn regions(countries: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<String> {
    let mut hints = Vec::new();
    for region in countries
        .into_iter()
        .filter_map(|country| geographic_region(country.as_ref()))
    {
        if !hints.contains(&region) {
            hints.push(region);
        }
    }
    hints
}

impl PhoneNumber {
    /// Construct a number without country hints, as in PHP's constructor.
    pub fn new(number: impl Into<String>) -> Self {
        Self {
            raw: number.into(),
            countries: Vec::new(),
            lenient: false,
        }
    }

    /// Replace the ordered country hints used for national input.
    ///
    /// The PHP constructor accepts one hint or a list. Unknown codes are
    /// ignored, and the number's own international prefix has precedence.
    pub fn with_countries(mut self, countries: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.countries = regions(countries);
        self
    }

    /// Enable or disable PHP's `lenient()` mode.
    ///
    /// Lenient checks require a possible length. Strict checks also use
    /// region-specific numbering patterns.
    pub fn lenient(mut self, enabled: bool) -> Self {
        self.lenient = enabled;
        self
    }

    fn resolve_country<'a>(&self, hints: &'a [String]) -> Option<&'a str> {
        if let Ok(number) = self.parse_with_region(None) {
            return region_code_for_number(&number);
        }

        for hint in hints {
            let Ok(number) = self.parse_with_region(Some(hint)) else {
                continue;
            };
            if self.lenient {
                if is_possible_number(&number) {
                    return Some(hint);
                }
            } else if is_valid_number_for_region(&number, Some(hint)) {
                return region_code_for_number(&number);
            }
        }
        None
    }

    /// Return the region code identified by PHP's `getCountry()`.
    ///
    /// Non-geographic numbers can return `"001"`. An international number
    /// with an unresolved region can return `None` and still format.
    pub fn country(&self) -> Option<String> {
        self.resolve_country(&self.countries).map(str::to_owned)
    }

    /// Re-evaluate the original input with these candidate regions.
    ///
    /// Like PHP's `isOfCountry()`, this leaves the original hints intact.
    pub fn is_of_country(&self, countries: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
        let countries: Vec<_> = countries.into_iter().collect();
        let hints = regions(countries.iter().map(AsRef::as_ref));
        let Some(region) = self.resolve_country(&hints) else {
            return false;
        };
        countries
            .iter()
            .any(|country| country.as_ref().eq_ignore_ascii_case(region))
    }

    fn parse_with_region(&self, region: Option<&str>) -> Result<BackendNumber, Error> {
        // PHP trims its ASCII trim characters before counting Unicode characters.
        let input = self.raw.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}']);
        if input.chars().nth(250).is_some() {
            return Err(Error::Parse);
        }
        parse(input, region, false).map_err(|_| Error::Parse)
    }

    /// Parse the raw input, equivalent to PHP's `toLibPhoneObject()`.
    pub fn parse(&self) -> Result<ParsedNumber, Error> {
        self.parse_with_region(self.resolve_country(&self.countries))
            .map(ParsedNumber)
    }

    /// Check validity in the resolved region, as in PHP's `isValid()`.
    pub fn is_valid(&self) -> bool {
        let region = self.resolve_country(&self.countries);
        let Ok(number) = self.parse_with_region(region) else {
            return false;
        };
        if self.lenient {
            is_possible_number(&number)
        } else {
            region.is_some() && is_valid_number_for_region(&number, region)
        }
    }

    /// Classify the parsed number, as in PHP's `getType()`.
    pub fn number_type(&self) -> Result<PhoneNumberType, Error> {
        self.parse()
            .map(|number| PhoneNumberType::from_backend(number_type(&number.0)))
    }

    /// Check for any of the requested types, as in PHP's `isOfType()`.
    ///
    /// A fixed-line-or-mobile number matches either of those requested types.
    pub fn is_of_type(&self, types: impl IntoIterator<Item = PhoneNumberType>) -> Result<bool, Error> {
        let actual = self.number_type()?;
        Ok(types.into_iter().any(|requested| {
            actual == requested
                || (actual == PhoneNumberType::FixedLineOrMobile
                    && matches!(requested, PhoneNumberType::FixedLine | PhoneNumberType::Mobile))
        }))
    }

    /// Format the parsed number, as in PHP's `format()`.
    pub fn format(&self, format: PhoneNumberFormat) -> Result<String, Error> {
        Ok(format_number(&self.parse()?.0, format.backend()))
    }

    /// Format for international display, as in PHP's `formatInternational()`.
    pub fn format_international(&self) -> Result<String, Error> {
        self.format(PhoneNumberFormat::International)
    }

    /// Format for national display, as in PHP's `formatNational()`.
    pub fn format_national(&self) -> Result<String, Error> {
        self.format(PhoneNumberFormat::National)
    }

    /// Format as a canonical E.164 string, as in PHP's `formatE164()`.
    pub fn format_e164(&self) -> Result<String, Error> {
        self.format(PhoneNumberFormat::E164)
    }

    /// Format as a telephone URI, as in PHP's `formatRFC3966()`.
    pub fn format_rfc3966(&self) -> Result<String, Error> {
        self.format(PhoneNumberFormat::Rfc3966)
    }

    /// Format for a dialing origin, as in PHP's `formatForCountry()`.
    pub fn format_for_country(&self, origin: &str) -> Result<String, Error> {
        let region = geographic_region(origin).ok_or(Error::UnknownCountry)?;
        Ok(format_out_of_country_calling_number(&self.parse()?.0, &region))
    }

    /// Format a number for mobile dialing, as in PHP's `formatForMobileDialingInCountry()`.
    ///
    /// Returns an empty string when the number cannot be dialed on mobile
    /// from that country.
    pub fn format_for_mobile_dialing_in_country(
        &self,
        origin: &str,
        with_formatting: bool,
    ) -> Result<String, Error> {
        let region = geographic_region(origin).ok_or(Error::UnknownCountry)?;
        Ok(format_number_for_mobile_dialing(
            &self.parse()?.0,
            &region,
            with_formatting,
        ))
    }

    /// Compare formatted E.164 values, as in PHP's `equals()`.
    ///
    /// Both values need to be parseable. Extensions do not affect the result.
    pub fn equals(&self, other: &Self) -> bool {
        let (Ok(left), Ok(right)) = (self.format_e164(), other.format_e164()) else {
            return false;
        };
        left == right
    }

    /// Return the complement of PHP's `equals()`, including on a parse error.
    pub fn not_equals(&self, other: &Self) -> bool {
        !self.equals(other)
    }

    /// Return the original input, as in PHP's `getRawNumber()`.
    pub fn raw_number(&self) -> &str {
        &self.raw
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.format_e164() {
            Ok(number) => formatter.write_str(&number),
            Err(_) => formatter.write_str(self.raw_number()),
        }
    }
}

impl Serialize for PhoneNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = self.format_e164().map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&value)
    }
}

impl<'de> Deserialize<'de> for PhoneNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::new)
    }
}
