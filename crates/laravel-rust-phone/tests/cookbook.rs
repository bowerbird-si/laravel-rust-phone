//! Verified recipes from `docs/cookbook.md`.

use laravel::Application;
use laravel::config::Env;
use laravel::http::Json;
use laravel::routing::Router;
use laravel::testing::MakesHttpRequests;
use laravel::validation::{Valid, Validate};
use laravel_rust_phone::{Error, PhoneNumber, PhoneRule, phone};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct SignupForm {
    #[validate(
        required,
        PhoneRule::new()
            .countries(["BE", "NL", "FR"])
            .mobile()
            .message("Enter a valid mobile number for :attribute.")
    )]
    phone: String,
    #[allow(dead_code)]
    phone_country: Option<String>,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct CallbackRequest {
    #[validate(required, PhoneRule::new().countries(["BE", "NL"]).international())]
    phone: String,
}

async fn signup(Valid(input): Valid<SignupForm>) -> Json<String> {
    Json(input.phone)
}

async fn callback(Valid(input): Valid<CallbackRequest>) -> Json<String> {
    Json(input.phone)
}

#[tokio::test]
async fn recipe_multi_country_signup_and_international_hotline() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_routing(|routing, _| {
            routing.api(|route: &mut Router| {
                route.post("/signup", signup);
                route.post("/callback", callback);
            });
        })
        .create();

    app.post("/api/signup")
        .json(json!({ "phone": "06 12 34 56 78", "phone_country": "FR" }))
        .await
        .assert_ok();

    app.post("/api/signup")
        .json(json!({ "phone": "02 555 01 23", "phone_country": "BE" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.phone.0", "Enter a valid mobile number for phone.");

    app.post("/api/callback")
        .json(json!({ "phone": "0470 12 34 56" }))
        .await
        .assert_ok();

    app.post("/api/callback")
        .json(json!({ "phone": "+44 20 7946 0958" }))
        .await
        .assert_ok();
}

#[test]
fn recipe_dialing_from_abroad() -> Result<(), Error> {
    let support = phone("+32 2 555 01 99");

    assert_eq!(support.format_international()?, "+32 2 555 01 99");
    assert_eq!(support.format_for_country("NL")?, "00 32 2 555 01 99");
    assert_eq!(support.format_for_country("US")?, "011 32 2 555 01 99");
    assert_eq!(
        support.format_for_mobile_dialing_in_country("NL", true)?,
        "+32 2 555 01 99"
    );
    assert_eq!(support.format_rfc3966()?, "tel:+32-2-555-01-99");
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct DirectoryEntry {
    name: String,
    phone: PhoneNumber,
}

#[test]
fn recipe_standalone_equality_and_json_serde() -> serde_json::Result<()> {
    let primary = phone("0470 12 34 56").with_countries(["BE"]);
    let with_ext = phone("+32 470 12 34 56 ext. 42");
    assert!(primary.equals(&with_ext));

    let json = serde_json::to_string(&DirectoryEntry {
        name: "Support".into(),
        phone: primary,
    })?;
    assert_eq!(json, r#"{"name":"Support","phone":"+32470123456"}"#);

    let decoded: DirectoryEntry = serde_json::from_str(&json)?;
    assert!(decoded.phone.is_valid());
    Ok(())
}

trait PhoneExt {
    fn masked(&self) -> Result<String, Error>;
    fn whatsapp_digits(&self) -> Result<String, Error>;
}

impl PhoneExt for PhoneNumber {
    fn masked(&self) -> Result<String, Error> {
        let e164 = self.format_e164()?;
        let keep = e164.len().saturating_sub(4);
        Ok(format!("{}{}", "*".repeat(keep), &e164[keep..]))
    }

    fn whatsapp_digits(&self) -> Result<String, Error> {
        let e164 = self.format_e164()?;
        Ok(e164.trim_start_matches('+').to_owned())
    }
}

#[test]
fn recipe_extension_trait() -> Result<(), Error> {
    let number = phone("0470 12 34 56").with_countries(["BE"]);
    assert_eq!(number.masked()?, "********3456");
    assert_eq!(number.whatsapp_digits()?, "32470123456");
    Ok(())
}

#[cfg(feature = "database-sqlite")]
mod sqlite_model_recipe {
    use laravel::Application;
    use laravel::config::{Env, database::ConnectionConfig};
    use laravel::db;
    use laravel::model::model;
    use laravel_rust_phone::{CastCountries, E164PhoneNumber, RawPhoneNumber};

    #[model]
    struct Customer {
        id: i64,
        phone: E164PhoneNumber,
        raw_phone: RawPhoneNumber,
        billing_country: Option<String>,
        phone_country: Option<String>,
    }

    #[tokio::test]
    async fn recipe_sqlite_model_round_trip_with_cast_countries() -> laravel::Result<()> {
        let app = Application::configure()
            .replace_env(Env::default())
            .with_config(|config, _| {
                let mut connection = ConnectionConfig::new("sqlite::memory:");
                connection.max_connections = 1;
                config.database.default = "primary".into();
                config.database.connections.insert("primary".into(), connection);
            })
            .create();

        app.scope(async || -> laravel::Result<()> {
            db::default_connection()?
                .schema()
                .create("customers", |table| {
                    table.id();
                    table.string("phone").nullable();
                    table.string("raw_phone").nullable();
                    table.string("billing_country").nullable();
                    table.string("phone_country").nullable();
                })
                .await?;

            let canonical = E164PhoneNumber::from_input(Some("0470 12 34 56"), ["BE"])?;
            let customer = Customer::create()
                .phone(canonical)
                .raw_phone(RawPhoneNumber::new(Some("0470 12 34 56".into())))
                .billing_country(None::<String>)
                .phone_country(Some("BE"))
                .await?;

            let loaded = Customer::find_or_fail(customer.id).await?;
            let hints = CastCountries::new("phone")
                .parameters(["billing_country", "NL"])
                .resolve(|field| match field {
                    "billing_country" => loaded.billing_country.clone(),
                    "phone_country" => loaded.phone_country.clone(),
                    _ => None,
                });
            let resolved = loaded
                .raw_phone
                .number(hints)?
                .ok_or_else(|| laravel::Error::msg("missing raw phone number"))?;
            assert_eq!(resolved.format_e164()?, "+32470123456");
            assert_eq!(loaded.phone.text(), Some("+32470123456"));
            Ok(())
        })
        .await
    }
}
