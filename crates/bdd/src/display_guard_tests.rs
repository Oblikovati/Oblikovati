// SPDX-License-Identifier: GPL-2.0-only

use crate::display_guard::{USE_DESKTOP, refuse_user_desktop};

fn guard(environment: &[(&str, &str)]) -> Result<(), String> {
    refuse_user_desktop(|name| {
        let found = environment.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| (*value).to_owned())
    })
}

#[test]
fn a_direct_run_refuses_the_desktop_of_the_user() {
    let refusal = guard(&[("DISPLAY", ":1")]).unwrap_err();
    assert!(refusal.contains("\":1\""), "{refusal}");
    assert!(refusal.contains("cargo xtask bdd run --test"), "{refusal}");
    assert!(guard(&[("DISPLAY", ":1"), (USE_DESKTOP, "0")]).is_err());
    assert!(guard(&[]).is_err());
}

#[test]
fn a_private_display_a_ci_machine_and_the_explicit_option_are_accepted() {
    for accepted in [("OBK_XVFB_SLOTS", "1"), ("CI", "true"), (USE_DESKTOP, "1")] {
        assert_eq!(
            guard(&[("DISPLAY", ":1"), accepted]),
            Ok(()),
            "{accepted:?}"
        );
    }
}
