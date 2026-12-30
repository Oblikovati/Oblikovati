// SPDX-License-Identifier: GPL-2.0-only

use crate::display_guard::{
    USE_DESKTOP, check_x11_window_manager, refuse_user_desktop, verify_wm_check_window,
};

fn env_lookup<'a>(environment: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        environment
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    }
}

fn guard(environment: &[(&str, &str)]) -> Result<(), String> {
    refuse_user_desktop(env_lookup(environment))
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

#[test]
fn wm_check_window_requires_self_referential_supporting_window() {
    assert_eq!(verify_wm_check_window(1, |_| None), None);
    // Root points to 0x42, but 0x42 is gone (stopped window manager).
    assert_eq!(
        verify_wm_check_window(1, |w| (w == 1).then_some(0x42)),
        None
    );
    // Root points to 0x42, 0x42 points to a different window.
    let mismatched = |w| match w {
        1 => Some(0x42),
        0x42 => Some(0x99),
        _ => None,
    };
    assert_eq!(verify_wm_check_window(1, mismatched), None);
    // Valid EWMH _NET_SUPPORTING_WM_CHECK loop.
    let valid = |w| (w == 1 || w == 0x42).then_some(0x42);
    assert_eq!(verify_wm_check_window(1, valid), Some(0x42));
}

#[test]
fn x11_window_manager_check_fails_fast_when_missing_and_accepts_active_or_labwc() {
    let err = check_x11_window_manager(env_lookup(&[("DISPLAY", ":100")]), || Ok(None))
        .expect_err("missing WM must fail fast");
    assert!(err.contains("\":100\""), "{err}");
    assert!(err.contains("_NET_SUPPORTING_WM_CHECK"), "{err}");
    assert!(err.contains("Openbox"), "{err}");

    let conn_err = check_x11_window_manager(env_lookup(&[("DISPLAY", ":100")]), || {
        Err("x11 connect failed".to_owned())
    })
    .expect_err("connection errors must propagate");
    assert!(conn_err.contains("x11 connect failed"), "{conn_err}");

    assert_eq!(
        check_x11_window_manager(env_lookup(&[("DISPLAY", ":100")]), || Ok(Some(0x42))),
        Ok(())
    );
    assert_eq!(
        check_x11_window_manager(
            env_lookup(&[("DISPLAY", ":100"), ("OBK_BDD_LABWC_NESTED_X11", "1")]),
            || Err("should not probe X11 under nested labwc".to_owned()),
        ),
        Ok(())
    );
}
