// SPDX-License-Identifier: GPL-2.0-only
use crate::GuiFrameRequest;
use oblikovati_api::types::{
    TOKEN_DIMENSION_DRIVEN, TOKEN_DIMENSION_DRIVING, TOKEN_DIMENSION_SKETCH, TOKEN_SKETCH_SELECTED,
};
#[path = "dimension_labels/layout.rs"]
mod layout;
pub(crate) use layout::{LabelPosition, dimension_label_layout};

/// Semantic annotation colours; example: `GuiDimensionLabelRole::Driven` for a reference value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiDimensionLabelRole {
    Driving,
    Driven,
    Preview,
    LoftPlacedSection,
}
/// Owned physical screen coordinates; example: submit one label after native camera projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDimensionLabel {
    pub pixel: [i32; 2],
    /// The projected dimension line, when this measurement has a linear line.
    pub line: Option<[[i32; 2]; 2]>,
    /// The points between the ends of a curved dimension line; empty for a straight one.
    pub bend: Vec<[i32; 2]>,
    /// The measured geometry, projected independently of the offset line.
    pub witnesses: Option<[[i32; 2]; 2]>,
    pub unit: Option<String>,
    pub text: String,
    pub basic_box: bool,
    pub role: GuiDimensionLabelRole,
    /// A driving dimension opens its value editor on a double-click.
    pub edit: Option<crate::GuiDimensionEdit>,
}
impl GuiDimensionLabel {
    /// The straight parts of the dimension line, from end to end.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiDimensionLabel, GuiDimensionLabelRole};
    /// let label = GuiDimensionLabel {
    ///     pixel: [5, 9], line: Some([[0, 0], [10, 0]]), bend: vec![[5, 8]], witnesses: None,
    ///     unit: None, text: "90".into(), basic_box: false, edit: None,
    ///     role: GuiDimensionLabelRole::Driving,
    /// };
    /// assert!(label.segments().eq([[[0, 0], [5, 8]], [[5, 8], [10, 0]]]));
    /// ```
    pub fn segments(&self) -> impl Iterator<Item = [[i32; 2]; 2]> + '_ {
        let [from, to] = self.line.map_or([None; 2], |ends| ends.map(Some));
        let bend = self.bend.iter().copied();
        let starts = from.into_iter().chain(bend.clone());
        starts.zip(bend.chain(to)).map(|(a, b)| [a, b])
    }
}
pub(crate) fn draw_dimension_labels(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    positions: &[Option<LabelPosition>],
) -> Vec<crate::GuiSketchMark> {
    let mut marks = Vec::new();
    let _numeric = crate::ui_scale::numeric_font(ui);
    let scale = request.layout_scale();
    let point = |pixel: [i32; 2]| [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    let draw = ui.get_background_draw_list();
    for (label, position) in request.commands.dimension_labels.iter().zip(positions) {
        let Some(position) = position else { continue };
        let selected = is_dimension_selected(request, label);
        let color = if selected {
            selected_color(ui, request)
        } else {
            leader_color(ui, request)
        };
        if let Some([from, to]) = label.line {
            for [a, b] in label.segments() {
                draw.add_line(point(a), point(b), color).build();
            }
            if let Some([a, b]) = label.witnesses {
                draw.add_line(point(a), point(from), color).build();
                draw.add_line(point(b), point(to), color).build();
            }
        }
        if position.center != position.anchor {
            let [dx, dy] =
                std::array::from_fn(|axis| position.anchor[axis] - position.center[axis]);
            let advance = (dx.abs() / (position.size[0] / 2. + 2.))
                .max(dy.abs() / (position.size[1] / 2. + 2.));
            if advance > 1. {
                let end = [
                    position.center[0] + dx / advance,
                    position.center[1] + dy / advance,
                ];
                draw.add_line(position.anchor, end, color).build();
            }
        }
    }
    // Paint labels after the measurement lines so neither a crossing witness nor
    // a nearby dimension can draw through the caption.
    for (label, position) in request.commands.dimension_labels.iter().zip(positions) {
        let Some(position) = position else { continue };
        let color = if is_dimension_selected(request, label) {
            selected_color(ui, request)
        } else {
            label_color(ui, request, label.role)
        };
        if label.role == GuiDimensionLabelRole::LoftPlacedSection {
            let anchor = [position.anchor[0] - 3., position.anchor[1] - 7.];
            crate::widget_abi::background_literal_text(ui, anchor, color, "+");
        }
        let top_left = std::array::from_fn(|axis| position.center[axis] - position.size[axis] / 2.);
        let lower = std::array::from_fn(|axis| top_left[axis] + position.size[axis] + 2.);
        let bounds = [top_left[0] - 2., top_left[1] - 2., lower[0], lower[1]];
        crate::declarative::accessible_values::record_annotation(
            &label.text,
            &label.caption(),
            bounds,
            label
                .edit
                .is_some()
                .then(|| is_dimension_selected(request, label)),
        );
        marks.extend(label.mark(bounds, scale));
        draw.add_rect(
            [top_left[0] - 2., top_left[1] - 2.],
            lower,
            annotation_backdrop(ui, request, position.center[1]),
        )
        .rounding(2.)
        .filled(true)
        .build();
        if label.basic_box {
            draw.add_rect(
                [top_left[0] - 3., top_left[1] - 3.],
                [lower[0] + 1., lower[1] + 1.],
                color,
            )
            .thickness(1.5)
            .build();
        }
        crate::widget_abi::background_literal_text(ui, top_left, color, &label.text);
        if let Some(unit) = label.unit.as_deref() {
            let prefix = if unit == "°" { "" } else { " " };
            let offset = ui.calc_text_size(format!("{}{prefix}", label.text))[0];
            crate::widget_abi::background_literal_text(
                ui,
                [top_left[0] + offset, top_left[1]],
                [color[0], color[1], color[2], color[3] * 0.8],
                unit,
            );
        }
    }
    marks
}
impl GuiDimensionLabel {
    /// Only a dimension of the open sketch can be selected.
    fn mark(&self, bounds: [f32; 4], scale: [f32; 2]) -> Option<crate::GuiSketchMark> {
        self.edit.as_ref().map(|edit| crate::GuiSketchMark {
            sketch: edit.sketch,
            constraint: edit.constraint,
            bounds: crate::sketch::constraint_glyphs::framebuffer_bounds(bounds, scale),
            dimension: true,
        })
    }
    fn caption(&self) -> std::borrow::Cow<'_, str> {
        match self.unit.as_deref() {
            Some("°") => format!("{}°", self.text).into(),
            Some(unit) => format!("{} {unit}", self.text).into(),
            None => (&self.text).into(),
        }
    }
}

fn annotation_backdrop(ui: &imgui::Ui, request: &GuiFrameRequest, y: f32) -> [f32; 4] {
    use oblikovati_viewport::ViewportBackground;
    let Some(scheme) = &request.commands.color_scheme else {
        return ui.style_color(imgui::StyleColor::WindowBg);
    };
    let rgb = match scheme.background() {
        ViewportBackground::Solid(rgb) => rgb.map(|channel| f32::from(channel) / 255.),
        ViewportBackground::VerticalGradient { top, bottom } => {
            let fraction = (y / ui.io().display_size[1].max(1.)).clamp(0., 1.);
            std::array::from_fn(|axis| {
                let start = f32::from(top[axis]);
                (start + (f32::from(bottom[axis]) - start) * fraction) / 255.
            })
        }
    };
    [rgb[0], rgb[1], rgb[2], 1.]
}
fn is_dimension_selected(request: &GuiFrameRequest, label: &GuiDimensionLabel) -> bool {
    label.edit.as_ref().is_some_and(|edit| {
        request
            .commands
            .selected_sketch_dimensions
            .contains(&(edit.sketch, edit.constraint))
    })
}
fn selected_color(ui: &imgui::Ui, request: &GuiFrameRequest) -> [f32; 4] {
    let Some(theme) = request.commands.theme.as_ref() else {
        return ui.style_color(imgui::StyleColor::Text);
    };
    let color = &theme.palette()[&TOKEN_SKETCH_SELECTED];
    [color.r, color.g, color.b, color.a]
}
fn leader_color(ui: &imgui::Ui, request: &GuiFrameRequest) -> [f32; 4] {
    let [r, g, b, _] = annotation_backdrop(ui, request, ui.io().display_size[1] * 0.5);
    let gray = crate::theme::hex_rgb(if r.max(g).max(b) > 0.5 {
        0x636B7E
    } else {
        0x7C8496
    });
    // A named scheme can have a gray background, on which gray lines are not visible.
    request
        .commands
        .color_scheme
        .as_ref()
        .map_or(gray, |scheme| scheme.contrasting_ink(gray))
}
fn label_color(ui: &imgui::Ui, request: &GuiFrameRequest, role: GuiDimensionLabelRole) -> [f32; 4] {
    let token = match role {
        GuiDimensionLabelRole::Driving => TOKEN_DIMENSION_DRIVING,
        GuiDimensionLabelRole::Driven => TOKEN_DIMENSION_DRIVEN,
        GuiDimensionLabelRole::Preview | GuiDimensionLabelRole::LoftPlacedSection => {
            TOKEN_DIMENSION_SKETCH
        }
    };
    let Some(theme) = request.commands.theme.as_ref() else {
        return ui.style_color(imgui::StyleColor::Text);
    };
    let color = &theme.palette()[&token];
    let preferred = [color.r, color.g, color.b, color.a];
    request
        .commands
        .color_scheme
        .as_ref()
        .map_or(preferred, |scheme| scheme.contrasting_ink(preferred))
}
pub(crate) fn validate_dimension_labels(labels: &[GuiDimensionLabel]) -> Result<(), String> {
    for label in labels {
        if label.text.is_empty() || label.text.contains('\0') {
            return Err(format!(
                "dimension label {label:?}: expected nonempty text without NUL"
            ));
        }
    }
    Ok(())
}
