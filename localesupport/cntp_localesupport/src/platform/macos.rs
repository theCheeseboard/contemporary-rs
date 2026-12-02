//! Inspect macOS system for locale configuration

use super::{LanguageRange, Locale};
use lazy_static::lazy_static;
use objc2_foundation::NSLocale;
use regex::Regex;

lazy_static! {
    static ref RG_REGEX: Regex = Regex::new(r"(?<base>.+)@rg=(?<region>..)zzzz").unwrap();
}

pub fn system_locale() -> Option<Locale> {
    let mut locale_identifier = unsafe {
        let current_locale = NSLocale::currentLocale();
        let locale_identifier = current_locale.localeIdentifier();
        locale_identifier.to_string()
    };

    // Resolve @rg
    if let Some(captures) = RG_REGEX.captures(&locale_identifier.clone()) {
        let region = &captures["region"];
        locale_identifier = captures["base"].to_string();
        if let Some(existing_region) = locale_identifier.find("_") {
            locale_identifier.replace_range(
                existing_region + 1..existing_region + 3,
                &region.to_ascii_uppercase(),
            );
        } else {
            locale_identifier.insert_str(2, &format!("_{}", region.to_ascii_uppercase()));
        }
    }

    Some(Locale::from(
        LanguageRange::from_unix(locale_identifier.as_str()).unwrap(),
    ))
}
