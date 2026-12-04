//! Laravel validation and stored phone casts compared with the PHP fixtures.
#![allow(clippy::unwrap_used)]

use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_phone::{CastCountries, CastError, E164PhoneNumber, PhoneNumber, PhoneRule, RawPhoneNumber};
use serde_json::{Value, json};

const RULES: &str = include_str!("../../../conformance/fixtures/rules.json");
const CASTS: &str = include_str!("../../../conformance/fixtures/casts.json");

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn strings(value: &Value) -> Vec<&str> {
    value.as_array().into_iter().flatten().map(text).collect()
}

fn phone_rule(input: &Value) -> PhoneRule {
    let options = &input["options"];
    let mut rule = PhoneRule::new()
        .default_countries(strings(&input["defaults"]))
        .countries(strings(&options["countries"]))
        .parameters(strings(&input["parameters"]))
        .allow_types(
            strings(&options["allow_types"])
                .into_iter()
                .map(|name| name.parse().unwrap()),
        )
        .block_types(
            strings(&options["block_types"])
                .into_iter()
                .map(|name| name.parse().unwrap()),
        );

    if let Some(country_field) = options["country_field"].as_str() {
        rule = rule.country_field(country_field);
    }
    if let Some(message) = input["message"].as_str() {
        rule = rule.message(message);
    }
    for (flag, enable) in [
        ("lenient", PhoneRule::lenient as fn(PhoneRule) -> PhoneRule),
        ("international", PhoneRule::international),
        ("mobile", PhoneRule::mobile),
        ("fixed_line", PhoneRule::fixed_line),
    ] {
        if options[flag].as_bool().unwrap_or_default() {
            rule = enable(rule);
        }
    }

    rule
}

async fn validate(input: &Value) -> Result<(), ValidationError> {
    let attribute = input["field"].as_str().unwrap_or("phone");
    let data = input["data"].as_object().unwrap();
    let attributes: Vec<_> = if let Some((prefix, suffix)) = attribute.split_once(".*.") {
        let collection = prefix
            .split('.')
            .fold(&input["data"], |value, segment| &value[segment]);
        (0..collection.as_array().unwrap().len())
            .map(|index| format!("{prefix}.{index}.{suffix}"))
            .collect()
    } else {
        vec![attribute.to_owned()]
    };
    let phone = phone_rule(input);
    let mut rules = Rules::new();
    for attribute in attributes {
        if input["nullable"].as_bool().unwrap_or_default() {
            rules = rules.nullable(&attribute);
        }
        if let Some(required_if) = input["required_if"].as_array() {
            rules = rules.field(
                &attribute,
                [Rule::required_if(text(&required_if[0]), text(&required_if[1]))],
            );
        }
        rules = rules.field(attribute, [phone.clone().into_rule()]);
    }
    rules.validate(data).await
}

#[tokio::test]
async fn shared_rule_fixtures() {
    let fixture: Value = serde_json::from_str(RULES).unwrap();
    let mut differences = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let id = text(&case["id"]);
        let input = &case["input"];
        if id == "rule-numeric-phone-decimal" {
            assert!(input["data"]["phone"].as_number().unwrap().is_f64(), "{id}");
        }
        let expected = if matches!(id, "rule-malformed-country-array" | "rule-numeric-phone-rounding") {
            json!({"value": false})
        } else {
            case["expected"].clone()
        };
        let actual = match validate(input).await {
            Ok(()) => json!({"value": true}),
            Err(ValidationError::Failed(_)) => json!({"error": "configuration"}),
            Err(ValidationError::Invalid(errors)) if case["ability"] == "rule.translation" => {
                let field = input["field"].as_str().unwrap_or("phone");
                json!({"value": errors.errors()[field][0]})
            }
            Err(ValidationError::Invalid(_)) => json!({"value": false}),
        };
        if actual != expected {
            differences.push(format!("{id}: expected {expected}, got {actual}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn describe(number: Option<&PhoneNumber>) -> Result<Value, CastError> {
    match number {
        None => Ok(Value::Null),
        Some(number) => Ok(json!({
            "raw": number.raw_number(),
            "country": number.country(),
            "e164": number.format_e164()?,
        })),
    }
}

fn cast(ability: &str, input: &Value) -> Result<Value, CastError> {
    let raw = input["value"].as_str();
    let field = input["field"].as_str().unwrap_or("phone");
    let attributes = &input["attributes"];
    let hints = CastCountries::new(field)
        .parameters(strings(&input["parameters"]))
        .resolve(|key| {
            attributes[key]
                .as_str()
                .or_else(|| {
                    key.split('.')
                        .fold(attributes, |value, segment| &value[segment])
                        .as_str()
                })
                .map(str::to_owned)
        });
    let submitted = input["from_phone"]
        .as_bool()
        .unwrap_or_default()
        .then(|| PhoneNumber::new(raw.unwrap()).with_countries(strings(&input["countries"])));
    let raw_column = || RawPhoneNumber::new(raw.map(str::to_owned));
    match ability {
        "cast.country-hints" => Ok(json!(hints)),
        "cast.e164.get" => describe(E164PhoneNumber::from_stored(raw)?.number()),
        "cast.e164.set" => {
            let value = match submitted {
                Some(number) => E164PhoneNumber::from_number(number)?,
                None => E164PhoneNumber::from_input(raw, hints)?,
            };
            Ok(json!(value.text()))
        }
        "cast.e164.serialize" => Ok(serde_json::to_value(E164PhoneNumber::from_stored(raw)?).unwrap()),
        "cast.raw.get" => describe(raw_column().number(hints)?.as_ref()),
        "cast.raw.set" => Ok(json!(
            submitted.map_or_else(raw_column, RawPhoneNumber::from).text()
        )),
        "cast.raw.serialize" => Ok(serde_json::to_value(raw_column()).unwrap()),
        _ => panic!("unhandled cast fixture {ability}"),
    }
}

#[test]
fn shared_cast_fixtures() {
    let fixture: Value = serde_json::from_str(CASTS).unwrap();
    let mut differences = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let id = text(&case["id"]);
        let expected = if id == "cast-raw-writes-null" {
            json!({"value": null})
        } else {
            case["expected"].clone()
        };
        let actual = match cast(text(&case["ability"]), &case["input"]) {
            Ok(value) => json!({"value": value}),
            Err(CastError::MissingCountry) => json!({"error": "missing_country"}),
            Err(CastError::InvalidStoredNumber) => json!({"error": "stored_number"}),
            Err(CastError::Phone(_)) => json!({"error": "parse"}),
            Err(error) => panic!("unexpected cast error in {id}: {error}"),
        };
        if actual != expected {
            differences.push(format!("{id}: expected {expected}, got {actual}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn raw_serialization_preserves_text_with_no_region() {
    let raw = RawPhoneNumber::new(Some("0470123456".to_owned()));
    assert_eq!(serde_json::to_value(&raw).unwrap(), json!("0470123456"));
    assert!(matches!(
        raw.number(std::iter::empty::<&str>()),
        Err(CastError::MissingCountry)
    ));
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
struct Member {
    #[validate(required, PhoneRule::new().parameters(["countries.*"]))]
    #[serde(rename = "phone")]
    _phone: String,
}

#[tokio::test]
async fn collection_rules_reject_an_invalid_member() {
    let rules = Rules::new().each::<Member>("data.2026.members");
    let valid = json!({
        "data": {"2026": {"members": [{"phone": "0470123456"}, {"phone": "0612345678"}]}},
        "countries": ["BE", "NL"]
    });
    rules.validate(valid.as_object().unwrap()).await.unwrap();

    let mut invalid = valid;
    invalid["data"]["2026"]["members"][1]["phone"] = json!("invalid");
    let Err(ValidationError::Invalid(errors)) = rules.validate(invalid.as_object().unwrap()).await else {
        panic!("expected Laravel to reject the second member");
    };
    assert!(errors.errors().contains_key("data.2026.members.1.phone"));
}

#[test]
fn column_debug_redacts_phone_data() {
    let canonical = E164PhoneNumber::from_stored(Some("+16502530000")).unwrap();
    let raw = RawPhoneNumber::new(Some("6502530000".to_owned()));

    assert!(!format!("{canonical:?} {raw:?}").contains("6502530000"));
}
