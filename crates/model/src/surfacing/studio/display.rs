// SPDX-License-Identifier: GPL-2.0-only
//! Studio viewport display controls, scene objects, draw precision, anti-aliasing,
//! transparency, X-ray, and multi-window visibility state (Milestone M49; Refs #4260, #4261).

use super::DEFAULT_LAYER_ID;
use crate::named_view::NamedViewCamera;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_api::types::ProjectionTypeEnum;
use std::collections::{BTreeMap, BTreeSet};

/// Kind of scene object tracked by Studio display controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StudioObjectKind {
    Surface,
    Curve,
}

impl StudioObjectKind {
    /// Lowercase category identifier used in per-window/X-ray/pick filters.
    pub fn category_name(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Curve => "curve",
        }
    }
}

/// Studio scene object with per-object visibility, pick, template, bbox, CV/hull, and draw style state.
#[derive(Clone, Debug)]
pub struct StudioSceneObject {
    pub id: String,
    pub kind: StudioObjectKind,
    pub visible: bool,
    pub picked: bool,
    pub templated: bool,
    pub bbox_only: bool,
    pub show_cvs: bool,
    pub show_hulls: bool,
    pub layer_id: u32,
    pub parent_group: Option<String>,
    pub patch: Option<NurbsSurfacePatch>,
    pub curve: Option<NurbsCurve3D>,
    pub draw_color: [f32; 4],
    pub line_width_px: f32,
    pub dashed_stale: bool,
}

impl StudioSceneObject {
    /// Construct a visible Studio surface scene object.
    pub fn surface(id: impl Into<String>, patch: NurbsSurfacePatch) -> Self {
        Self {
            id: id.into(),
            kind: StudioObjectKind::Surface,
            visible: true,
            picked: false,
            templated: false,
            bbox_only: false,
            show_cvs: false,
            show_hulls: false,
            layer_id: DEFAULT_LAYER_ID,
            parent_group: None,
            patch: Some(patch),
            curve: None,
            draw_color: [0.72, 0.76, 0.82, 1.0],
            line_width_px: 1.0,
            dashed_stale: false,
        }
    }

    /// Construct a visible Studio curve scene object.
    pub fn curve(id: impl Into<String>, curve: NurbsCurve3D) -> Self {
        Self {
            id: id.into(),
            kind: StudioObjectKind::Curve,
            visible: true,
            picked: false,
            templated: false,
            bbox_only: false,
            show_cvs: false,
            show_hulls: false,
            layer_id: DEFAULT_LAYER_ID,
            parent_group: None,
            patch: None,
            curve: Some(curve),
            draw_color: [0.95, 0.82, 0.25, 1.0],
            line_width_px: 1.0,
            dashed_stale: false,
        }
    }
}

/// Per-viewport window camera, category visibility, and grid state.
#[derive(Clone, Debug)]
pub struct StudioViewportWindow {
    pub name: String,
    pub camera: NamedViewCamera,
    pub hidden_categories: BTreeSet<String>,
    pub grid_visible: bool,
}

impl StudioViewportWindow {
    /// Build a validated standard Studio viewport window (`Top`, `Front`, `Right`, `Perspective`).
    pub fn standard(name: &str) -> Self {
        let cam = match name {
            "Top" => NamedViewCamera {
                eye: [0.0, 0.0, 20.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 1.0, 0.0],
                fov: 35.0,
                projection: ProjectionTypeEnum(86274),
            },
            "Front" => NamedViewCamera {
                eye: [0.0, -20.0, 0.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
                fov: 35.0,
                projection: ProjectionTypeEnum(86274),
            },
            "Right" | "Side" => NamedViewCamera {
                eye: [20.0, 0.0, 0.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
                fov: 35.0,
                projection: ProjectionTypeEnum(86274),
            },
            _ => NamedViewCamera {
                eye: [14.0, -14.0, 10.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 0.0, 1.0],
                fov: 45.0,
                projection: ProjectionTypeEnum(86273),
            },
        };
        let _ = cam.validate();
        Self {
            name: name.to_string(),
            camera: cam,
            hidden_categories: BTreeSet::new(),
            grid_visible: true,
        }
    }
}

/// Studio display controls state owned by the desktop shell.
#[derive(Clone, Debug)]
pub struct StudioDisplayState {
    pub objects: BTreeMap<String, StudioSceneObject>,
    pub groups: BTreeMap<String, bool>,
    pub chord_tolerance: f64,
    pub tessellation_grid: usize,
    pub curve_line_width_px: f32,
    pub double_line_width_px: f32,
    pub reference_color_rgba: [f32; 4],
    pub history_parent_curve: Option<String>,
    pub history_child_surface: Option<String>,
    pub history_update_count: usize,
    pub shaded_aa_enabled: bool,
    pub gpu_max_aa_samples: u32,
    pub active_aa_samples: u32,
    pub warnings: Vec<String>,
    pub wireframe_aa_enabled: bool,
    pub windows: BTreeMap<String, StudioViewportWindow>,
    pub surface_transparency_pct: f32,
    pub xray_categories: BTreeSet<String>,
    pub last_pick_result: Option<String>,
    pub last_snap_result: Option<String>,
    pub toggle_type: String,
    pub toggle_scope: String,
}

impl Default for StudioDisplayState {
    fn default() -> Self {
        Self {
            objects: BTreeMap::new(),
            groups: BTreeMap::new(),
            chord_tolerance: 0.05,
            tessellation_grid: 8,
            curve_line_width_px: 1.0,
            double_line_width_px: 2.0,
            reference_color_rgba: [0.55, 0.55, 0.60, 1.0],
            history_parent_curve: None,
            history_child_surface: None,
            history_update_count: 0,
            shaded_aa_enabled: false,
            gpu_max_aa_samples: 8,
            active_aa_samples: 1,
            warnings: Vec::new(),
            wireframe_aa_enabled: false,
            windows: BTreeMap::new(),
            surface_transparency_pct: 0.0,
            xray_categories: BTreeSet::new(),
            last_pick_result: None,
            last_snap_result: None,
            toggle_type: String::new(),
            toggle_scope: String::new(),
        }
    }
}

impl StudioDisplayState {
    /// Switch all picked objects to bounding-box-only display.
    pub fn set_picked_bounding_box_only(&mut self, bbox_only: bool) {
        for obj in self.objects.values_mut().filter(|o| o.picked) {
            obj.bbox_only = bbox_only;
        }
    }

    /// Pick an object by clicking its bounding-box edge (if visible and non-templated).
    pub fn pick_object_by_id(&mut self, id: &str) -> Option<String> {
        let result = if let Some(obj) = self.objects.get_mut(id) {
            if obj.visible && !obj.templated {
                obj.picked = true;
                Some(obj.id.clone())
            } else {
                None
            }
        } else {
            None
        };
        self.last_pick_result = result.clone();
        result
    }

    /// Show CVs and hulls on all picked objects.
    pub fn set_picked_cvs_and_hulls(&mut self, show_cvs: bool, show_hulls: bool) {
        for obj in self.objects.values_mut().filter(|o| o.picked) {
            obj.show_cvs = show_cvs;
            obj.show_hulls = show_hulls;
        }
    }

    /// Show hulls only on currently picked objects (Scope Active).
    pub fn set_hulls_scope_active(&mut self) {
        for obj in self.objects.values_mut() {
            obj.show_hulls = obj.picked;
        }
    }

    /// Halve chord tolerance and double tessellation grid without altering underlying geometry.
    pub fn increase_draw_precision(&mut self) {
        self.chord_tolerance *= 0.5;
        self.tessellation_grid = (self.tessellation_grid * 2).min(128);
    }

    /// Set curve display line width in pixels across all curves.
    pub fn set_curve_line_width(&mut self, width_px: f32) {
        self.curve_line_width_px = width_px;
        for obj in self
            .objects
            .values_mut()
            .filter(|o| o.kind == StudioObjectKind::Curve)
        {
            obj.line_width_px = width_px;
        }
    }

    /// Set the reference/templated display color across all templated objects.
    pub fn set_reference_color(&mut self, rgba: [f32; 4]) {
        self.reference_color_rgba = rgba;
        for obj in self.objects.values_mut().filter(|o| o.templated) {
            obj.draw_color = rgba;
        }
    }

    /// Hide all unselected surfaces while keeping groups that contain a picked surface visible.
    pub fn hide_unselected_surfaces(&mut self) {
        let mut keep_groups = BTreeSet::new();
        for obj in self.objects.values_mut() {
            if obj.kind == StudioObjectKind::Surface && !obj.picked {
                obj.visible = false;
            }
            if obj.picked
                && let Some(g) = &obj.parent_group
            {
                keep_groups.insert(g.clone());
            }
        }
        for (g, vis) in &mut self.groups {
            *vis = keep_groups.contains(g);
        }
    }

    /// Make all picked objects invisible and clear their pick state.
    pub fn make_picked_invisible(&mut self) {
        for obj in self.objects.values_mut().filter(|o| o.picked) {
            obj.visible = false;
            obj.picked = false;
        }
    }

    /// Make all objects visible (clears per-object invisible flags; layer visibility still applies).
    pub fn make_all_visible(&mut self) {
        for obj in self.objects.values_mut() {
            obj.visible = true;
        }
    }

    /// Invert every object's visibility flag.
    pub fn toggle_all_visibility(&mut self) {
        for obj in self.objects.values_mut() {
            obj.visible = !obj.visible;
        }
    }

    /// Template all picked objects (non-pickable reference draw style).
    pub fn template_picked(&mut self) -> Vec<String> {
        let ref_color = self.reference_color_rgba;
        let mut templated_ids = Vec::new();
        for obj in self.objects.values_mut().filter(|o| o.picked) {
            obj.templated = true;
            obj.picked = false;
            obj.draw_color = ref_color;
            templated_ids.push(obj.id.clone());
        }
        templated_ids
    }

    /// Resolve a pick/snap click on a templated or normal object.
    pub fn click_with_pick_tool(&mut self, id: &str) {
        if let Some(obj) = self.objects.get(id) {
            self.last_pick_result = if obj.visible && !obj.templated {
                Some(obj.id.clone())
            } else {
                None
            };
            self.last_snap_result = if obj.visible {
                Some(obj.id.clone())
            } else {
                None
            };
        }
    }

    /// Toggle shaded MSAA anti-aliasing on, clamped to `gpu_max_aa_samples`.
    pub fn set_shaded_aa(&mut self, enabled: bool) {
        self.shaded_aa_enabled = enabled;
        self.active_aa_samples = if enabled {
            4.min(self.gpu_max_aa_samples)
        } else {
            1
        };
    }

    /// Request an explicit MSAA sample count, clamping to `gpu_max_aa_samples` with a deduplicated warning.
    pub fn request_aa_samples(&mut self, requested: u32) {
        if requested > self.gpu_max_aa_samples {
            self.active_aa_samples = self.gpu_max_aa_samples;
            let msg = format!(
                "MSAA {requested}x unsupported; clamped to {}x",
                self.gpu_max_aa_samples
            );
            if !self.warnings.contains(&msg) {
                self.warnings.push(msg);
            }
        } else {
            self.active_aa_samples = requested;
        }
    }

    /// Hide a category (`"curve"`, `"surface"`, etc.) in a single named viewport window.
    pub fn hide_category_in_window(&mut self, window: &str, category: &str) {
        if let Some(win) = self.windows.get_mut(window) {
            win.hidden_categories.insert(category.to_string());
        }
    }

    /// Attempt to pick an object in a specific viewport window, honoring per-window hidden categories.
    pub fn pick_in_window(&mut self, window: &str, object_id: &str) {
        let hidden = self
            .objects
            .get(object_id)
            .and_then(|obj| {
                self.windows
                    .get(window)
                    .map(|win| win.hidden_categories.contains(obj.kind.category_name()))
            })
            .unwrap_or(true);
        self.last_pick_result = if hidden {
            None
        } else {
            Some(object_id.to_string())
        };
    }

    /// Invoke the configured Display Toggle in `window_name`.
    pub fn invoke_toggle_in_window(&mut self, window_name: &str) {
        if self.toggle_type == "Grid"
            && self.toggle_scope == "Current Window"
            && let Some(win) = self.windows.get_mut(window_name)
        {
            win.grid_visible = !win.grid_visible;
        }
    }

    /// Set surface transparency percentage `[0, 100]` and update surface alpha channels.
    pub fn set_surface_transparency_pct(&mut self, pct: f32) {
        self.surface_transparency_pct = pct.clamp(0.0, 100.0);
        let alpha = (1.0 - self.surface_transparency_pct / 100.0).clamp(0.0, 1.0);
        for obj in self
            .objects
            .values_mut()
            .filter(|o| o.kind == StudioObjectKind::Surface)
        {
            obj.draw_color[3] = alpha;
        }
    }

    /// Resolve a click through a surface onto a curve behind it based on transparency or X-ray.
    pub fn click_overlapping(&mut self, front_surface: &str, back_curve: &str) {
        let curve_xray = self.xray_categories.contains("curve");
        let surface_transparent = self.surface_transparency_pct >= 100.0;
        self.last_pick_result = if curve_xray || surface_transparent {
            Some(back_curve.to_string())
        } else {
            Some(front_surface.to_string())
        };
    }

    /// Pick a curve and apply `double_line_width_px` highlight width.
    pub fn pick_curve_with_double_width(&mut self, curve_id: &str) {
        let w = self.double_line_width_px;
        if let Some(obj) = self.objects.get_mut(curve_id) {
            obj.picked = true;
            obj.line_width_px = w;
        }
    }

    /// Configure a single perspective window layout.
    pub fn set_single_perspective_layout(&mut self) {
        self.windows.clear();
        self.windows.insert(
            "Perspective".into(),
            StudioViewportWindow::standard("Perspective"),
        );
    }

    /// Configure a standard 2x2 four-view layout (`Top`, `Front`, `Right`, `Perspective`).
    pub fn set_four_view_layout(&mut self) {
        self.windows.clear();
        for name in ["Top", "Front", "Right", "Perspective"] {
            self.windows
                .insert(name.into(), StudioViewportWindow::standard(name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aa_clamping_deduplicates_warning() {
        let mut disp = StudioDisplayState {
            gpu_max_aa_samples: 4,
            ..Default::default()
        };
        disp.request_aa_samples(8);
        disp.request_aa_samples(8);
        assert_eq!(disp.active_aa_samples, 4);
        assert_eq!(disp.warnings.len(), 1);
    }

    #[test]
    fn transparency_and_xray_pick_through_surface() {
        let mut disp = StudioDisplayState::default();
        disp.click_overlapping("front", "back");
        assert_eq!(disp.last_pick_result.as_deref(), Some("front"));
        disp.set_surface_transparency_pct(100.0);
        disp.click_overlapping("front", "back");
        assert_eq!(disp.last_pick_result.as_deref(), Some("back"));
    }
}
