// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[test]
fn parses_and_infers_channels_without_collisions() {
    assert_eq!(Channel::parse("stable").unwrap(), Channel::Stable);
    assert_eq!(Channel::parse("nightly").unwrap(), Channel::Nightly);
    assert_eq!(Channel::parse("preview").unwrap(), Channel::Nightly);
    assert!(Channel::parse("canary").is_err());

    assert_eq!(Channel::from_version("0.0016900.1.0"), Channel::Stable);
    assert_eq!(
        Channel::from_version("0.0016900.1.0-nightly.26120712"),
        Channel::Nightly
    );

    let stable = Channel::Stable.identity();
    let nightly = Channel::Nightly.identity();
    assert_eq!(Channel::Stable.as_str(), "stable");
    assert_eq!(Channel::Nightly.as_str(), "nightly");
    assert_ne!(stable.package_name, nightly.package_name);
    assert_ne!(stable.aur_package, nightly.aur_package);
    assert_ne!(stable.desktop_id, nightly.desktop_id);
    assert_ne!(stable.macos_app_name, nightly.macos_app_name);
    assert_ne!(stable.macos_bundle_id, nightly.macos_bundle_id);
    assert_ne!(stable.windows_upgrade_code, nightly.windows_upgrade_code);
    assert_ne!(stable.config_dir, nightly.config_dir);
}
