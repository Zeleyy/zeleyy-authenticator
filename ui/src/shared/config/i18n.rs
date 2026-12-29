use gpui_kit::{App, Global, SharedString};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    #[default]
    Ru,
    En,
}

impl Locale {
    pub fn from_code(code: &str) -> Self {
        if code.to_lowercase().starts_with("ru") {
            Self::Ru
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct I18n {
    #[serde(skip)]
    pub locale: Locale,

    pub common: CommonStrings,
    pub error: ErrorStrings,
    pub auth: AuthStrings,
    pub home: HomeStrings,
    pub settings: SettingsStrings,
    pub about: AboutStrings,
    pub add: AddStrings,
    pub edit: EditStrings,
}

impl Global for I18n {}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonStrings {
    pub app_name: SharedString,
    pub menu: SharedString,
    pub cancel: SharedString,
    pub in_development: SharedString,
    pub save: SharedString,
    pub saving: SharedString,
    pub edit: SharedString,
    pub delete: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorStrings {
    pub unknown: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStrings {
    pub title: SharedString,
    pub cancel: SharedString,
    pub reason: AuthReasonStrings,
    pub lock_screen: AuthLockScreenStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthReasonStrings {
    pub default: SharedString,
    pub enable_biometry: SharedString,
    pub disable_biometry: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthLockScreenStrings {
    pub loading: SharedString,
    pub verify: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeStrings {
    pub search: PlaceholderStrings,
    pub copied: SharedString,
    pub add_button: SharedString,
    pub empty: SharedString,
    pub delete_modal: HomeDeleteModalStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceholderStrings {
    pub placeholder: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeDeleteModalStrings {
    pub confirm: SharedString,
    pub error: SharedString,
}

impl HomeDeleteModalStrings {
    pub fn confirm_with(&self, name: &str) -> SharedString {
        self.confirm.replace("{{name}}", name).into()
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsStrings {
    pub title: SharedString,
    pub appearance: SettingsAppearanceStrings,
    pub security: SettingsSecurityStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsAppearanceStrings {
    pub title: SharedString,
    pub theme: LabelDescriptionStrings,
    pub language: LabelDescriptionStrings,
    pub animation: LabelDescriptionStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSecurityStrings {
    pub title: SharedString,
    pub pin: LabelDescriptionStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelDescriptionStrings {
    pub label: SharedString,
    pub description: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutStrings {
    pub title: SharedString,
    pub details: AboutDetailsStrings,
    pub updates: AboutUpdatesStrings,
    pub links: AboutLinksStrings,
    pub license: AboutLicenseStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutDetailsStrings {
    pub title: SharedString,
    pub name: LabelDescriptionStrings,
    pub author: LabelDescriptionStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutUpdatesStrings {
    pub title: SharedString,
    pub version: AboutVersionStrings,
    pub modal: AboutUpdatesModalStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutVersionStrings {
    pub label: SharedString,
    pub button: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutUpdatesModalStrings {
    pub title: SharedString,
    pub current: SharedString,
    pub latest: SharedString,
    pub available: SharedString,
    pub not_available: SharedString,
    pub update_button: SharedString,
    pub go_to_releases: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutLinksStrings {
    pub title: SharedString,
    pub github: LabelDescriptionStrings,
    pub report: AboutReportStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutReportStrings {
    pub label: SharedString,
    pub description: SharedString,
    pub link: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutLicenseStrings {
    pub title: SharedString,
    pub r#type: LabelDescriptionStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddStrings {
    pub title: SharedString,
    pub tabs: AddTabsStrings,
    pub manual: AddManualStrings,
    pub qr: AddQrStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTabsStrings {
    pub manual: SharedString,
    pub qr: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddManualStrings {
    pub account_name: PlaceholderStrings,
    pub secret: PlaceholderStrings,
    pub submit: SharedString,
    pub submitting: SharedString,
    pub errors: AddManualErrorsStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddManualErrorsStrings {
    pub name_too_short: SharedString,
    pub secret_too_short: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddQrStrings {
    pub select_from_gallery: SharedString,
    pub errors: AddQrErrorsStrings,
    pub confirm: AddQrConfirmStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddQrErrorsStrings {
    pub not_found: SharedString,
    pub desktop_not_supported: SharedString,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddQrConfirmStrings {
    pub title: SharedString,
    pub account_name: PlaceholderStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditStrings {
    pub title: SharedString,
    pub name: PlaceholderStrings,
    pub errors: EditErrorsStrings,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditErrorsStrings {
    pub account_id_not_found: SharedString,
    pub name_too_short: SharedString,
    pub update_failed: SharedString,
}

impl I18n {
    pub fn load(locale: Locale) -> Self {
        let raw = match locale {
            Locale::Ru => include_str!("../../../assets/locales/ru.json"),
            Locale::En => include_str!("../../../assets/locales/en.json"),
        };
        let mut i18n: Self = serde_json::from_str(raw).expect("Failed to parse locale JSON");
        i18n.locale = locale;
        i18n
    }
}

pub(super) fn apply_locale(locale: Locale, cx: &mut App) {
    cx.set_global(I18n::load(locale));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_locales() {
        let _ = I18n::load(Locale::Ru);
        let _ = I18n::load(Locale::En);
    }
}
