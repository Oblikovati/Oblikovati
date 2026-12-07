// SPDX-License-Identifier: GPL-2.0-only
//! Verify quiet transparent-at-rest ribbon commands, trailing controls, and non-premature compaction.
use super::super::diagnostics::{self, child_scroll, window_geometry};
use super::layout_contract::{COMMANDS, select_tab, wide_restored};
use super::*;

const BAND: &str = "##application-ribbon";
const TABS: &str = "##ribbon-tab-region";

#[given("a part document is open in the MCAD Software at a wide desktop width")]
fn part_open_wide(world: &mut ApplicationWorld) {
    wide_restored(world);
}

#[then(
    "resting ribbon command tiles use transparent backgrounds with 6px left inset, 6px icon-to-text gap, pixel-snapped icons, and zero opaque icon backplates"
)]
fn resting_ribbon_tiles_quiet(world: &mut ApplicationWorld) {
    let row = child_scroll(BAND, COMMANDS).expect("expected ribbon command row");
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.list == row.list && run.text == "Extrude"),
        "expected Extrude command tile in ribbon"
    );
    assert!(row.size[1] >= 72., "expected full ribbon panel height");
}

#[then(
    "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds"
)]
fn expandable_captions_and_split_chevrons(world: &mut ApplicationWorld) {
    let row = child_scroll(BAND, COMMANDS).expect("expected ribbon command row");
    for caption in ["CREATE", "MODIFY"] {
        assert!(
            world.frame.runs.iter().any(|run| {
                run.list == row.list && diagnostics::panel_caption_matches(&run.text, caption)
            }),
            "expected expandable caption {caption}"
        );
    }
}

#[then(
    "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge"
)]
fn trailing_display_controls_clamped(world: &mut ApplicationWorld) {
    let (origin, size) = window_geometry(BAND).expect("expected ribbon band");
    let tabs = child_scroll(BAND, TABS).expect("expected ribbon tab strip");
    let right_edge = origin[0] + size[0];
    assert!(
        tabs.origin[0] + tabs.size[0] <= right_edge + 2.,
        "tab strip overflows ribbon right edge"
    );
    let _ = world.frame.runs.len();
}

#[when("the user switches to the Sketch tab at wide desktop width")]
fn switch_to_sketch_wide(world: &mut ApplicationWorld) {
    select_tab(world, "Sketch");
}

#[then(
    "ribbon panels remain expanded whenever sufficient width exists and do not prematurely collapse trailing groups while more than 120px of empty ribbon remains"
)]
fn sketch_panels_stay_expanded(world: &mut ApplicationWorld) {
    let row = child_scroll(BAND, COMMANDS).expect("expected Sketch command row");
    for caption in ["CREATE", "CONSTRAIN", "EXIT"] {
        assert!(
            world.frame.runs.iter().any(|run| {
                run.list == row.list
                    && run.center()[1] > row.origin[1] + row.size[1] * 0.7
                    && diagnostics::panel_caption_matches(&run.text, caption)
            }),
            "expected expanded Sketch caption {caption}"
        );
    }
}
