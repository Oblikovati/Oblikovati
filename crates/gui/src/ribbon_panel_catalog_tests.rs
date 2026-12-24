// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn assemble_tab_exposes_all_expected_command_groups() {
    let labels: Vec<&str> = panels_for(RibbonTab::Assemble, &GuiCommandState::default())
        .into_iter()
        .map(RibbonPanel::label)
        .collect();
    assert_eq!(
        labels,
        vec![
            "Component",
            "Position",
            "Relationships",
            "Pattern",
            "Manage",
            "Features",
            "Work Features",
            "Appearance",
            "Simplification",
        ]
    );
}
