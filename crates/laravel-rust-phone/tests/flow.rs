//! Request validation and model storage using a real Laravel application.
#![cfg(feature = "database-sqlite")]

use laravel::Application;
use laravel::config::{Env, database::ConnectionConfig};
use laravel::db;
use laravel::http::Json;
use laravel::model::model;
use laravel::routing::Router;
use laravel::testing::MakesHttpRequests;
use laravel::validation::{Valid, Validate};
use laravel_rust_phone::{E164PhoneNumber, PhoneRule, RawPhoneNumber};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, Validate)]
#[validate(anyone)]
struct StoreContact {
    #[validate(required, PhoneRule::new().message("Ongeldig telefoonnummer voor :attribute."))]
    phone: String,
    phone_country: String,
}

#[model]
struct Contact {
    id: i64,
    phone: E164PhoneNumber,
    raw_phone: RawPhoneNumber,
    phone_country: Option<String>,
}

async fn store(Valid(input): Valid<StoreContact>) -> laravel::Result<Json<Value>> {
    let normalized = E164PhoneNumber::from_input(Some(&input.phone), [&input.phone_country])?;
    let contact = Contact::create()
        .phone(normalized)
        .raw_phone(RawPhoneNumber::new(Some(input.phone)))
        .phone_country(Some(input.phone_country))
        .await?;
    let reloaded = Contact::find_or_fail(contact.id).await?;
    Ok(Json(serde_json::to_value(reloaded)?))
}

#[tokio::test]
async fn validates_and_stores_a_submitted_phone_number() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "primary".into();
            config.database.connections.insert("primary".into(), connection);
        })
        .with_routing(|routing, _| {
            routing.api(|route: &mut Router| {
                route.post("/contacts", store);
            });
        })
        .create();

    app.scope(async || -> laravel::Result<()> {
        db::default_connection()?
            .schema()
            .create("contacts", |table| {
                table.id();
                table.string("phone").nullable();
                table.string("raw_phone").nullable();
                table.string("phone_country").nullable();
            })
            .await
    })
    .await?;

    app.post("/api/contacts")
        .json(json!({"phone": "not a phone", "phone_country": "BE"}))
        .await
        .assert_status(422)
        .assert_json_path("errors.phone.0", "Ongeldig telefoonnummer voor phone.");
    app.post("/api/contacts")
        .json(json!({"phone": "0470 12 34 56", "phone_country": "BE"}))
        .await
        .assert_ok()
        .assert_json_path("phone", "+32470123456")
        .assert_json_path("raw_phone", "0470 12 34 56");

    app.scope(async || -> laravel::Result<()> {
        let connection = db::default_connection()?;
        connection
            .query("INSERT INTO contacts (phone, raw_phone, phone_country) VALUES (?, ?, ?)")
            .bind("+32 470 12 34 56")
            .bind("0470 12 34 56")
            .bind("BE")
            .statement()
            .await?;
        let row = connection
            .query("SELECT phone, raw_phone, phone_country FROM contacts WHERE id = 2")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("missing legacy row"))?;
        let phone: E164PhoneNumber = row.try_get("phone")?;
        assert_eq!(
            phone.number().map(|number| number.raw_number()),
            Some("+32 470 12 34 56")
        );
        assert_eq!(phone.text(), Some("+32470123456"));
        let raw: RawPhoneNumber = row.try_get("raw_phone")?;
        let country: String = row.try_get("phone_country")?;
        assert!(raw.number([country])?.is_some_and(|number| number.is_valid()));

        let partial = connection
            .query("SELECT raw_phone FROM contacts WHERE id = 2")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("missing projected row"))?;
        let raw: RawPhoneNumber = partial.try_get("raw_phone")?;
        assert!(raw.number(std::iter::empty::<&str>()).is_err());

        let empty = Contact::create()
            .phone(E164PhoneNumber::default())
            .raw_phone(RawPhoneNumber::new(None))
            .phone_country(None::<String>)
            .await?;
        let empty = Contact::find_or_fail(empty.id).await?;
        assert_eq!(empty.phone.text(), None);
        assert_eq!(empty.raw_phone.text(), None);
        Ok(())
    })
    .await
}
