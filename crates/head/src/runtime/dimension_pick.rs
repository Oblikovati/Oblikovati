// SPDX-License-Identifier: GPL-2.0-only
//! The tools in the menu of a quantity field: Measure, Select Feature Dimension, and Tolerance
//! (#4432).
//!
//! Measure and Select Feature Dimension put the parameter of a clicked dimension into the field.
//! The tool stays until the panel closes, or until the user selects another field.

use super::{DesktopRuntime, part_panels::bounds_contain};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DatumFeatureId, FaceKey, ReferenceEnvelope};
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget, declarative::QuantityTool};
use oblikovati_workspace::DocumentFiles;

/// The field that gets the parameter of the clicked dimension.
#[derive(Clone, Debug)]
pub(super) struct DimensionPick {
    field: String,
    /// The command of the panel. Another panel does not continue the tool.
    command: String,
    takes_features: bool,
    /// The tool only offers itself: a click that is not on a dimension goes to the panel.
    yields: bool,
    /// The names that the tool put into the field.
    picked: String,
}

impl DimensionPick {
    const fn prompt(&self) -> &'static str {
        match self.takes_features {
            true => "Select a feature, then select one of its dimensions",
            false => "Select a dimension to reference its parameter",
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start the menu row `tool` for the quantity field `field` of the open panel.
    pub(super) fn start_quantity_tool(&mut self, field: &str, tool: QuantityTool) {
        self.end_dimension_pick();
        if tool == QuantityTool::Tolerance {
            let opened = self.open_field_tolerance(field);
            self.status_message = opened.err().unwrap_or_else(|| tool.label().into());
            return;
        }
        let Some(command) = self.panel_command() else {
            self.status_message = format!("{}: open the panel of a feature first", tool.label());
            return;
        };
        self.wait_for_dimension(DimensionPick {
            field: field.to_owned(),
            command,
            takes_features: tool == QuantityTool::FeatureDimension,
            yields: false,
            picked: String::new(),
        });
    }

    fn wait_for_dimension(&mut self, pick: DimensionPick) {
        self.status_message = pick.prompt().into();
        self.frame.dimension_pick = Some(pick);
    }

    /// Show the parameters for the quantity field `field`. The user looks for a parameter there,
    /// thus the next click can also take the one of a dimension (rotate-12).
    pub(super) fn show_parameters_for(&mut self, field: &str) {
        self.end_dimension_pick();
        self.run_command_or_status("Manage.Parameters");
        if let Some(command) = self.panel_command() {
            self.wait_for_dimension(DimensionPick {
                field: field.to_owned(),
                command,
                takes_features: false,
                yields: true,
                picked: String::new(),
            });
        }
    }

    /// Escape closes the Parameters window. When a field of a panel opened it, the look for a
    /// parameter ends with it, and the panel too (polygon-25). An open cell or list only closes.
    pub(super) fn end_parameter_lookup(&mut self) {
        let offers = self.frame.dimension_pick.as_ref();
        let is_lookup = offers.is_some_and(|pick| pick.yields);
        if is_lookup && self.shell.parameters_close_on_escape() {
            self.end_dimension_pick();
            self.escape_active_interaction();
        }
    }

    /// Enter does not end a sketch tool or a panel that the window owns.
    pub(super) fn confirm_panel_tool(&mut self) {
        if self.active_sketch_tool().is_none() && !self.is_head_owned_contextual_panel() {
            self.commit_panel_tool(false);
        }
    }

    /// A tolerance belongs to a parameter. A new feature gets its parameters with OK, and a feature
    /// of an old file gets them here.
    fn open_field_tolerance(&mut self, field: &str) -> Result<(), String> {
        if self.workspace.panel_field_parameter(field).is_none() {
            let given = self.workspace.give_panel_parameters();
            given.map_err(|cause| format!("Tolerance: {cause}"))?;
        }
        let target = self.workspace.panel_field_parameter(field);
        let (document, parameter) = target.ok_or_else(|| {
            format!("Tolerance: {field} has no parameter yet. Click OK, then edit the feature.")
        })?;
        let snapshot = self.parameter_snapshot()?;
        self.shell.set_parameter_snapshot(snapshot)?;
        self.shell.edit_parameter_tolerance(document, parameter)
    }

    /// The active tool took a click, thus the offer of a dimension ends.
    pub(super) fn end_offered_dimension(&mut self) {
        let offer = self.frame.dimension_pick.as_ref();
        if offer.is_some_and(|pick| pick.yields) {
            self.end_dimension_pick();
        }
    }

    pub(super) fn end_dimension_pick(&mut self) {
        let ended = self.frame.dimension_pick.take();
        if ended.is_some_and(|pick| pick.takes_features) {
            let _ = self.show_feature_dimensions(None);
        }
    }

    fn panel_command(&self) -> Option<String> {
        let tool = self.workspace.repl().active_tool()?;
        Some(tool.command_id().to_owned())
    }

    /// Give a click in the view to the tool; false when no tool waits for a dimension.
    pub(super) fn try_route_dimension_click(&mut self, position: [i32; 2]) -> bool {
        let Some(pick) = self.frame.dimension_pick.clone() else {
            return self.give_dimension_to_equation(position);
        };
        if self.panel_command().as_ref() != Some(&pick.command) {
            self.end_dimension_pick();
            return false;
        }
        self.give_dimension_click(pick, position)
    }

    /// An equation curve takes the parameter of each clicked dimension, and the dimension gets the
    /// selection color.
    fn give_dimension_to_equation(&mut self, position: [i32; 2]) -> bool {
        let Some(text) = self.dimension_text_at(position) else {
            return false;
        };
        if !self.put_name_into_equation(&text.parameter) {
            return false;
        }
        let mark = self.marks_at(position).into_iter().find(|it| it.dimension);
        if let Some(mark) = mark {
            self.workspace
                .select_sketch_constraint(mark.constraint, false);
        }
        true
    }

    fn give_dimension_click(&mut self, pick: DimensionPick, position: [i32; 2]) -> bool {
        if let Some(text) = self.dimension_text_at(position) {
            self.take_dimension(pick, &text);
            return true;
        }
        // The user can filter the parameters, and click the dimension after that.
        if self.view_is_covered(position) {
            return false;
        }
        if pick.yields {
            self.end_offered_dimension();
            return false;
        }
        if pick.takes_features {
            self.status_message = self.show_dimensions_at(position).unwrap_or_else(|e| e);
        } else {
            self.status_message = format!("No dimension at this point. {}", pick.prompt());
        }
        true
    }

    /// The open sketch is not a feature yet, thus its dimensions are not feature dimensions
    /// (rotate-19).
    fn take_dimension(&mut self, pick: DimensionPick, text: &DimensionText) {
        if pick.takes_features && text.in_open_sketch {
            let prompt = pick.prompt();
            self.status_message = format!("{} is in the open sketch. {prompt}", text.parameter);
            return;
        }
        self.put_dimension_into_field(pick, &text.parameter);
    }

    /// The dimension text at the pixel. The frame tells the place of each text;
    /// another widget at the same place covers it.
    fn dimension_text_at(&self, position: [i32; 2]) -> Option<DimensionText> {
        let widgets = self.frame.accessible_widgets.iter();
        let there: Vec<_> = widgets
            .filter(|widget| bounds_contain(widget.bounds, position))
            .collect();
        let is_text = |text: &str| {
            let shows = |it: &&GuiAccessibleWidget| it.label == text.trim();
            there
                .iter()
                .all(|it| it.role == GuiAccessibleRole::StaticText && shows(it))
        };
        let texts = self.dimension_texts().into_iter();
        let mut texts: Vec<_> = texts.filter(|it| is_text(&it.text)).collect();
        let distance = |at: [i32; 2]| at[0].abs_diff(position[0]) + at[1].abs_diff(position[1]);
        texts.sort_by_key(|it| distance(it.pixel));
        texts.into_iter().next().filter(|_| !there.is_empty())
    }

    /// The first dimension replaces the value of the field. The next ones continue the expression,
    /// thus the user can type an operator between them.
    fn put_dimension_into_field(&mut self, mut pick: DimensionPick, name: &str) {
        pick.picked.push_str(name);
        let value = PanelValue::Expression(pick.picked.clone());
        self.forward_repl_field_change(&pick.field, value);
        self.frame.dimension_pick = Some(pick);
    }

    fn show_dimensions_at(&mut self, position: [i32; 2]) -> Result<String, String> {
        let hit = self.pick_surface_at(position)?;
        let feature = hit.and_then(|hit| feature_of_face(&hit.face_key));
        let feature = feature.ok_or("No feature at this point. Select a face of a feature.")?;
        self.show_feature_dimensions(Some(feature))?;
        let has_dimensions = self
            .frame
            .feature_dimensions
            .iter()
            .any(|it| it.has_labels());
        Ok(match has_dimensions {
            true => "Select one of the dimensions of the feature".into(),
            false => {
                "The sketches of this feature have no dimension. Select another feature.".into()
            }
        })
    }
}

/// The feature that made a face, from the key of the face in hexadecimal digits.
fn feature_of_face(key: &str) -> Option<DatumFeatureId> {
    let key = FaceKey::decode_hex(key).ok()?;
    let name = ReferenceEnvelope::decode(key.as_bytes()).ok()?;
    Some(DatumFeatureId(name.context))
}

/// The text of a dimension in the view, its place, and the parameter that drives it.
pub(super) struct DimensionText {
    pub(super) pixel: [i32; 2],
    pub(super) text: String,
    pub(super) parameter: String,
    pub(super) in_open_sketch: bool,
}
