// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchPlacementRecipe, SketchPlane},
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};
#[path = "annotations.rs"]
mod annotations;
#[path = "fields.rs"]
mod fields;
use annotations::{annotation_beside, annotation_outside};
use fields::{PlacementFieldAction, PlacementFieldEntry};
#[path = "formats.rs"]
mod formats;
#[path = "line.rs"]
mod line;
#[path = "midpoint_line.rs"]
mod midpoint_line;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
#[path = "spline.rs"]
mod spline;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
#[path = "tangent_arc.rs"]
mod tangent_arc;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
#[path = "tangent_circle.rs"]
mod tangent_circle;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
pub(crate) use tangent_arc::TangentArcSource;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
#[path = "pending_dimension.rs"]
mod pending_dimension;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
pub(crate) use pending_dimension::{PendingDimensionChoice, PendingDimensionPlacement};
#[path = "typed_stage.rs"]
mod typed_stage;
pub(crate) struct SketchPlacementState {
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub pending_dimension: Option<PendingDimensionChoice>,
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub failure: Option<oblikovati_gui::GuiSketchPlacementFailure>,
    pub document: u64,
    pub sketch: DocumentSketchId,
    pub generation: u64,
    pub plane: SketchPlane,
    pub tool: crate::SketchPlacementTool,
    pub preview: Option<SketchPlacementRecipe>,
    pub resolved_preview: Option<oblikovati_viewport::ViewportSketchPreview>,
    accepted: Vec<[f64; 2]>,
    midpoint_vertex: Option<oblikovati_model::sketch::SketchEntityId>,
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    tangent_source: Option<TangentArcSource>,
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    tangent_circle_picks: Vec<(oblikovati_model::sketch::SketchEntityId, [f64; 2])>,
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) spline: spline::SplinePlacementData,
    line: line::LineChain,
    cursor_point: Option<[f64; 2]>,
    /// Where the numeric fields follow the pointer, in window pixels.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) cursor_pixel: Option<[i32; 2]>,
    /// Explicit vertex under the Point tool pointer, shared by preview and click (#4107).
    pub(crate) cursor_vertex: Option<([f64; 2], oblikovati_model::sketch::SketchEntityId)>,
    pub(crate) formats: oblikovati_api::types::SketchFormatModes,
    /// For Point: what the next click makes, and so what the command asks for.
    pub(crate) center_point: bool,
    repeated_click: bool,
    /// A typed value becomes a dimension unless the application option turns that off.
    pub(crate) committing_value_dimensions: bool,
    press: Option<PlacementPress>,
    navigation: [bool; 3],
    fields: PlacementFieldEntry,
}
/// How far from its first point a shape starts when values were typed with no pointer motion.
const TYPED_SEED_REACH: f64 = 1.;
struct PlacementPress {
    pixel: [i32; 2],
    dragged: bool,
}
pub(crate) enum PlacementAction {
    Idle,
    Cancel,
    FieldsChanged,
    CommitFields,
    FinishLine,
    RestartLine,
    Cursor { pixel: [i32; 2], place: bool },
}
impl SketchPlacementState {
    pub(crate) fn new(
        document: u64,
        sketch: DocumentSketchId,
        generation: u64,
        plane: SketchPlane,
        tool: crate::SketchPlacementTool,
    ) -> Result<Self, String> {
        tool.validate()?;
        Ok(Self {
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            pending_dimension: None,
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            failure: None,
            document,
            sketch,
            generation,
            plane,
            tool,
            preview: None,
            resolved_preview: None,
            accepted: Vec::new(),
            midpoint_vertex: None,
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            tangent_source: None,
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            tangent_circle_picks: Vec::new(),
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            spline: Default::default(),
            line: Default::default(),
            cursor_point: None,
            center_point: false,
            repeated_click: false,
            #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
            cursor_pixel: None,
            cursor_vertex: None,
            formats: Default::default(),
            committing_value_dimensions: true,
            press: None,
            navigation: [false; 3],
            fields: Default::default(),
        })
    }
    pub(crate) fn event(&mut self, event: ViewportEvent) -> PlacementAction {
        if let Some(action) = self.line_event(event) {
            return action;
        }
        if let ViewportEvent::Input(input) = event {
            let count = self.field_count();
            match self.fields.input(input, count) {
                PlacementFieldAction::Changed => return PlacementAction::FieldsChanged,
                PlacementFieldAction::Commit => return PlacementAction::CommitFields,
                PlacementFieldAction::Ignored => {}
            }
        }
        match event {
            ViewportEvent::Input(input) => self.input(input),
            ViewportEvent::Focus(false)
            | ViewportEvent::Mapped(false)
            | ViewportEvent::CloseRequested => PlacementAction::Cancel,
            _ => PlacementAction::Idle,
        }
    }
    fn field_count(&self) -> usize {
        if self.tool == crate::SketchPlacementTool::Line {
            return self.line_field_count();
        }
        // A repeated click leaves nothing to size yet: keys go to the command box instead.
        if self.repeated_click {
            return 0;
        }
        self.shown_field_count()
    }
    /// Every field asked for so far: a later stage's fields sit after an earlier stage's.
    fn shown_field_count(&self) -> usize {
        self.tool.stage_fields(self.accepted.len()).end
    }
    /// The fields showing beside the pointer; example: for the field display.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn placement_field_range(&self) -> std::ops::Range<usize> {
        self.tool.stage_fields(self.accepted.len())
    }
    /// A field's value before there is a shape to read it from, as the pointer gives it.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn stage_field_value(&self, index: usize) -> f64 {
        let typed = self.fields.typed_values().get(index).copied().flatten();
        let preview = self.preview.as_ref().and_then(|r| r.fields.get(index));
        if let Some(value) = typed.or_else(|| preview.map(|f| f.value)) {
            return value;
        }
        if index == 0 && self.least_typed_radius() > 0. {
            return self.least_typed_radius();
        }
        let (Some(first), Some(cursor)) = (self.accepted.first(), self.cursor_point) else {
            return 0.;
        };
        let delta = [cursor[0] - first[0], cursor[1] - first[1]];
        if self.tool.typed_field_dimension(index) == oblikovati_model::quantity::Dimension::Angle {
            return delta[1].atan2(delta[0]);
        }
        delta[0].hypot(delta[1]) * self.first_axis_scale()
    }
    /// A centered rectangle's second point is half a side from its center.
    fn first_axis_scale(&self) -> f64 {
        if matches!(
            self.tool,
            crate::SketchPlacementTool::ThreePointCenterRectangle
                | crate::SketchPlacementTool::MidpointLine
        ) {
            2.
        } else {
            1.
        }
    }
    /// The next point would complete the shape; example: before accepting typed values.
    pub(crate) fn at_finishing_stage(&self) -> bool {
        self.accepted.len() + 1 == self.tool.point_count()
    }
    /// Keys typed now reach no field, so they open the command box.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn takes_command_alias(&self) -> bool {
        self.tool != crate::SketchPlacementTool::Line && self.field_count() == 0
    }
    /// The shape at the typed sizes, on the pointer's side of its first point: nothing is left
    /// for the solver to move, so the first point stays exactly where it was placed.
    pub(crate) fn typed_seed_recipe(
        &self,
        construction: &dyn oblikovati_model::sketch::SketchCircleConstruction,
    ) -> Result<Option<SketchPlacementRecipe>, String> {
        let Some(start) = self.accepted.last().copied() else {
            return Ok(None);
        };
        let end = self.typed_end(start);
        let mut recipe = match self.tool.recipe(&self.accepted, end, construction) {
            Ok(recipe) => recipe,
            Err(_) if self.tool == crate::SketchPlacementTool::CenterPointArc => return Ok(None),
            Err(cause) => return Err(cause),
        };
        self.bind_midpoint_vertex(&mut recipe);
        recipe
            .apply_creation_formats(self.formats.construction, self.formats.centerline)
            .map_err(|cause| cause.to_string())?;
        Ok(Some(recipe))
    }
    /// A typed zero size on a tool that shrugs it off: the shape is dropped, not refused.
    pub(crate) fn typed_size_is_zero(&self) -> bool {
        self.fields
            .typed_values()
            .iter()
            .enumerate()
            .any(|(index, value)| {
                *value == Some(0.)
                    && self.tool.typed_field_dimension(index)
                        != oblikovati_model::quantity::Dimension::Angle
            })
    }
    /// Keep Point preview and commit bound to the same authored role and coincidence.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn point_placement(
        &self,
        position: [f64; 2],
        coincident_with: Option<oblikovati_model::sketch::SketchEntityId>,
    ) -> oblikovati_model::history::SketchPointPlacement {
        oblikovati_model::history::SketchPointPlacement {
            position,
            center: self.center_point,
            coincident_with,
        }
    }
    /// The pointer's sketch position, once it has moved over the sketch.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn pointer_position(&self) -> Option<[f64; 2]> {
        self.cursor_point
    }
    pub(crate) fn field_prompt(&self) -> String {
        let stage = self.prompt();
        if self.tool == crate::SketchPlacementTool::Line {
            return stage;
        }
        self.preview
            .as_ref()
            .map(|recipe| format!("{stage}  {}", self.fields.prompt(&recipe.fields)))
            .unwrap_or(stage)
    }
    pub(crate) fn fields_engaged(&self) -> bool {
        self.fields.engaged()
    }
    pub(crate) fn fields_invalid(&self) -> bool {
        self.fields.has_invalid_value()
    }
    pub(crate) fn field_view(&self, index: usize) -> fields::PlacementFieldView {
        self.fields.view(index)
    }
    pub(crate) fn evaluate_line_values(&mut self, evaluate: &dyn Fn(usize, &str) -> Option<f64>) {
        self.fields.evaluate_line_fields(evaluate);
    }
    /// Typed values with where each dimension's text goes: beside the edge it measures.
    pub(crate) fn locks_for(
        &self,
        recipe: &SketchPlacementRecipe,
    ) -> Result<Vec<Option<oblikovati_model::history::SketchPlacementFieldLock>>, String> {
        let mut locks = self.fields.preview_locks();
        fields::validate_dimension_locks(&recipe.fields, &locks)?;
        for (lock, field) in locks.iter_mut().zip(&recipe.fields) {
            if let Some(lock) = lock {
                lock.text_point = Some(match field.binding {
                    // Outside the arc: its radius text already sits between center and start.
                    oblikovati_model::sketch::SketchPlacementBinding::ArcSweep(_) => {
                        annotation_outside(recipe.points[0], field.witness)
                    }
                    _ => annotation_beside(field.witness),
                });
            }
        }
        Ok(locks)
    }
    fn input(&mut self, input: ViewportInput) -> PlacementAction {
        match input {
            ViewportInput::Key { key, pressed } => self.key(key, pressed),
            ViewportInput::PhysicalKey {
                command: Some(key),
                pressed,
                ..
            } => self.key(key, pressed),
            ViewportInput::PhysicalKey { .. } | ViewportInput::Text(_) => PlacementAction::Idle,
            ViewportInput::Wheel { .. } => {
                self.press = None;
                PlacementAction::Idle
            }
            ViewportInput::Motion { position, .. } => self.motion(position),
            ViewportInput::Button {
                button,
                pressed,
                position,
                ..
            } => self.button(button, pressed, position),
        }
    }
    fn key(&mut self, key: ViewportKey, pressed: bool) -> PlacementAction {
        let index = match key {
            ViewportKey::Pan => Some(0),
            ViewportKey::Zoom => Some(1),
            ViewportKey::Orbit => Some(2),
            _ => None,
        };
        if let Some(index) = index {
            self.navigation[index] = pressed;
            self.press = None;
        }
        if pressed && matches!(key, ViewportKey::Home | ViewportKey::Previous) {
            self.press = None;
        }
        if key == ViewportKey::Cancel && pressed {
            return PlacementAction::Cancel;
        }
        PlacementAction::Idle
    }
    fn motion(&mut self, pixel: [i32; 2]) -> PlacementAction {
        if self.navigation.contains(&true) {
            return PlacementAction::Idle;
        }
        self.track_drag(pixel);
        PlacementAction::Cursor {
            pixel,
            place: false,
        }
    }
    fn button(
        &mut self,
        button: ViewportButton,
        pressed: bool,
        pixel: [i32; 2],
    ) -> PlacementAction {
        if button != ViewportButton::Left || self.navigation.contains(&true) {
            self.press = None;
            return PlacementAction::Idle;
        }
        let line = self.tool == crate::SketchPlacementTool::Line;
        if pressed {
            self.press = Some(PlacementPress {
                pixel,
                dragged: false,
            });
            if line {
                return self.line_press(pixel);
            }
            return PlacementAction::Cursor { pixel, place: true };
        }
        self.track_drag(pixel);
        let place = self.press.take().is_some_and(|press| press.dragged);
        if line {
            return self.line_release(place);
        }
        if place {
            return PlacementAction::Cursor { pixel, place: true };
        }
        PlacementAction::Idle
    }
    fn track_drag(&mut self, pixel: [i32; 2]) {
        let Some(press) = &mut self.press else {
            return;
        };
        let [dx, dy] = std::array::from_fn(|i| f64::from(pixel[i]) - f64::from(press.pixel[i]));
        // Go #2014: strictly more than four framebuffer pixels turns release into the next click.
        press.dragged |= dx * dx + dy * dy > 16.;
    }
    pub(crate) fn cursor(
        &mut self,
        point: Option<[f64; 2]>,
        place: bool,
        construction: &dyn oblikovati_model::sketch::SketchCircleConstruction,
    ) -> Result<Option<SketchPlacementRecipe>, String> {
        self.resolved_preview = None;
        self.preview = None;
        self.cursor_point = point;
        let Some(point) = point else {
            self.press = None;
            return Ok(None);
        };
        // A click where the last one landed is no shape yet: the command keeps asking.
        if self.accepted.last() == Some(&point) {
            self.repeated_click |= place;
            return Ok(None);
        }
        self.repeated_click = false;
        if self.accepted.len() + 1 < self.tool.point_count() {
            if place {
                let point = self.typed_stage_point(self.arc_start_at_radius(point));
                self.accept_stage_point(point)?;
                self.capture_anchor_vertex(point);
            }
            return Ok(None);
        }
        let point = self.typed_finishing_point(point);
        if self
            .tool
            .has_no_curve_through(&self.accepted, point, construction)
        {
            return Ok(None);
        }
        let Some(mut recipe) = self.cursor_recipe(point, place, construction)? else {
            return Ok(None);
        };
        self.bind_midpoint_vertex(&mut recipe);
        recipe
            .apply_creation_formats(self.formats.construction, self.formats.centerline)
            .map_err(|cause| cause.to_string())?;
        self.preview = Some(recipe.clone());
        Ok(place.then_some(recipe))
    }
    pub(crate) fn abandon_press(&mut self) {
        self.resolved_preview = None;
        self.press = None;
        self.preview = None;
    }
    pub(crate) fn restart(&mut self, generation: u64) {
        self.resolved_preview = None;
        self.fields = Default::default();
        self.generation = generation;
        self.accepted.clear();
        self.midpoint_vertex = None;
        #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
        {
            self.failure = None;
            self.tangent_source = None;
            self.tangent_circle_picks.clear();
        }
        self.cursor_point = None;
        self.cursor_vertex = None;
        self.press = None;
        self.preview = None;
    }
    pub(crate) fn prompt(&self) -> String {
        if self.tool == crate::SketchPlacementTool::Line {
            return self.line_prompt();
        }
        if self.tool == crate::SketchPlacementTool::Point {
            return if self.center_point {
                "Select center point".to_owned()
            } else {
                "Select Sketch Point".to_owned()
            };
        }
        #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
        if self.tool == crate::SketchPlacementTool::TangentCircle {
            return self.tool.prompt(self.tangent_circle_picks.len());
        }
        self.tool.prompt(self.accepted.len())
    }
    fn accept_point(&mut self, point: [f64; 2]) -> Result<(), String> {
        if point.iter().any(|value| !value.is_finite()) || self.accepted.last() == Some(&point) {
            return Err(format!(
                "placement point {point:?}: expected a finite point distinct from the preceding point"
            ));
        }
        self.accepted.push(point);
        Ok(())
    }
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod interaction_tests;

#[cfg(test)]
#[path = "midpoint_line_tests.rs"]
mod midpoint_line_tests;
