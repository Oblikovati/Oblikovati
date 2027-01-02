// SPDX-License-Identifier: GPL-2.0-only
//! The selection tools that take complete bodies (#4405).

use super::{
    BodyKind,
    pixel_window::{Pixel, PixelWindow, bounds},
};
use crate::runtime::{DesktopRuntime, shell_actions::body_visibility::is_picked};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        BodyInfo, LightListResult, METHOD_LIGHTING_LIST_LIGHTS, METHOD_MODEL_TREE, ModelTreeResult,
    },
};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

pub(in crate::runtime) const LIGHT: &str = "light:";
const SUBDIVISION: &str = "freeform";
/// The view lines along each side of the box around a body that look for a visible part of it.
/// A visible part that is smaller than the distance between two lines can stay unknown.
const SIGHT_STEPS: i32 = 12;

pub(super) fn body_item(body: &BodyInfo) -> String {
    format!("body/{}", body.index)
}

/// Places in the area, with the middle first, because most bodies are visible there.
fn sight_pixels([low, high]: [Pixel; 2]) -> impl Iterator<Item = Pixel> {
    let at =
        move |axis: usize, step: i32| low[axis] + (high[axis] - low[axis]) * step / SIGHT_STEPS;
    let steps = || (0..=SIGHT_STEPS).map(|step| (step + SIGHT_STEPS / 2) % (SIGHT_STEPS + 1));
    steps().flat_map(move |x| steps().map(move |y| [at(0, x), at(1, y)]))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The visible bodies of `kind`.
    pub(super) fn bodies_of(&mut self, kind: BodyKind) -> Result<Vec<BodyInfo>, String> {
        let templates = self.template_bodies();
        let is_template = |body: &BodyInfo| templates.iter().any(|it| it.key == body.key);
        let mut bodies = self.shown_bodies()?;
        bodies.retain(|body| is_template(body) == (kind == BodyKind::Templates));
        self.retain_kind(kind, &mut bodies)?;
        if self.frame.pick_tools.options.skips_locked_layers() {
            self.leave_out_locked_layers(&mut bodies);
        }
        Ok(bodies)
    }

    fn retain_kind(&mut self, kind: BodyKind, bodies: &mut Vec<BodyInfo>) -> Result<(), String> {
        match kind {
            BodyKind::Subdivision => {
                let features = self.subdivision_features()?;
                bodies.retain(|body| features.contains(&body.feature_id));
            }
            BodyKind::Layer | BodyKind::Shader => bodies.retain(|body| body.face_keys.is_some()),
            BodyKind::Chain | BodyKind::Component | BodyKind::Reference => {
                if kind == BodyKind::Reference {
                    let files = self.reference_files();
                    bodies.retain(|body| files.contains_key(&body.feature_id));
                }
                let keys = self.filtered_keys(kind, bodies)?;
                bodies.retain(|body| keys.contains(&body.key));
            }
            BodyKind::Normal | BodyKind::Seen | BodyKind::Templates | BodyKind::Set => {}
        }
        Ok(())
    }

    /// The bodies that the view shows. A hidden layer hides its bodies too.
    pub(in crate::runtime) fn shown_bodies(&mut self) -> Result<Vec<BodyInfo>, String> {
        let mut bodies = self.listed_bodies()?;
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let layers = part.map_or(&[][..], |part| part.document().collections());
        let hidden = layers.iter().filter(|layer| !layer.visible);
        let hidden: BTreeSet<_> = hidden
            .flat_map(|it| it.body_keys.iter().flatten())
            .collect();
        bodies.retain(|body| body.visible && !hidden.contains(&body.key));
        Ok(bodies)
    }

    /// Pick the shown bodies that `is_wanted` takes, and no other item.
    pub(in crate::runtime) fn pick_bodies_where(
        &mut self,
        is_wanted: impl Fn(&BodyInfo) -> bool,
    ) -> Result<(), String> {
        let bodies = self.shown_bodies()?;
        let wanted = bodies.iter().filter(|body| is_wanted(body));
        self.show_picked(wanted.map(body_item).collect());
        Ok(())
    }

    /// The features whose bodies are subdivision bodies.
    pub(super) fn subdivision_features(&mut self) -> Result<BTreeSet<u64>, String> {
        let tree: ModelTreeResult = self.read_reply(METHOD_MODEL_TREE, &EmptyObject {})?;
        let features = tree.features.unwrap_or_default().into_iter();
        let found = features.filter(|feature| feature.kind == SUBDIVISION);
        Ok(found.map(|feature| feature.id).collect())
    }

    pub(super) fn body_rows(
        &mut self,
        kind: BodyKind,
        is_wanted: impl Fn(&BodyInfo) -> bool,
    ) -> Result<Vec<String>, String> {
        let bodies = self.bodies_of(kind)?;
        let wanted = bodies.iter().filter(|body| is_wanted(body));
        Ok(wanted.map(body_item).collect())
    }

    pub(super) fn body_at(&mut self, kind: BodyKind, at: Pixel) -> Result<Vec<String>, String> {
        let Some(item) = self.filtered_item_at(at)? else {
            return Ok(Vec::new());
        };
        let hit = [item];
        let mut bodies = self.bodies_of(kind)?;
        bodies.retain(|body| is_picked(body, &hit));
        Ok(bodies.iter().map(body_item).collect())
    }

    pub(super) fn bodies_in(
        &mut self,
        kind: BodyKind,
        window: PixelWindow,
    ) -> Result<Vec<String>, String> {
        let mut found = Vec::new();
        for body in self.bodies_of(kind)? {
            let item = body_item(&body);
            let lines = self.pixel_lines(&item)?;
            let is_taken = window.takes(&lines)
                && (kind != BodyKind::Seen || self.is_seen(&body, &lines, window));
            if is_taken {
                found.push(item);
            }
        }
        Ok(found)
    }

    /// The outline of an item as the view shows it. A line that goes behind the eye stays out.
    pub(super) fn pixel_lines(&mut self, item: &str) -> Result<Vec<[Pixel; 2]>, String> {
        let outline = self.outline_of(item)?;
        let shown = outline.iter().filter_map(|[from, to]| {
            let [from, to] = [*from, *to].map(|at| self.view_pixel(at));
            Some([from?, to?])
        });
        Ok(shown.collect())
    }

    /// A view line through the box meets a face of the body before all other faces.
    fn is_seen(&mut self, body: &BodyInfo, lines: &[[Pixel; 2]], window: PixelWindow) -> bool {
        let around = bounds(lines.iter().flatten().copied());
        let Some(area) = around.and_then(|around| window.common(around)) else {
            return false;
        };
        sight_pixels(area).any(|at| {
            let hit = self.pick_surface_at(at).ok().flatten();
            hit.is_some_and(|hit| hit.body_key == body.key)
        })
    }

    /// Each visible body and each light, also the templates.
    pub(super) fn pick_all_objects(&mut self) -> Result<(), String> {
        let bodies = self.shown_bodies()?;
        let lights: LightListResult =
            self.read_reply(METHOD_LIGHTING_LIST_LIGHTS, &EmptyObject {})?;
        let lights = lights.lights.unwrap_or_default().into_iter();
        let lights = lights.map(|light| format!("{LIGHT}{}", light.index));
        let items = bodies.iter().map(body_item).chain(lights);
        self.show_picked(items.collect());
        Ok(())
    }

    /// The selection has only surface bodies.
    pub(super) fn are_surfaces_picked(&mut self) -> bool {
        let items = self.selected_model_items().to_vec();
        let bodies = self.listed_bodies().unwrap_or_default();
        items.iter().all(|item| {
            let mut own = bodies.iter().filter(|body| body_item(body) == *item);
            own.any(|body| body.kind == "surface")
        })
    }
}
