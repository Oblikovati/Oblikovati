// SPDX-License-Identifier: GPL-2.0-only
//! Checks the refusals of the methods that no host serves.

use super::*;

#[test]
fn a_method_without_a_host_names_what_it_needs() {
    assert_eq!(
        missing_part(METHOD_LIGHTING_DELETE_LIGHT),
        Some(NO_LIGHT_STEP)
    );
    assert_eq!(
        missing_part(METHOD_FREEFORM_SET_CAGE_VISIBLE),
        Some(NO_FUNCTION)
    );
    assert_eq!(missing_part(METHOD_BODY_LIST), None);
}
