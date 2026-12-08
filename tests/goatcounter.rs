use laravel_rust_goatcounter::{GoatCounterSettings, script};

fn settings(code: &str) -> GoatCounterSettings {
    GoatCounterSettings {
        code: Some(code.into()),
    }
}

#[test]
fn renders_the_script_for_a_valid_code() {
    assert_eq!(
        script(&settings("my-site"), Some("n")),
        r#"<script nonce="n" data-goatcounter="https://my-site.goatcounter.com/count" async src="//gc.zgo.at/count.js"></script>"#
    );
}

#[test]
fn renders_nothing_without_a_valid_code() {
    assert_eq!(script(&GoatCounterSettings::default(), None), "");
    assert_eq!(script(&settings("evil.com/x"), None), "");
}
