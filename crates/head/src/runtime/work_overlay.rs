// SPDX-License-Identifier: GPL-2.0-only
//! Work planes, work axes, work points, and the outline of the selected items (#4308).

use super::{
    DesktopRuntime,
    blend_points::BlendPointTool,
    curve_overlay::{Outline, ShownCurves},
    datum_preview::DatumPanelKey,
    object_looks::ShownLines,
    placement_guides::ShownGuides,
    selected_strokes::SELECTED_WIDTH,
    view_mirror::ViewMirror,
};
use oblikovati_api::{
    types::{Rgba, TOKEN_PLANE_FAINT, TOKEN_PLANE_FILL, TOKEN_PLANE_SELECTED, ThemeToken},
    wire::ObjectVisibilityView,
};
use oblikovati_command_core::{ModelItem, PanelValue, WorkFeatureKind};
use oblikovati_foundation::DocumentId;
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};

/// The color of a work axis; a theme has no token for it.
const AXIS_COLOR: Rgba = Rgba {
    r: 0.85,
    g: 0.65,
    b: 0.25,
    a: 0.9,
};
const AXIS_WIDTH: f32 = 1.5;
/// The color of a curve, which is different from the axes, the sketches, and the selection. It has
/// contrast with a dark and with a bright background.
const CURVE_COLOR: Rgba = Rgba {
    r: 0.1,
    g: 0.55,
    b: 0.9,
    a: 1.0,
};
const BOX_WIDTH: f32 = 1.5;
/// The color of an item that stops a feature. The panel shows its field in red too.
const DEFECT_COLOR: Rgba = Rgba {
    r: 0.95,
    g: 0.1,
    b: 0.1,
    a: 1.0,
};
/// The faces that a panel makes have the same color.
pub(super) const PREVIEW_COLOR: Rgba = {
    let [r, g, b, a] = WorkspaceDisplaySnapshot::ADDED_RGBA;
    Rgba { r, g, b, a }
};
/// How much a selected plane covers the model behind it.
const SELECTED_FILL: f32 = 0.3;
/// Half the size of the cross of a point, as a part of the view height.
const CROSS_RATIO: f64 = 0.008;

/// What the overlay depends on.
#[derive(Clone, Debug, PartialEq)]
struct OverlayKey {
    document: Option<(DocumentId, u64)>,
    curves: ShownCurves,
    mirror: ViewMirror,
    lines: ShownLines,
    selected: Vec<String>,
    /// The selected items that stop the feature of the open panel.
    defective: Vec<String>,
    /// The open panel of a work feature, which the overlay shows before OK.
    panel: Option<DatumPanelKey>,
    /// The color and the items of the highlight sets of the add-ins.
    highlighted: Vec<(Rgba, Vec<String>)>,
    theme: Option<u64>,
    selected_color: Option<[f32; 4]>,
    in_sketch: bool,
    visible: ObjectVisibilityView,
    /// The guides of a tool, and the points that lines connect.
    guides: (Option<ShownGuides>, Vec<String>),
    /// The tool for blend points, and whether a selection tool shows the control vertices.
    tools: (Option<BlendPointTool>, bool),
    /// The height of the view, when the overlay has crosses or guides. Their size on the screen is
    /// constant.
    view_height: Option<u64>,
}

/// The planes and the lines to draw over the model.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct WorkOverlay {
    pub(super) planes: Vec<ViewportDatumPlane>,
    pub(super) lines: Vec<ViewportDatumAxis>,
    has_crosses: bool,
}

#[derive(Default)]
pub(super) struct WorkOverlayState {
    shown: Option<OverlayKey>,
    has_crosses: bool,
}

struct Palette {
    fill: Rgba,
    border: Rgba,
    selected: Rgba,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The overlay when it is not the one that the window shows, else `None`.
    pub(super) fn take_work_overlay(&mut self) -> Option<WorkOverlay> {
        let key = self.overlay_key();
        if self.frame.work_overlay.shown.as_ref() == Some(&key) {
            return None;
        }
        let overlay = self.build_work_overlay(&key);
        let overlay = overlay.unwrap_or_else(|cause| {
            self.status_message = format!("Work features cannot be shown: {cause}");
            WorkOverlay::default()
        });
        self.frame.work_overlay.has_crosses = overlay.has_crosses;
        self.frame.work_overlay.shown = Some(self.overlay_key());
        Some(overlay)
    }

    fn overlay_key(&self) -> OverlayKey {
        let guides = (self.shown_guides(), self.guideline_points());
        OverlayKey {
            document: self.shown_document(),
            curves: self.shown_curves(),
            mirror: self.view_mirror(),
            lines: self.front_lines(),
            selected: self.outlined_items(),
            defective: self.defective_items(),
            panel: self.datum_panel_key(),
            highlighted: self.highlighted_with_related_plane(),
            theme: self.frame.theme_revision,
            selected_color: self.selected_color(),
            in_sketch: self.frame.in_sketch,
            visible: self.front_work_features(),
            view_height: self.overlay_height(guides.0.is_some()),
            guides,
            tools: (self.shown_blend_tool(), self.shows_hulls()),
        }
    }

    fn overlay_height(&self, has_guides: bool) -> Option<u64> {
        let has_screen_size = self.frame.work_overlay.has_crosses || has_guides;
        has_screen_size.then(|| self.current_camera.scale.to_bits())
    }

    fn shown_document(&self) -> Option<(DocumentId, u64)> {
        let document = self.workspace.active_document()?;
        Some((document.id(), document.generation()))
    }

    /// The strokes show a selected construction curve, because an outline would cover its dashes.
    fn outlined_items(&self) -> Vec<String> {
        let mut items = self.items_in_selection_color();
        items.retain(|item| self.construction_stroke(item).is_none());
        items
    }

    /// The items that the view shows in the color of the selection.
    pub(super) fn items_in_selection_color(&self) -> Vec<String> {
        if let Some(items) = self.relation_items() {
            return items;
        }
        if let Some(items) = self.items_of_spatial_mark() {
            return items;
        }
        if self.sketch3d_panels.active_panel().is_some() {
            return self.sketch3d_outlined_items();
        }
        if self.part_panel.is_active() || self.panel_takes_items() {
            return self.tool_selection();
        }
        self.selected_model_items().to_vec()
    }

    /// The items in all selection fields of the open panel.
    fn tool_selection(&self) -> Vec<String> {
        let Some(tool) = self.workspace.repl().active_tool() else {
            return self.assembly_viewport.all_items().cloned().collect();
        };
        let values = tool.commit_values();
        let items = values.into_values().filter_map(|value| match value {
            PanelValue::Selection(items) => Some(items),
            _ => None,
        });
        items.flatten().collect()
    }

    fn build_work_overlay(&mut self, key: &OverlayKey) -> Result<WorkOverlay, String> {
        let Some(palette) = self.overlay_palette() else {
            return Ok(WorkOverlay::default());
        };
        let mut overlay = WorkOverlay::default();
        let cross = self.current_camera.scale * CROSS_RATIO;
        // A sketch has its own axes; work features in front of it make it hard to read.
        if !self.frame.in_sketch {
            self.add_workspace_datums(&mut overlay, &palette, cross)?;
        }
        overlay.add_curves(&self.curve_outlines(), &key.lines);
        if let Some(panel) = &key.panel {
            overlay.add_preview(&self.previewed_datums(panel), cross);
        }
        self.outline_picks(&mut overlay, key, (&palette.selected, cross));
        self.mark_blend_points(&mut overlay, key, (&palette.selected, cross))?;
        self.add_guides(&mut overlay, key);
        overlay.add_outline(&self.guidelines(&key.guides.1), (&CURVE_COLOR, cross));
        Ok(key.mirror.overlay(overlay))
    }

    fn add_guides(&self, overlay: &mut WorkOverlay, key: &OverlayKey) {
        if let Some(guides) = &key.guides.0 {
            guides.add_to(overlay, self.current_camera.scale);
        }
    }

    fn mark_blend_points(
        &mut self,
        overlay: &mut WorkOverlay,
        key: &OverlayKey,
        (selected, cross): (&Rgba, f64),
    ) -> Result<(), String> {
        if key.tools.0.is_none() {
            return Ok(());
        }
        let marks = self.blend_point_marks()?.into_iter();
        for (places, color) in marks.zip([&CURVE_COLOR, selected]) {
            let dots: Vec<_> = places.into_iter().map(|at| [at, at]).collect();
            overlay.add_outline(&dots, (color, cross));
        }
        Ok(())
    }

    /// The selection comes after the highlight, thus its color wins on a common edge.
    fn outline_picks(&mut self, overlay: &mut WorkOverlay, key: &OverlayKey, style: (&Rgba, f64)) {
        let first = overlay.lines.len();
        for (color, items) in &key.highlighted {
            self.outline_items(overlay, items, (color, style.1));
        }
        self.outline_items(overlay, &key.selected, style);
        self.outline_defects(overlay, key, style.1);
        for copy in self.mirrored_outlines() {
            overlay.add_outline(&copy, (&PREVIEW_COLOR, style.1));
        }
        overlay.set_width_from(first, key.lines.picked_width);
    }

    /// An item that stops the feature is also a selected one, thus its red line comes later.
    fn outline_defects(&mut self, overlay: &mut WorkOverlay, key: &OverlayKey, width: f64) {
        self.outline_items(overlay, &key.defective, (&DEFECT_COLOR, width));
    }

    fn add_workspace_datums(
        &mut self,
        overlay: &mut WorkOverlay,
        palette: &Palette,
        cross: f64,
    ) -> Result<(), String> {
        let datums = self
            .workspace
            .shown_datums()
            .map_err(|cause| cause.to_string())?;
        overlay.add_datums(&datums, &self.front_work_features(), (palette, cross));
        self.add_points_out_of_range(overlay, cross)?;
        self.add_hulls(overlay, palette, cross)
    }

    /// The selection comes later, because a picked CV has the color of the selection.
    fn add_hulls(
        &mut self,
        overlay: &mut WorkOverlay,
        palette: &Palette,
        cross: f64,
    ) -> Result<(), String> {
        let [hulls, vertices] = self.shown_hulls()?;
        let first = overlay.lines.len();
        overlay.add_outline(&hulls, (&palette.border, cross));
        overlay.add_outline(&vertices, (&CURVE_COLOR, cross));
        overlay.lift_lines_from(first);
        Ok(())
    }

    /// The work features of a window behind the front one. The selection belongs to the front one.
    pub(super) fn window_work_overlay(
        &mut self,
        window: u64,
        view_height: f64,
    ) -> Result<WorkOverlay, String> {
        let mut overlay = WorkOverlay::default();
        let Some(palette) = self.overlay_palette() else {
            return Ok(overlay);
        };
        let datums = self.workspace.window_datums(window);
        let datums = datums.map_err(|cause| cause.to_string())?;
        let style = (&palette, view_height * CROSS_RATIO);
        overlay.add_datums(&datums, &self.shown_work_features(window), style);
        if self.window_shows_front_document(window) {
            let looks = self.lines_in(window);
            overlay.add_curves(&self.curve_outlines(), &looks);
        }
        Ok(overlay)
    }

    fn outline_items(&mut self, overlay: &mut WorkOverlay, items: &[String], style: (&Rgba, f64)) {
        for item in items.iter().filter(|item| has_outline(item)) {
            match self.outline_of(item) {
                Ok(lines) => {
                    let first = overlay.lines.len();
                    overlay.fill_plane(item, &lines, style.0);
                    overlay.add_outline(&lines, style);
                    if self.lifts_outline(item) {
                        overlay.lift_lines_from(first);
                    }
                }
                Err(cause) => self.status_message = format!("{item:?} is not shown: {cause}"),
            }
        }
    }

    /// The color scheme has one color for a face and one for the other items. There is none when
    /// the window cannot draw the background of the scheme.
    fn selected_color(&self) -> Option<[f32; 4]> {
        let mut items = self.selected_model_items().iter();
        let has_face = items.any(|item| ModelItem::of(item).is_own_face());
        let scheme = self.color_scheme().ok()?;
        Some(scheme.geometry_selection(has_face))
    }

    pub(super) fn outline_color(&self) -> Option<Rgba> {
        self.overlay_palette().map(|palette| palette.selected)
    }

    fn overlay_palette(&self) -> Option<Palette> {
        let colors = self.frame.theme.as_ref()?.palette();
        let color = |token: &ThemeToken| colors.get(token).cloned();
        Some(Palette {
            fill: color(&TOKEN_PLANE_FILL)?,
            border: color(&TOKEN_PLANE_FAINT)?,
            selected: match self.selected_color() {
                Some([r, g, b, a]) => Rgba { r, g, b, a },
                None => color(&TOKEN_PLANE_SELECTED)?,
            },
        })
    }
}

/// The preview shows an occurrence of a pattern. The part has no geometry with that name, thus an
/// outline would only put an error in the status bar (#4432).
pub(super) fn has_outline(item: &str) -> bool {
    !item.starts_with("occurrence:")
}

/// Object Visibility hides all work planes, all work axes, or all work points.
fn shows_shape(visible: &ObjectVisibilityView, shape: &[[f64; 3]]) -> bool {
    match shape.len() {
        4 => visible.work_planes,
        2 => visible.work_axes,
        _ => visible.work_points,
    }
}

impl WorkOverlay {
    fn add_datums(
        &mut self,
        datums: &[(String, Vec<[f64; 3]>)],
        visible: &ObjectVisibilityView,
        (palette, cross): (&Palette, f64),
    ) {
        let shapes = datums.iter().map(|(_, shape)| shape);
        for shape in shapes.filter(|shape| shows_shape(visible, shape)) {
            self.add_datum(shape, palette, cross);
        }
    }

    fn add_datum(&mut self, shape: &[[f64; 3]], palette: &Palette, cross: f64) {
        match shape {
            &[a, b, c, d] => self.planes.push(ViewportDatumPlane {
                corners: [a, b, c, d],
                fill: palette.fill.clone(),
                border: palette.border.clone(),
            }),
            &[start, end] => self.lines.push(ViewportDatumAxis {
                width: AXIS_WIDTH,
                selected: false,
                ..solid([start, end], &AXIS_COLOR)
            }),
            points => {
                self.has_crosses = true;
                let arms = points.iter().flat_map(|at| cross_at(*at, cross));
                self.lines.extend(arms.map(|arm| solid(arm, &AXIS_COLOR)));
            }
        }
    }

    fn add_curves(&mut self, curves: &[Outline], looks: &ShownLines) {
        for (item, lines) in curves.iter().filter(|_| looks.has_curves) {
            let is_template = looks.templates.contains(item);
            let color = if is_template {
                &looks.reference
            } else {
                &CURVE_COLOR
            };
            if let Some(opacity) = looks.xray {
                self.add_seen_through(lines, color, (looks.curve_width, opacity));
            }
            self.add_lines(lines, color, looks.curve_width);
        }
        self.add_lines(&looks.boxes, &CURVE_COLOR, BOX_WIDTH);
        self.add_lines(&looks.cameras, &CURVE_COLOR, BOX_WIDTH);
    }

    fn add_lines(&mut self, lines: &[[[f64; 3]; 2]], color: &Rgba, width: f32) {
        let drawn = lines.iter().filter(|[start, end]| start != end);
        self.lines.extend(drawn.map(|endpoints| ViewportDatumAxis {
            endpoints: *endpoints,
            color: color.clone(),
            width,
            // The view draws a line that is not selected as a center line, with dashes and dots.
            selected: true,
            over_faces: false,
        }));
    }

    /// A selected plane is a surface, also when its own display is off. Four thin lines did not
    /// tell a plane from a sketch rectangle (#4404).
    fn fill_plane(&mut self, item: &str, lines: &[[[f64; 3]; 2]], color: &Rgba) {
        let &[[a, _], [b, _], [c, _], [d, _]] = lines else {
            return;
        };
        if ModelItem::of(item).datum_kind() == Some(WorkFeatureKind::Plane) {
            self.add_filled_plane([a, b, c, d], color);
        }
    }

    fn add_filled_plane(&mut self, corners: [[f64; 3]; 4], color: &Rgba) {
        self.planes.push(ViewportDatumPlane {
            corners,
            fill: Rgba {
                a: SELECTED_FILL,
                ..color.clone()
            },
            border: color.clone(),
        });
    }

    fn add_preview(&mut self, shapes: &[(String, Vec<[f64; 3]>)], cross: f64) {
        for (_, shape) in shapes {
            match shape.as_slice() {
                &[a, b, c, d] => self.add_filled_plane([a, b, c, d], &PREVIEW_COLOR),
                &[start, end] => self.lines.push(solid([start, end], &PREVIEW_COLOR)),
                points => {
                    let points: Vec<_> = points.iter().map(|at| [*at, *at]).collect();
                    self.add_outline(&points, (&PREVIEW_COLOR, cross));
                }
            }
        }
    }

    /// A hull goes along the edges of its surface, which would hide it. Thus the view draws a hull
    /// and its CVs over the model.
    fn lift_lines_from(&mut self, first: usize) {
        for line in &mut self.lines[first..] {
            line.over_faces = true;
        }
    }

    pub(super) fn add_outline(&mut self, lines: &[[[f64; 3]; 2]], (color, cross): (&Rgba, f64)) {
        for line in lines {
            if line[0] != line[1] {
                self.lines.push(solid(*line, color));
                continue;
            }
            self.has_crosses = true;
            let arms = cross_at(line[0], cross).into_iter();
            self.lines.extend(arms.map(|arm| solid(arm, color)));
        }
    }
}

fn solid(endpoints: [[f64; 3]; 2], color: &Rgba) -> ViewportDatumAxis {
    ViewportDatumAxis {
        endpoints,
        color: color.clone(),
        width: SELECTED_WIDTH,
        selected: true,
        over_faces: false,
    }
}

fn cross_at(at: [f64; 3], half: f64) -> [[[f64; 3]; 2]; 3] {
    std::array::from_fn(|axis| {
        let moved = |by: f64| {
            let mut end = at;
            end[axis] += by;
            end
        };
        [moved(-half), moved(half)]
    })
}
