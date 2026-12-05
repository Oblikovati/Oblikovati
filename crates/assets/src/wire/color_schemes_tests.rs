// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn unknown_dispatch_method_refuses_without_changing_registry() {
    let mut registry = ColorSchemeRegistry::default();
    let before = registry.clone();
    assert!(
        apply(&mut registry, "unknown", b"{}")
            .unwrap_err()
            .to_string()
            .contains("unknown")
    );
    assert_eq!(registry, before);
}
