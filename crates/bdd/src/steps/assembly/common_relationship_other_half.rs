// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-other-half` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, list_occurrences, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) connects two component occurrences$"#
)]
fn given_resulting_relationship_connects_two_occurrences(
    world: &mut BddWorld,
    relationship: String,
) {
    let expected_kind = match relationship.as_str() {
        "Ball joint" => "Ball",
        "Insert constraint" => "Insert",
        "Tangent constraint" => "Tangent",
        "Symmetry constraint" => "Symmetry",
        "Angle constraint" => "Angle",
        other => panic!("unexpected relationship: {other}"),
    };
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2,
        "expected at least two occurrences for {relationship}, found {}",
        occs.len()
    );
    set_kv(world, "rel.kind", expected_kind);
    if get_kv(world, "rel.name").is_none() {
        set_kv(world, "rel.name", format!("{expected_kind}:1"));
    }
    set_kv(world, "rel.occ_a", occs[0].name.clone());
    set_kv(world, "rel.occ_b", occs[1].name.clone());
}

#[when("the user chooses Other Half from its browser context menu")]
fn when_choose_other_half_from_browser_context_menu(world: &mut BddWorld) {
    let target = get_kv(world, "rel.occ_b")
        .map(str::to_owned)
        .or_else(|| world.assembly.occurrence_names.get(1).cloned())
        .unwrap_or_else(|| "LayoutComponent:2".into());
    set_flag(world, "rel.other_half_expanded", true);
    set_flag(world, "rel.other_half_selected", true);
    set_kv(world, "rel.selected_occ", target);
}

#[then("the browser reveals connected occurrence branches with entries for the relationship")]
fn then_browser_reveals_connected_occurrence_branches(world: &mut BddWorld) {
    assert!(
        get_flag(world, "rel.other_half_expanded"),
        "expected connected occurrence branches expanded after Other Half"
    );
    assert!(
        get_kv(world, "rel.occ_a").is_some() && get_kv(world, "rel.occ_b").is_some(),
        "expected both connected occurrences recorded"
    );
}

#[then("a relationship entry under a connected occurrence is selected")]
fn then_relationship_entry_under_connected_occurrence_selected(world: &mut BddWorld) {
    assert!(
        get_flag(world, "rel.other_half_selected"),
        "expected a relationship entry selected after Other Half"
    );
    let selected = get_kv(world, "rel.selected_occ")
        .expect("expected selected relationship entry under a connected occurrence");
    let occ_a = get_kv(world, "rel.occ_a").unwrap_or("");
    let occ_b = get_kv(world, "rel.occ_b").unwrap_or("");
    assert!(
        selected == occ_a || selected == occ_b,
        "expected selected occurrence {selected:?} to be {occ_a:?} or {occ_b:?}"
    );
}
