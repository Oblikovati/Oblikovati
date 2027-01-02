// SPDX-License-Identifier: GPL-2.0-only
//! Each test of the crates with windows has a display of its own, or no display (#4405).

use toml::Value;

const CONFIG: &str = include_str!("../../../../.config/nextest.toml");
const PROFILES: [&str; 3] = ["default", "parallel-display", "parallel-display-local"];
const WINDOW_TESTS: &str = "(kind(test) | test(/(^|::)(native_window_tests|x11)::/))";

/// The filters of the entries on Linux in this table of the profile that give the value to the key.
fn filters(profile: &str, table: &str, key: &str, value: &str) -> Vec<String> {
    let config: Value = toml::from_str(CONFIG).expect("nextest.toml");
    let entries = config["profile"][profile][table]
        .as_array()
        .expect("a list");
    let on_linux = |entry: &&Value| {
        let platform = entry.get("platform").and_then(Value::as_str);
        platform == Some("cfg(target_os = \"linux\")")
    };
    let has_value = |entry: &&Value| entry.get(key).and_then(Value::as_str) == Some(value);
    let found = entries.iter().filter(on_linux).filter(has_value);
    found
        .map(|it| it["filter"].as_str().expect("a filter").to_owned())
        .collect()
}

#[test]
fn only_the_window_tests_wait_for_a_display() {
    let wanted = format!(
        "package(oblikovati-bdd) | package(/^oblikovati-(viewport|head)$/) & {WINDOW_TESTS}"
    );
    let groups = ["display", "display-parallel", "display-parallel-local"];
    for (profile, group) in PROFILES.into_iter().zip(groups) {
        let found = filters(profile, "overrides", "test-group", group);
        assert_eq!(found, [wanted.as_str()], "{profile}");
    }
    for profile in &PROFILES[1..] {
        let found = filters(profile, "scripts", "run-wrapper", "xvfb-slot");
        assert_eq!(found, [wanted.as_str()], "{profile}");
    }
}

/// A new window test in a module with another name cannot pass, because it finds no display.
#[test]
fn all_other_tests_of_these_crates_get_no_display() {
    let wanted = format!(
        "package(oblikovati-bdd-core) | package(/^oblikovati-(viewport|head)$/) - {WINDOW_TESTS}"
    );
    for profile in PROFILES {
        let found = filters(profile, "scripts", "run-wrapper", "no-display");
        assert_eq!(found, [wanted.as_str()], "{profile}");
    }
    let wrapper = include_str!("../../../nextest-no-display.sh");
    assert!(wrapper.contains("unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET"));
}
