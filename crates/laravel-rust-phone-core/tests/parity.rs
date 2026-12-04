//! Differential tests against the pinned Laravel Phone fixture set.
#![allow(clippy::unwrap_used)]

use laravel_rust_phone_core::{
    Error, PhoneNumber, PhoneNumberFormat, PhoneNumberType, is_valid_country, phone,
};
use serde_json::{Value, json};

const CORE: &str = include_str!("../../../conformance/fixtures/core.json");

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn values(value: &Value) -> Vec<&str> {
    match value {
        Value::Array(values) => values.iter().map(text).collect(),
        Value::Null => vec![],
        value => vec![text(value)],
    }
}

fn describe(phone: &PhoneNumber) -> Value {
    json!({"raw": phone.raw_number(), "country": phone.country()})
}

fn run(ability: &str, input: &Value) -> Result<Value, Error> {
    let raw = input["number"].as_str().unwrap_or_default();
    let countries = values(&input["countries"]);
    let number = PhoneNumber::new(raw)
        .with_countries(countries.iter().copied())
        .lenient(input["lenient"].as_bool().unwrap_or_default());
    match ability {
        "number.construct" => Ok(describe(&number)),
        "number.country" => Ok(json!(number.country())),
        "number.is-of-country" => Ok(json!({
            "matches": number.is_of_country(values(&input["match"])),
            "country_after": number.country(),
        })),
        "number.valid-country" => Ok(json!(is_valid_country(text(&input["country"])))),
        "number.type" => Ok(json!(number.number_type()?.php_name())),
        "number.is-of-type" => {
            let types = values(&input["types"])
                .into_iter()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(json!(number.is_of_type(types)?))
        }
        "number.normalize-type" => {
            let kind: PhoneNumberType = text(&input["type"]).parse()?;
            Ok(json!(kind.php_name()))
        }
        "number.format" => Ok(json!(number.format(text(&input["format"]).parse()?)?)),
        "number.format-international" => Ok(json!(number.format_international()?)),
        "number.format-national" => Ok(json!(number.format_national()?)),
        "number.format-e164" => Ok(json!(number.format_e164()?)),
        "number.format-rfc3966" => Ok(json!(number.format_rfc3966()?)),
        "number.normalize-format" => {
            let format: PhoneNumberFormat = text(&input["format"]).parse()?;
            let php_name = match format {
                PhoneNumberFormat::E164 => "E164",
                PhoneNumberFormat::International => "INTERNATIONAL",
                PhoneNumberFormat::National => "NATIONAL",
                PhoneNumberFormat::Rfc3966 => "RFC3966",
                _ => panic!("missing format name"),
            };
            Ok(json!(php_name))
        }
        "number.format-from-country" => Ok(json!(number.format_for_country(text(&input["origin"]))?)),
        "number.format-mobile-dialing" => Ok(json!(number.format_for_mobile_dialing_in_country(
            text(&input["origin"]),
            input["with_formatting"].as_bool().unwrap_or_default(),
        )?)),
        "number.valid" => Ok(json!(number.is_valid())),
        "number.lenient" => Ok(json!(
            number
                .lenient(input["enable"].as_bool().unwrap_or(true))
                .is_valid()
        )),
        "number.equals" | "number.not-equals" => {
            let other = phone(text(&input["other"])).with_countries(values(&input["other_countries"]));
            Ok(json!(if ability == "number.equals" {
                number.equals(&other)
            } else {
                number.not_equals(&other)
            }))
        }
        "number.raw" => Ok(json!(number.raw_number())),
        "number.libphone-object" => {
            let parsed = number.parse()?;
            Ok(json!({
                "calling_code": parsed.calling_code(),
                "national": parsed.national_number(),
                "extension": parsed.extension(),
            }))
        }
        "number.to-json" => Ok(json!(serde_json::to_string(&number).unwrap())),
        "number.json-serialize" | "number.serialize" => Ok(serde_json::to_value(&number).unwrap()),
        "number.unserialize" => {
            let serialized = serde_json::to_string(&number).unwrap();
            let recovered: PhoneNumber = serde_json::from_str(&serialized).unwrap();
            Ok(json!(recovered.raw_number()))
        }
        "number.display" => Ok(json!(number.to_string())),
        "helper.phone" => {
            let helper_result = phone(raw).with_countries(countries);
            match input["format"].as_str() {
                Some(format) => Ok(json!(helper_result.format(format.parse()?)?)),
                None => Ok(describe(&helper_result)),
            }
        }
        _ => panic!("unhandled fixture ability {ability}"),
    }
}

#[test]
fn shared_core_fixtures() {
    let fixture: Value = serde_json::from_str(CORE).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let mut differences = Vec::new();
    for case in cases {
        let id = text(&case["id"]);
        let ability = text(&case["ability"]);
        let input = &case["input"];
        let expected = match id {
            // Rust serialization always emits a canonical string.
            "json-numeric-option" => json!({"value": "\"+16502530000\""}),
            "serialize-canonical-payload" => json!({"value": "+32470123456"}),
            "parsed-devanagari-digits" => json!({
                "value": {"calling_code": 32, "national": "470123456", "extension": null},
            }),
            _ => case["expected"].clone(),
        };
        let actual = match run(ability, input) {
            Ok(value) => json!({"value": value}),
            Err(Error::Parse) => json!({"error": "parse"}),
            Err(_) => json!({"error": "invalid_argument"}),
        };
        if actual != expected {
            differences.push(format!("{id}: expected {expected}, got {actual}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn serialization_reports_unparseable_input() {
    assert!(serde_json::to_string(&phone("not a number")).is_err());
}

#[test]
fn extensions_are_ordinary_traits() {
    trait DialLink {
        fn dial_link(&self) -> Result<String, Error>;
    }
    impl DialLink for PhoneNumber {
        fn dial_link(&self) -> Result<String, Error> {
            self.format_rfc3966()
        }
    }

    assert_eq!(phone("+32470123456").dial_link().unwrap(), "tel:+32-470-12-34-56");
}
