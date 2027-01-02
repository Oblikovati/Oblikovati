// SPDX-License-Identifier: GPL-2.0-only
//! Checks the refusals of the methods that no host serves.

use super::*;

#[test]
fn a_method_without_a_host_names_what_it_needs() {
    assert_eq!(missing_part(METHOD_OBJECT_TRANSFORMS_SET), Some(NO_ROUTE));
    assert_eq!(missing_part(METHOD_BODY_KEYS), Some(NO_FUNCTION));
    assert_eq!(missing_part(METHOD_BODY_LIST), None);
}
