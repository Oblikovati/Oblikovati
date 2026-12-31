// SPDX-License-Identifier: GPL-2.0-only

//! The strokes at the cursor while a sketch is open, and the view of a sketch that opens (#4308).

use super::{DesktopRuntime, view_tools::optics::camera_of_picture, window_state::STATUS_SIZES};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{
    PanelValue, SketchAnnotation, SketchOverlayPalette, SketchOverlaySampler, SketchRenderPlane,
    SketchRenderPrimitive,
};
use oblikovati_foundation::{Dimension, DocumentId, SketchLocalEntityId as SketchEntityId};
use oblikovati_gui::{GuiPrecisePoint, GuiSketchPickCue};
use oblikovati_viewport::{ViewportCamera, ViewportPlaneFrame, ViewportSketchPreviewSource};
use oblikovati_workspace::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// tol:metric — a point this near to the plane of a sketch, in centimeters, belongs to its view.
const ON_PLANE: f64 = 1.0e-3;

/// Everything that can change the strokes at the cursor.
#[derive(Clone, Debug, PartialEq)]
struct PreviewKey {
    cursor: Option<[i32; 2]>,
    /// The typed position, in centimeters. It stands for the pointer.
    typed: Option<[f64; 2]>,
    camera: ViewportCamera,
    document: Option<(DocumentId, u64)>,
    tool: Option<(String, BTreeMap<String, PanelValue>)>,
    selected: Vec<u64>,
    /// The selected placed blocks and images.
    placed: [Vec<u64>; 2],
    /// The selected segments of control polygons and handles of splines.
    spline_parts: Vec<(SketchEntityId, usize)>,
    handles_hidden: bool,
    /// The entities of the marks that the user points at or selected.
    marked: Vec<u64>,
    /// The entities of the mark below the pointer.
    pointed: Vec<u64>,
    /// The entities of the problem that Sketch Doctor shows.
    problem: Vec<u64>,
    /// The number of loops in Region Properties; the list only becomes longer.
    regions: usize,
    /// A new image waits for its place.
    places_image: bool,
    /// The tension in the open Spline Tension window, and the base point of Move while it waits for
    /// the end point.
    window: (Option<u8>, Option<[f64; 2]>),
}

/// The strokes to show, and whether the window has them already.
#[derive(Default)]
pub(super) struct SketchPreviewState {
    key: Option<PreviewKey>,
    strokes: Option<Arc<dyn SketchOverlaySampler>>,
    revision: u64,
    dirty: bool,
    /// The sizes at the cursor, for the fields of the active tool.
    sizes: BTreeMap<String, String>,
    /// The documents whose messages about their file the user has.
    told: BTreeSet<DocumentId>,
    /// The position in the fields of Precise Input that the user did not accept.
    pub(super) typed: Option<GuiPrecisePoint>,
    /// The name of the point below the pointer.
    pub(super) cue: Option<GuiSketchPickCue>,
}

impl SketchPreviewState {
    /// True the first time for each document.
    pub(super) fn tells_first_time(&mut self, document: DocumentId) -> bool {
        self.told.insert(document)
    }

    pub(super) fn sizes(&self) -> &BTreeMap<String, String> {
        &self.sizes
    }

    pub(super) fn show(&mut self, strokes: Option<Arc<dyn SketchOverlaySampler>>) {
        self.dirty |= strokes.is_some() || self.strokes.is_some();
        self.strokes = strokes;
        self.revision += 1;
    }

    /// Give the same strokes to the window again. New strokes of the sketch cover older ones, thus
    /// a selected curve lost its color when only its curvature comb changed (ellipse-21).
    pub(super) fn draw_over_new_sketches(&mut self) {
        self.dirty |= self.strokes.is_some();
        self.revision += 1;
    }
}

/// One cursor position in the form that the viewport reads.
struct CursorStrokes {
    strokes: Arc<dyn SketchOverlaySampler>,
    revision: u64,
    palette: SketchOverlayPalette,
}

impl ViewportSketchPreviewSource for CursorStrokes {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_preview(
        &self,
        deflection: f64,
        color: &Rgba,
    ) -> Result<Vec<SketchRenderPrimitive>, String> {
        let palette = SketchOverlayPalette {
            preview: color.clone(),
            ..self.palette.clone()
        };
        let batch = self.strokes.sample(deflection, &palette)?;
        Ok(batch.items.into_iter().map(|item| item.primitive).collect())
    }
}

/// The new strokes for the window; the inner value is empty when the window must clear them.
pub(super) type SketchPreviewUpdate = Option<Box<dyn ViewportSketchPreviewSource>>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make the strokes for the cursor again when the cursor, the view, or the tool changed.
    pub(super) fn refresh_sketch_preview(&mut self) {
        self.follow_sketch_tool();
        let key = self.preview_key();
        if key == self.frame.sketch_preview.key {
            return;
        }
        self.hide_replaced_copies();
        let hidden = key.as_ref().is_some_and(|key| key.handles_hidden);
        self.frame.sketches.hide_handles(hidden);
        self.frame.sketch_preview.cue = None;
        let strokes = key.as_ref().and_then(|key| self.strokes_at(key));
        self.mark_places_at(key.as_ref());
        // The triad needs the plane in each frame, also when a view without a preview shows it. A
        // plane that is not available is told by the next click.
        let _ = self.edited_sketch_plane();
        let cursor = key.as_ref().and_then(|key| key.cursor);
        self.show_sizes_at(cursor);
        self.frame.sketch_preview.key = key;
        self.frame.sketch_preview.show(strokes);
    }

    fn mark_places_at(&mut self, key: Option<&PreviewKey>) {
        let place = key.and_then(|key| self.previewed_place(key));
        self.follow_split_marks(place);
    }

    /// Bring the parts that depend on the active tool to its state.
    fn follow_sketch_tool(&mut self) {
        self.follow_precise_window();
        self.end_triad_pick_with_tool();
        self.end_region_selection_with_tool();
        self.end_tension_without_spline();
        self.end_format_with_sketch();
        self.follow_path_text();
        self.end_notice_without_sketch();
        self.end_doctor_without_sketch();
        self.show_block_geometry();
        self.tell_open_notes();
        self.note_circle_tool();
        self.follow_sketch_frame();
    }

    /// `None` when no sketch is open. The cursor is `None` while it is not over the model.
    fn preview_key(&self) -> Option<PreviewKey> {
        self.active_sketch()?;
        Some(PreviewKey {
            cursor: self.previewed_cursor(),
            typed: self.typed_preview_place(),
            camera: self.current_camera,
            document: self.previewed_document(),
            tool: self.tool_and_values(),
            selected: self.workspace.selected_sketch_entities(),
            placed: self.selected_placed_items(),
            spline_parts: self.workspace.selected_spline_parts(),
            handles_hidden: self.workspace.spline_handles_hidden(),
            marked: self.entities_of_marks(),
            pointed: self.entities_of_hovered_mark(),
            problem: self.entities_of_problem(),
            regions: self.frame.sketch_input.regions.count(),
            places_image: self.places_sketch_image(),
            window: (self.frame.spline_tension, self.base_of_waiting_move()),
        })
    }

    fn selected_placed_items(&self) -> [Vec<u64>; 2] {
        let workspace = &self.workspace;
        [
            workspace.selected_sketch_blocks(),
            workspace.selected_open_images(),
        ]
    }

    /// The document and its generation, which changes with each edit.
    fn previewed_document(&self) -> Option<(DocumentId, u64)> {
        let document = self.workspace.active_document()?;
        Some((document.id(), document.generation()))
    }

    fn tool_and_values(&self) -> Option<(String, BTreeMap<String, PanelValue>)> {
        let tool = self.workspace.repl().active_tool()?;
        Some((tool.command_id().to_owned(), tool.commit_values()))
    }

    /// The typed position of the active tool. Move has its own preview.
    fn typed_preview_place(&self) -> Option<[f64; 2]> {
        self.active_sketch_tool()?;
        let typed = self.frame.sketch_preview.typed?;
        let place = self.typed_place(typed).ok()?;
        let units = self.sketch_units().ok()?;
        Some(place.map(|at| units.from_preferred(at, Dimension::Length).value))
    }

    /// The preview of Offset stays while its menu is open, because its switches are about it.
    fn previewed_cursor(&self) -> Option<[i32; 2]> {
        // The state of a menu can stay after its last choice; the popup tells what is visible.
        let has_menu = self.frame.popup_open && self.viewport_menu().is_some();
        if self.offset_is_active() && has_menu {
            return self.frame.sketch_preview.key.as_ref()?.cursor;
        }
        let cursor = self.cursor_over_model();
        cursor.filter(|_| self.hovered_mark().is_none())
    }

    fn strokes_at(&mut self, key: &PreviewKey) -> Option<Arc<dyn SketchOverlaySampler>> {
        if let Some(held) = self.held_geometry_strokes() {
            return Some(held);
        }
        let plane = render_plane(self.edited_sketch_plane().ok()?);
        if let Some(tight) = self.tension_strokes(plane) {
            return Some(tight);
        }
        let place = self.previewed_place(key);
        if key.places_image {
            return self.image_outline(place.map(|(at, _)| at), plane);
        }
        self.frame.sketch_preview.cue = self.cue_of_pointed_point(key.cursor, place);
        let workspace = &self.workspace;
        let strokes = workspace.preview_sketch_click(place, plane, &key.marked)?;
        let pointed = [key.pointed.as_slice(), &key.problem].concat();
        let strokes = workspace.point_out_sketch_entities(strokes, plane, &pointed);
        let strokes = self.with_moved_geometry(strokes, plane, place);
        Some(self.shade_region_loops(strokes, plane))
    }

    /// The typed place, else the one below the pointer. A view that cannot take a click has no
    /// preview; the click tells the reason.
    fn previewed_place(&mut self, key: &PreviewKey) -> Option<([f64; 2], f64)> {
        match key.typed {
            Some(place) => Some((place, 0.0)),
            None => self.sketch_position(key.cursor?).ok(),
        }
    }

    /// While the pointer is over a panel, the fields keep the sizes of its last position.
    fn show_sizes_at(&mut self, cursor: Option<[i32; 2]>) {
        let Some(cursor) = cursor.filter(|_| self.active_sketch_tool().is_some()) else {
            return;
        };
        // A position that the tool refuses has no sizes; the click tells the reason.
        let sizes = self
            .sketch_position(cursor)
            .ok()
            .and_then(|(point, radius)| self.workspace.sketch_sizes_at(point, radius).ok())
            .unwrap_or_default();
        self.frame.sketch_preview.sizes = sizes;
        let shown = self.sizes_for_fields();
        self.shell.property_panel_mut().show_live_values(shown);
    }

    /// The sizes at the pointer for the fields of the tool. Without size input only the
    /// status line has them (#4430).
    pub(super) fn sizes_for_fields(&self) -> BTreeMap<String, String> {
        if !self.takes_size_input() {
            return BTreeMap::new();
        }
        let mut sizes = self.frame.sketch_preview.sizes.clone();
        // This text is for the status line only; no field has its name.
        sizes.remove(STATUS_SIZES);
        sizes
    }

    /// Take the strokes at the cursor that the window does not show yet.
    pub(super) fn take_sketch_preview(&mut self) -> Option<SketchPreviewUpdate> {
        let palette = self.sketch_palette().cloned().unwrap_or_default();
        let state = &mut self.frame.sketch_preview;
        if !std::mem::take(&mut state.dirty) {
            return None;
        }
        let revision = state.revision;
        Some(state.strokes.clone().map(|strokes| {
            Box::new(CursorStrokes {
                strokes,
                revision,
                palette,
            }) as Box<dyn ViewportSketchPreviewSource>
        }))
    }

    pub(super) fn report_preview_failure(&mut self, cause: &str) {
        self.status_message = format!("The sketch preview is not drawn: {cause}");
    }

    /// Turn the view to the sketch that the user opened, when the part options want it.
    pub(super) fn face_opened_sketch(&mut self) {
        if !self.workspace.looks_at_sketch_plane() {
            return;
        }
        let plane = self.edited_sketch_plane();
        let faced = plane.and_then(|plane| {
            self.face_plane(plane)?;
            Ok(self.sketch_points_on(plane))
        });
        match faced {
            Ok(points) => self.show_hidden_points(points),
            Err(cause) => self.status_message = cause,
        }
    }

    /// The curves and the dimension texts of the sketches on `plane`. The camera looks at the
    /// origin of the plane, and a sketch can be far from it (scenario ellipse-19).
    fn sketch_points_on(&self, plane: ViewportPlaneFrame) -> Vec<[f64; 3]> {
        let labels = self.frame.annotations.iter().filter_map(|row| match row {
            SketchAnnotation::Dimension(label) => Some(label.at),
            _ => None,
        });
        let points = self.frame.sketches.model_points().into_iter().chain(labels);
        let height = |point: &[f64; 3]| {
            let parts = [0, 1, 2].map(|i| (point[i] - plane.origin[i]) * plane.normal[i]);
            parts.iter().sum::<f64>().abs()
        };
        points.filter(|point| height(point) <= ON_PLANE).collect()
    }

    /// Turn the camera to a plane, and keep the old view for View Previous.
    pub(super) fn face_plane(&mut self, plane: ViewportPlaneFrame) -> Result<(), String> {
        let camera = self.current_camera.facing_sketch(plane)?;
        self.remember_view();
        self.show_view(camera_of_picture(&camera, self.workspace.camera()));
        Ok(())
    }
}

pub(super) fn render_plane(plane: ViewportPlaneFrame) -> SketchRenderPlane {
    SketchRenderPlane {
        origin: plane.origin,
        x_axis: plane.x_axis,
        y_axis: plane.y_axis,
    }
}
