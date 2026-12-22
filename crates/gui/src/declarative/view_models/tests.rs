// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for GUI-owned view-model helpers (#4308).

use super::*;

#[test]
fn expression_syntax_helper_checks_parentheses_and_tokens() {
    assert!(expression_syntax_valid("10 mm + d0 / 2"));
    assert!(!expression_syntax_valid("(10 + 2"));
}
