// SPDX-License-Identifier: GPL-2.0-only
//! Draw Precision: how fine the view draws curved faces. The model stays as it is (#4405).

use super::{DesktopRuntime, number_of, options_panel};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::{DocumentFiles, ViewLooks};

pub(super) const PRECISION: &str = "View.DrawPrecision";
const TITLE: &str = "Draw Precision";

fn precision_panel(now: f64) -> PropertyPanelSpec {
    let field = PanelControlSpec::TextInput {
        id: TITLE.into(),
        label: TITLE.into(),
        value: now.to_string(),
        required: true,
    };
    let mut panel = options_panel([PRECISION, TITLE], vec![field]);
    panel.sliders.insert(TITLE.into(), [0.0, 1.0]);
    panel
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn keep_view_looks(&mut self, looks: ViewLooks) -> Result<(), String> {
        let kept = self.workspace.keep_view_looks(looks);
        kept.map_err(|cause| cause.to_string())
    }

    pub(super) fn draw_precision_panel(&self) -> PropertyPanelSpec {
        precision_panel(self.workspace.view_looks().draw_precision)
    }

    /// Only the picture is new: the document has no change, thus the model is not evaluated again.
    pub(super) fn apply_draw_precision(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let chosen = number_of(panel, TITLE, [0.0, 1.0])?;
        // The shortest text of the number has no digits that the user did not type.
        let draw_precision = chosen.to_string().parse().unwrap_or(f64::from(chosen));
        self.keep_view_looks(ViewLooks {
            draw_precision,
            ..self.workspace.view_looks()
        })?;
        self.show_accepted_scene()?;
        self.status_message = format!("{TITLE}: {draw_precision}");
        Ok(())
    }
}
