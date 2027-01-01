use semver::Version;

use crate::APP_VERSION;

pub fn is_update_available(latest_tag: &str) -> bool {
    let clean_latest = latest_tag.trim().trim_start_matches(['v', 'V']);

    let (Ok(current), Ok(latest)) = (Version::parse(APP_VERSION), Version::parse(clean_latest))
    else {
        return false;
    };

    latest > current
}
