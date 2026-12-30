// SPDX-License-Identifier: GPL-2.0-only
//! The keys that the commands have by default.

use super::*;

#[test]
fn f7_slices_the_view_in_a_sketch_and_has_no_other_command() {
    let chord = ShortcutChord::constant(PhysicalKey::F7, PLAIN);
    let operations = canonical_default_operations();
    let mut found = operations
        .iter()
        .filter(|it| it.default_chord == Some(chord));
    let slice = found.next().expect("a command for F7");
    assert_eq!(slice.command_id, "View.SliceGraphics");
    assert_eq!(slice.scope, BindingScope::Environment(SKETCH_ENVIRONMENT));
    assert!(found.next().is_none());
}
