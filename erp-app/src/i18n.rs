use dioxus_i18n::prelude::*;
use unic_langid::langid;

static EN_US: &str = include_str!("../locales/en-US.ftl");

pub fn use_app_i18n() -> I18n {
    use_init_i18n(|| {
        I18nConfig::new(langid!("en-US"))
            .with_fallback(langid!("en-US"))
            .with_locale((langid!("en-US"), EN_US))
    })
}

pub fn tr(key: &str) -> String {
    let i18n_ctx = i18n();
    i18n_ctx
        .try_translate(key)
        .unwrap_or_else(|_| key.to_string())
}
