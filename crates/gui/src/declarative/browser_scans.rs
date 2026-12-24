// SPDX-License-Identifier: GPL-2.0-only
//! The laser scans of a part in the Model Browser (#4390).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

/// One attached point cloud.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiBrowserScan {
    pub name: String,
    pub points: i64,
    pub visible: bool,
    /// Why the saved scan has no points.
    pub issue: Option<String>,
}

pub(crate) struct ScanRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
}

impl ScanRows<'_> {
    pub(crate) fn draw(&self, scans: &[GuiBrowserScan], actions: &mut Vec<GuiShellAction>) {
        for scan in scans {
            let _id = self.ui.push_id(format!("scan-{}", scan.name));
            self.row(scan, actions);
        }
    }

    fn row(&self, scan: &GuiBrowserScan, actions: &mut Vec<GuiShellAction>) {
        let label = scan_label(scan);
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let faded = (!scan.visible).then(|| self.ui.push_style_color(StyleColor::Text, color));
        self.ui.choice_row_config(&label).build();
        drop(faded);
        crate::accessibility::record_tree_item(self.ui, &label, true);
        if let Some(issue) = scan.issue.as_ref().filter(|_| self.ui.is_item_hovered()) {
            self.ui.tooltip_text(issue);
        }
        self.menu(scan, actions);
    }

    fn menu(&self, scan: &GuiBrowserScan, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.begin_popup_context_item() else {
            return;
        };
        let enabled = !self.state.transaction_open;
        for (label, checked, choice) in scan_choices(scan) {
            let item = self.ui.menu_row_config(label);
            let chosen = item.selected(checked).enabled(enabled).build();
            crate::accessibility::record_list_item(self.ui, label, enabled);
            if chosen {
                actions.push(GuiShellAction::BrowserChoice {
                    document: self.state.document.unwrap_or(0),
                    choice,
                });
            }
        }
    }
}

/// The row text; example: `Cloud1 (3000000 points)`.
fn scan_label(scan: &GuiBrowserScan) -> String {
    match scan.issue {
        Some(_) => format!("{} (the scan cannot be read)", scan.name),
        None => format!("{} ({} points)", scan.name, scan.points),
    }
}

fn scan_choices(scan: &GuiBrowserScan) -> [(&'static str, bool, GuiBrowserChoice); 2] {
    let name = || scan.name.clone();
    [
        (
            "Visibility",
            scan.visible,
            GuiBrowserChoice::ScanVisible {
                name: name(),
                visible: !scan.visible,
            },
        ),
        ("Delete", false, GuiBrowserChoice::DeleteScan(name())),
    ]
}
