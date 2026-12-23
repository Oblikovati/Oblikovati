// SPDX-License-Identifier: GPL-2.0-only
//! The asset panel lists the assets of the part and reads back the choice (#4393).

use super::*;
use crate::{GuiAssetChoice, GuiModelBrowser};

fn asset(id: &str, name: &str) -> GuiAssetChoice {
    GuiAssetChoice {
        id: id.into(),
        name: name.into(),
        ..Default::default()
    }
}

fn part() -> GuiModelBrowser {
    GuiModelBrowser {
        materials: vec![asset("steel", "Steel"), asset("abs", "ABS Plastic")],
        appearances: vec![asset("red-1", "Red"), asset("red-2", "Red")],
        part_material: Some("steel".into()),
        ..Default::default()
    }
}

fn panel(
    part: Option<&GuiModelBrowser>,
    pending: &ChosenAssets,
    filter: &str,
) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Shell.MaterialAppearanceBrowser", "Assets");
    panel.sections = asset_panel_sections(part, pending, filter);
    panel
}

fn row<'a>(panel: &'a PropertyPanelSpec, wanted: &str) -> (&'a [String], &'a str) {
    let controls = &panel.sections[0].controls;
    let found = controls.iter().find_map(|control| match control {
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } if id == wanted => Some((options.as_slice(), selected.as_str())),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no row {wanted:?}"))
}

#[test]
fn the_rows_show_the_assets_of_the_part_and_its_assignment() {
    let panel = panel(Some(&part()), &ChosenAssets::default(), "");
    let (materials, assigned) = row(&panel, "material");
    assert_eq!((materials.len(), assigned), (2, "Steel"));
    let (appearances, assigned) = row(&panel, "appearance");
    assert_eq!(appearances, ["Not assigned", "Red (red-1)", "Red (red-2)"]);
    assert_eq!(assigned, "Not assigned");
}

#[test]
fn a_filter_hides_the_other_assets_and_keeps_the_pending_choice() {
    let pending = ChosenAssets {
        material: Some("abs".into()),
        appearance: Some("red-2".into()),
    };
    let panel = panel(Some(&part()), &pending, "STEEL");
    assert_eq!(row(&panel, "material").1, "ABS Plastic");
    assert_eq!(row(&panel, "appearance").0, ["Not assigned", "Red (red-2)"]);
    assert_eq!(read_asset_panel(&panel, &part()), Ok(pending));
}

#[test]
fn without_a_part_the_panel_tells_the_user_to_open_one() {
    let panel = panel(None, &ChosenAssets::default(), "");
    let hint = "Open a part to browse its assets";
    assert_eq!(row(&panel, "material"), (&[hint.to_owned()][..], hint));
    let refusal = read_asset_panel(&panel, &part()).unwrap_err();
    assert!(
        refusal.contains(hint) && refusal.contains("Steel"),
        "{refusal}"
    );
}
