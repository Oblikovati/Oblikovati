// SPDX-License-Identifier: GPL-2.0-only
//! Values that a step reads before a change, for the step that compares them after it (#4405).

use crate::world::BddWorld;

/// Keep `values` as the note `name` until the end of the scenario.
///
/// # Example
/// `remember(world, "offset-sides", &[-0.1, 0.1]);`
pub(crate) fn remember(world: &mut BddWorld, name: &str, values: &[f64]) {
    let text = serde_json::to_string(values).expect("serialize the note");
    world.sketch.kv.insert(format!("audit-{name}"), text);
}

/// Values of the note `name` that an earlier step kept.
///
/// # Example
/// `let before = recall(world, "offset-sides");`
pub(crate) fn recall(world: &BddWorld, name: &str) -> Vec<f64> {
    let text = world.sketch.kv.get(&format!("audit-{name}"));
    let text = text.unwrap_or_else(|| panic!("note {name:?}: expected an earlier step to keep it"));
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{text:?}: expected numbers: {e}"))
}

/// Fail a start or an action that no step makes in the live application (#4405). A flat patch in
/// its place would let the later checks pass without the subject of the scenario.
///
/// # Example
/// `start_not_made("a transformer rig with one target surface");`
pub(super) fn start_not_made(step: &str) -> ! {
    panic!("step not implemented: {step:?}; expected a step that makes it in the live application")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_returns_its_values() {
        let mut world = BddWorld::default();
        remember(&mut world, "side", &[-0.1, 2.5]);
        assert_eq!(recall(&world, "side"), [-0.1, 2.5]);
    }

    #[test]
    #[should_panic(expected = "note \"absent\"")]
    fn an_absent_note_is_refused() {
        recall(&BddWorld::default(), "absent");
    }
}
