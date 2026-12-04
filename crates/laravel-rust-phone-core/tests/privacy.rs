//! Parsing and diagnostics should leave submitted phone data out of log records.
#![allow(clippy::unwrap_used)]

use std::sync::Mutex;

use laravel_rust_phone_core::phone;
use log::{LevelFilter, Log, Metadata, Record};

struct Capture(Mutex<Vec<String>>);

impl Log for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        self.0.lock().unwrap().push(record.args().to_string());
    }

    fn flush(&self) {}
}

static CAPTURE: Capture = Capture(Mutex::new(Vec::new()));

#[test]
fn validation_does_not_log_phone_data() {
    log::set_logger(&CAPTURE).unwrap();
    log::set_max_level(LevelFilter::Trace);

    let number = phone("+16502530000 ext 5");
    assert!(number.is_valid());
    assert_eq!(number.format_e164().unwrap(), "+16502530000");
    assert!(
        phone("tel:6502530000;phone-context=private-context!")
            .parse()
            .is_err()
    );

    let parsed = number.parse().unwrap();
    let diagnostic = format!("{number:?} {parsed:?}");
    let log_output = CAPTURE.0.lock().unwrap().join("\n");
    for sensitive in ["6502530000", "private-context!"] {
        assert!(!diagnostic.contains(sensitive));
        assert!(!log_output.contains(sensitive));
    }
}
