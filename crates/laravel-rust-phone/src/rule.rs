use std::borrow::Cow;

use laravel::validation::{Field, InputObject, InputValue, Rule, RuleError, ValidationRule};

use crate::{PhoneNumber, PhoneNumberType, is_valid_country};

/// The PHP translation key for a rejected phone field.
pub const PHONE_VALIDATION_KEY: &str = "validation.phone";

const DEFAULT_MESSAGE: &str = "The :attribute field must be a valid phone number.";

/// A data-aware Laravel validation rule, corresponding to PHP's `Rules\Phone`.
///
/// Each rule has its own country configuration. Clone a rule with application
/// defaults when several fields share them.
///
/// ```
/// use laravel::validation::Rule;
/// use laravel_rust_phone::PhoneRule;
///
/// let rule: Rule = PhoneRule::new().countries(["BE"]).mobile().into_rule();
/// ```
#[derive(Clone, Debug, Default)]
pub struct PhoneRule {
    countries: Vec<String>,
    default_countries: Vec<String>,
    country_field: Option<String>,
    allowed: Vec<PhoneNumberType>,
    blocked: Vec<PhoneNumberType>,
    parameters: Vec<String>,
    international: bool,
    lenient: bool,
    message: Option<String>,
}

impl PhoneRule {
    /// Construct a strict rule without region hints or type limits, as in PHP.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append country restrictions and parsing hints, as in PHP's `country()`.
    pub fn countries(mut self, countries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.countries.extend(countries.into_iter().map(Into::into));
        self
    }

    /// Set defaults to use when the rule provides no explicit countries.
    ///
    /// Corresponds to PHP's `setDefaultCountry()`, scoped to this rule and its clones.
    pub fn default_countries(mut self, countries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.default_countries = countries.into_iter().map(Into::into).collect();
        self
    }

    /// Choose an explicit country field, corresponding to PHP's `countryField()`.
    ///
    /// A dotted path is relative to the request root. An absent explicit field
    /// leaves the rule's other hints available.
    pub fn country_field(mut self, field: impl Into<String>) -> Self {
        self.country_field = Some(field.into());
        self
    }

    /// Append allowed types, as in PHP's `type()`.
    ///
    /// Combining a nonempty allowlist and blocklist produces a configuration error.
    pub fn allow_types(mut self, types: impl IntoIterator<Item = PhoneNumberType>) -> Self {
        self.allowed.extend(types);
        self
    }

    /// Append disallowed types, as in PHP's `notType()`.
    ///
    /// Combining a nonempty allowlist and blocklist produces a configuration error.
    pub fn block_types(mut self, types: impl IntoIterator<Item = PhoneNumberType>) -> Self {
        self.blocked.extend(types);
        self
    }

    /// Allow mobile and fixed-line-or-mobile numbers, as in PHP's `mobile()`.
    pub fn mobile(self) -> Self {
        self.allow_types([PhoneNumberType::Mobile])
    }

    /// Allow fixed and fixed-line-or-mobile numbers, as in PHP's `fixed_line()`.
    pub fn fixed_line(self) -> Self {
        self.allow_types([PhoneNumberType::FixedLine])
    }

    /// Validate possible lengths, as in PHP's `lenient()`.
    pub fn lenient(mut self) -> Self {
        self.lenient = true;
        self
    }

    /// Accept international destinations outside the configured country list.
    ///
    /// National numbers still use the configured countries as parsing hints.
    /// This is PHP's `international()`.
    pub fn international(mut self) -> Self {
        self.international = true;
        self
    }

    /// Append trusted configuration tokens corresponding to PHP's `setParameters()`.
    ///
    /// Use tokens such as `"BE"`, `"mobile"`, `"!voip"`, or `"lenient"`.
    /// Field tokens are resolved against the actual request at validation time.
    pub fn parameters(mut self, parameters: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.parameters.extend(parameters.into_iter().map(Into::into));
        self
    }

    /// Set the `validation.phone` template from the application's message catalog.
    ///
    /// Laravel renders placeholders such as `:attribute` as part of validation.
    pub fn message(mut self, template: impl Into<String>) -> Self {
        self.message = Some(template.into());
        self
    }

    /// Convert to a Laravel rule for a runtime rules collection.
    ///
    /// This is the typed equivalent of PHP's `Rule::phone()` factory.
    pub fn into_rule(self) -> Rule {
        Rule::custom(self)
    }
}

impl ValidationRule for PhoneRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let options = Options::resolve(self, field);
        if !options.allowed.is_empty() && !options.blocked.is_empty() {
            return Err(laravel::Error::msg("phone rule cannot combine allowed and blocked types").into());
        }

        let reject = || field.reject(self.message.as_deref().unwrap_or(DEFAULT_MESSAGE));
        let Ok(country) = country_value(options.country_field(field)) else {
            return Err(reject());
        };
        let configured = if options.countries.is_empty() {
            &self.default_countries
        } else {
            &options.countries
        };
        let countries: Vec<_> = country
            .iter()
            .map(Cow::as_ref)
            .chain(configured.iter().map(String::as_str))
            .filter(|value| !matches!(*value, "" | "0"))
            .collect();

        let Some(value) = field.value.and_then(scalar_text) else {
            return Err(reject());
        };
        let number = PhoneNumber::new(value.into_owned())
            .with_countries(countries.iter().copied())
            .lenient(options.lenient);

        if !options.international && !countries.is_empty() && !number.is_of_country(countries.iter().copied())
        {
            return Err(reject());
        }
        if !options.allowed.is_empty() && !number.is_of_type(options.allowed).unwrap_or_default() {
            return Err(reject());
        }
        if !options.blocked.is_empty() && !matches!(number.is_of_type(options.blocked), Ok(false)) {
            return Err(reject());
        }
        if !number.is_valid() {
            return Err(reject());
        }

        Ok(())
    }
}

struct Options<'a> {
    countries: Vec<String>,
    allowed: Vec<PhoneNumberType>,
    blocked: Vec<PhoneNumberType>,
    country_field: Option<Cow<'a, str>>,
    lenient: bool,
    international: bool,
}

impl<'a> Options<'a> {
    fn resolve(rule: &'a PhoneRule, field: &Field<'_>) -> Self {
        let mut options = Self {
            countries: rule.countries.clone(),
            allowed: rule.allowed.clone(),
            blocked: rule.blocked.clone(),
            country_field: rule.country_field.as_deref().map(Cow::Borrowed),
            lenient: rule.lenient,
            international: rule.international,
        };
        for token in &rule.parameters {
            if let Some(kind) = token.strip_prefix('!').and_then(|value| value.parse().ok()) {
                options.blocked.push(kind);
            } else if token.eq_ignore_ascii_case("lenient") {
                options.lenient = true;
            } else if token.eq_ignore_ascii_case("international") {
                options.international = true;
            } else if let Ok(kind) = token.parse() {
                options.allowed.push(kind);
            } else {
                let key = expand_wildcards(token, field);
                if input_at(field.input, &key).is_some() {
                    options.country_field = Some(key);
                } else if is_valid_country(token) {
                    options.countries.push(token.clone());
                }
            }
        }
        options
    }

    fn country_field<'input>(&self, field: &Field<'input>) -> Option<&'input InputValue> {
        if let Some(explicit) = &self.country_field {
            return input_at(field.input, explicit);
        }
        input_at(field.input, &format!("{}_country", field.name))
    }
}

fn input_at<'a>(input: &'a InputObject, path: &str) -> Option<&'a InputValue> {
    if let Some(value) = input.get(path) {
        return Some(value);
    }
    let mut keys = path.split('.');
    let head = input.get(keys.next()?)?;
    keys.try_fold(head, |value, segment| {
        if let Some(items) = value.as_array() {
            items.get(segment.parse::<usize>().ok()?)
        } else {
            value.get(segment)
        }
    })
}

fn expand_wildcards<'a>(path: &'a str, field: &Field<'_>) -> Cow<'a, str> {
    if !path.contains('*') {
        return Cow::Borrowed(path);
    }

    let concrete: Vec<_> = field.name.split('.').collect();
    let mut value = concrete.first().and_then(|key| field.input.get(*key));
    let mut indices = concrete.iter().copied().skip(1).filter(|segment| {
        let collection = value.is_some_and(InputValue::is_array);
        value = value.and_then(|value| {
            if let Some(items) = value.as_array() {
                items.get(segment.parse::<usize>().ok()?)
            } else {
                value.get(segment)
            }
        });
        collection
    });
    let mut same_prefix = true;
    let path = path
        .split('.')
        .enumerate()
        .map(|(index, segment)| {
            if segment == "*" {
                let fallback = indices.next();
                if same_prefix {
                    concrete.get(index).copied().unwrap_or(segment)
                } else {
                    fallback.unwrap_or(segment)
                }
            } else {
                same_prefix &= concrete.get(index).is_some_and(|part| *part == segment);
                segment
            }
        })
        .collect::<Vec<_>>()
        .join(".");
    Cow::Owned(path)
}

fn scalar_text(value: &InputValue) -> Option<Cow<'_, str>> {
    if let Some(text) = value.as_str() {
        Some(Cow::Borrowed(text))
    } else if let Some(number) = value.as_number() {
        integral_text(&number.to_string()).map(Cow::Owned)
    } else if let Some(value) = value.as_bool() {
        Some(Cow::Borrowed(if value { "1" } else { "" }))
    } else {
        None
    }
}

// JSON decimals and exponents can encode an integer. Preserve its exact digits
// by shifting the decimal point in the text instead of rounding an f64.
fn integral_text(raw: &str) -> Option<String> {
    if !raw.contains(['.', 'e', 'E']) {
        return Some(raw.to_owned());
    }
    let (mantissa, exponent) = match raw.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
        None => (raw, 0),
    };
    let (sign, mantissa) = mantissa
        .strip_prefix('-')
        .map_or(("", mantissa), |digits| ("-", digits));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let magnitude = format!("{whole}{fraction}");
    let digits = magnitude.trim_start_matches('0');
    if digits.is_empty() {
        return Some("0".to_owned());
    }

    let shift = exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    if shift < 0 {
        let split = digits.len().checked_sub(shift.unsigned_abs() as usize)?;
        let (integer, remainder) = digits.split_at(split);
        return remainder
            .bytes()
            .all(|digit| digit == b'0')
            .then(|| format!("{sign}{integer}"));
    }

    let zeros = shift as usize;
    if sign.len() + digits.len() + zeros > 250 {
        return None;
    }
    Some(format!("{sign}{digits}{}", "0".repeat(zeros)))
}

fn country_value(value: Option<&InputValue>) -> Result<Option<Cow<'_, str>>, ()> {
    match value {
        None => Ok(None),
        Some(value) if value.is_null() => Ok(None),
        Some(value) => scalar_text(value).map(Some).ok_or(()),
    }
}

#[cfg(test)]
mod tests {
    use super::integral_text;

    #[test]
    fn numeric_inputs_are_normalized_without_rounding() {
        assert_eq!(integral_text("6502530000.0").as_deref(), Some("6502530000"));
        assert_eq!(integral_text("6.50253e9").as_deref(), Some("6502530000"));
        assert_eq!(integral_text("650253000000e-2").as_deref(), Some("6502530000"));
        assert_eq!(integral_text("6502530000.00000000001"), None);
        assert_eq!(integral_text("6502530000.00001"), None);
        assert_eq!(integral_text("65025300001e-1"), None);
        assert_eq!(integral_text("6e300"), None);
    }
}
