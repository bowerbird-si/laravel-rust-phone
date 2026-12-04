use std::{error, fmt, str::FromStr};

/// An error parsing, classifying, or formatting a phone number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The input could not be parsed with the available region context.
    Parse,
    /// The country is outside the supported geographic numbering plans.
    UnknownCountry,
    /// The name does not identify a phone number type.
    UnknownType,
    /// The name does not identify a phone number format.
    UnknownFormat,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Parse => "could not parse phone number",
            Self::UnknownCountry => "unsupported phone number country",
            Self::UnknownType => "unknown phone number type",
            Self::UnknownFormat => "unknown phone number format",
        })
    }
}

impl error::Error for Error {}

/// Output formats supported by PHP's `PhoneNumber::format()`.
///
/// Parse case-insensitive PHP names such as `"rfc3966"` with [FromStr].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum PhoneNumberFormat {
    /// Canonical E.164 representation without an extension.
    E164,
    /// International display with an explicit calling code.
    International,
    /// Display for the destination's numbering plan.
    National,
    /// RFC 3966 telephone URI, including any extension.
    Rfc3966,
}

impl FromStr for PhoneNumberFormat {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.to_ascii_uppercase().as_str() {
            "E164" => Ok(Self::E164),
            "INTERNATIONAL" => Ok(Self::International),
            "NATIONAL" => Ok(Self::National),
            "RFC3966" => Ok(Self::Rfc3966),
            _ => Err(Error::UnknownFormat),
        }
    }
}

impl PhoneNumberFormat {
    pub(crate) fn backend(self) -> phonenumbers_rs::format::PhoneNumberFormat {
        use phonenumbers_rs::format::PhoneNumberFormat as Backend;
        match self {
            PhoneNumberFormat::E164 => Backend::E164,
            PhoneNumberFormat::International => Backend::International,
            PhoneNumberFormat::National => Backend::National,
            PhoneNumberFormat::Rfc3966 => Backend::Rfc3966,
        }
    }
}

/// Number types accepted by PHP's `PhoneNumber::isOfType()`.
///
/// Parse case-insensitive PHP names such as `"fixed_line"` with [FromStr].
/// Emergency, short-code, and standard-rate names are accepted for compatibility.
/// The full-number classifier does not classify short service codes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum PhoneNumberType {
    /// Fixed line.
    FixedLine,
    /// Mobile line.
    Mobile,
    /// Fixed and mobile lines share the same numbering plan.
    FixedLineOrMobile,
    /// Toll-free service.
    TollFree,
    /// Premium-rate service.
    PremiumRate,
    /// Shared-cost service.
    SharedCost,
    /// Voice over IP service.
    Voip,
    /// Personal number.
    PersonalNumber,
    /// Paging service.
    Pager,
    /// Universal access number.
    Uan,
    /// No type matches the number.
    Unknown,
    /// Emergency short service code.
    Emergency,
    /// Voicemail service.
    Voicemail,
    /// Short service number.
    ShortCode,
    /// Standard-rate short service number.
    StandardRate,
}

impl PhoneNumberType {
    /// Return the PHP enum name, such as `"FIXED_LINE"`.
    pub const fn php_name(self) -> &'static str {
        match self {
            Self::FixedLine => "FIXED_LINE",
            Self::Mobile => "MOBILE",
            Self::FixedLineOrMobile => "FIXED_LINE_OR_MOBILE",
            Self::TollFree => "TOLL_FREE",
            Self::PremiumRate => "PREMIUM_RATE",
            Self::SharedCost => "SHARED_COST",
            Self::Voip => "VOIP",
            Self::PersonalNumber => "PERSONAL_NUMBER",
            Self::Pager => "PAGER",
            Self::Uan => "UAN",
            Self::Unknown => "UNKNOWN",
            Self::Emergency => "EMERGENCY",
            Self::Voicemail => "VOICEMAIL",
            Self::ShortCode => "SHORT_CODE",
            Self::StandardRate => "STANDARD_RATE",
        }
    }
}

impl FromStr for PhoneNumberType {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        use PhoneNumberType::*;
        [
            FixedLine,
            Mobile,
            FixedLineOrMobile,
            TollFree,
            PremiumRate,
            SharedCost,
            Voip,
            PersonalNumber,
            Pager,
            Uan,
            Unknown,
            Emergency,
            Voicemail,
            ShortCode,
            StandardRate,
        ]
        .into_iter()
        .find(|kind| kind.php_name().eq_ignore_ascii_case(name))
        .ok_or(Error::UnknownType)
    }
}

impl PhoneNumberType {
    pub(crate) fn from_backend(value: phonenumbers_rs::region_meta::PhoneNumberType) -> Self {
        use phonenumbers_rs::region_meta::PhoneNumberType as Backend;
        match value {
            Backend::FixedLine => Self::FixedLine,
            Backend::Mobile => Self::Mobile,
            Backend::FixedLineOrMobile => Self::FixedLineOrMobile,
            Backend::TollFree => Self::TollFree,
            Backend::PremiumRate => Self::PremiumRate,
            Backend::SharedCost => Self::SharedCost,
            Backend::Voip => Self::Voip,
            Backend::PersonalNumber => Self::PersonalNumber,
            Backend::Pager => Self::Pager,
            Backend::Uan => Self::Uan,
            Backend::Voicemail => Self::Voicemail,
            Backend::Unknown | Backend::NoMatch => Self::Unknown,
        }
    }
}
