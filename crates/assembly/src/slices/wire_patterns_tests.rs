// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for assembly wire pattern suppression error handling (#4308).

use super::{handle_pattern_element_suppress, handle_pattern_suppress};
use crate::document::AssemblyDocument;
use oblikovati_foundation::DocumentId;

#[test]
fn missing_pattern_and_element_suppress_return_errors_without_panicking() {
    let mut doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "PatternErrors");
    let missing_pat = handle_pattern_suppress(&mut doc, r#"{"pattern":999,"suppressed":true}"#);
    assert!(missing_pat.is_err());
    let missing_el = handle_pattern_element_suppress(
        &mut doc,
        r#"{"pattern":999,"element":0,"suppressed":true}"#,
    );
    assert!(missing_el.is_err());
    let neg_el = handle_pattern_element_suppress(
        &mut doc,
        r#"{"pattern":1,"element":-1,"suppressed":true}"#,
    );
    assert!(neg_el.is_err());
}
