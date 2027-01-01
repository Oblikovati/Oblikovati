// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that the filters of the panel let through: types of objects, references, and names
//! with wildcards (#4405).

use super::{
    BodyKind,
    bodies::body_item,
    options::{
        CONSTRUCTION, CURVES, MESHES, ON_SURFACE, OTHERS, PickOptions, SECTIONS, SHELLS, SURFACES,
    },
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        BodyInfo, FeatureDetailResult, FeatureRefArgs, METHOD_FEATURES_GET, METHOD_MODEL_TREE,
        ModelTreeResult, SurfaceReport,
    },
};
use oblikovati_command_core::ModelItem;
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const CURVE_ON_SURFACE: &str = "CurveOnSurface";
pub(super) const VISUAL_CURVE: &str = "VisualCurveOnSurface";
const CONTOUR: &str = "Contour";
const VISUAL_USAGE: &str = "visual";
/// The model tree has one kind for all surface features.
const SURFACING: &str = "surfacing";
const MESH: &str = "mesh";

/// The kind of the feature of each body.
pub(super) type FeatureKinds = BTreeMap<u64, String>;

/// The kind of a surface feature that makes curves, from its report.
fn curve_kind(report: &SurfaceReport) -> Option<&'static str> {
    let on_surface = report.curve_on_surface.as_deref().map(|curve| {
        let is_visual = curve.usage == VISUAL_USAGE;
        if is_visual {
            VISUAL_CURVE
        } else {
            CURVE_ON_SURFACE
        }
    });
    on_surface.or_else(|| report.sections.as_ref().map(|_| CONTOUR))
}

/// The switch of the panel for `body`, which the feature `made` made.
fn switch_of(body: &BodyInfo, made: &str) -> &'static str {
    if made.to_lowercase().contains(MESH) {
        return MESHES;
    }
    match (body.kind.as_str(), body.face_keys.as_deref()) {
        (_, None) if made == CONTOUR => SECTIONS,
        (_, None) => CURVES,
        ("surface", Some([_])) => SURFACES,
        ("surface", Some(_)) => SHELLS,
        _ => OTHERS,
    }
}

/// The mask of a chain has only three switches, and a shell is a surface for it.
fn chain_switch(body: &BodyInfo, made: &str) -> Option<&'static str> {
    match switch_of(body, made) {
        CURVES if [CURVE_ON_SURFACE, VISUAL_CURVE].contains(&made) => Some(ON_SURFACE),
        CURVES | SECTIONS => Some(CURVES),
        SURFACES | SHELLS => Some(SURFACES),
        _ => None,
    }
}

/// `name` has the form of `pattern`: `*` is any text, and `?` is one character. Upper and lower
/// case are the same.
pub(super) fn matches_name(pattern: &str, name: &str) -> bool {
    let letters = |text: &str| text.to_lowercase().chars().collect::<Vec<char>>();
    let [pattern, name] = [pattern, name].map(letters);
    let mut open = vec![false; pattern.len() + 1];
    open[0] = true;
    skip_stars(&pattern, &mut open);
    for letter in name {
        open = after_letter(&pattern, &open, letter);
    }
    open.last() == Some(&true)
}

/// The places in the pattern that the text until now can have. A star can also be no text.
fn skip_stars(pattern: &[char], open: &mut [bool]) {
    for (at, wanted) in pattern.iter().enumerate() {
        open[at + 1] |= open[at] && *wanted == '*';
    }
}

fn after_letter(pattern: &[char], open: &[bool], letter: char) -> Vec<bool> {
    let mut next = vec![false; open.len()];
    for (at, wanted) in pattern.iter().enumerate().filter(|(at, _)| open[*at]) {
        next[at] |= *wanted == '*';
        next[at + 1] |= *wanted == '?' || *wanted == letter;
    }
    skip_stars(pattern, &mut next);
    next
}

/// The panel of Pick Reference has no switch for a solid. A solid is a closed shell.
fn reference_switch(body: &BodyInfo, made: &str) -> &'static str {
    match switch_of(body, made) {
        OTHERS => SHELLS,
        SECTIONS => CURVES,
        switch => switch,
    }
}

/// What the list "Surface Types" tells about a surface.
fn is_wanted_surface(types: &str, is_multi_span: bool, is_trimmed: bool) -> bool {
    match types {
        "Multi Span" => is_multi_span,
        "Single Span" => !is_multi_span,
        "Trimmed" => is_trimmed,
        _ => true,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn feature_kinds(&mut self) -> Result<FeatureKinds, String> {
        let tree: ModelTreeResult = self.read_reply(METHOD_MODEL_TREE, &EmptyObject {})?;
        let features = tree.features.unwrap_or_default().into_iter();
        let mut kinds: FeatureKinds = features.map(|it| (it.id, it.kind)).collect();
        let bodies = self.shown_bodies()?.into_iter();
        for id in bodies
            .filter(|it| it.face_keys.is_none())
            .map(|it| it.feature_id)
        {
            if kinds.get(&id).is_some_and(|kind| kind == SURFACING)
                && let Some(kind) = self.read_curve_kind(id)?
            {
                kinds.insert(id, kind.into());
            }
        }
        Ok(kinds)
    }

    fn read_curve_kind(&mut self, id: u64) -> Result<Option<&'static str>, String> {
        let args = FeatureRefArgs { id };
        let read: FeatureDetailResult = self.read_reply(METHOD_FEATURES_GET, &args)?;
        let report = read.feature.outputs.and_then(|made| made.surface_report);
        Ok(report.as_deref().and_then(curve_kind))
    }

    /// The keys of the `bodies` that a tool with a filter in its panel can take.
    pub(super) fn filtered_keys(
        &mut self,
        kind: BodyKind,
        bodies: &[BodyInfo],
    ) -> Result<BTreeSet<String>, String> {
        let kinds = self.feature_kinds()?;
        let options = self.frame.pick_tools.options.clone();
        let mut keys = BTreeSet::new();
        for body in bodies {
            let made = kinds.get(&body.feature_id).map_or("", String::as_str);
            let is_on = |name| options.is_on(name);
            let is_wanted = match kind {
                BodyKind::Chain => chain_switch(body, made).is_some_and(is_on),
                BodyKind::Reference => is_on(reference_switch(body, made)),
                _ => self.is_wanted_component(&options, body, made)?,
            };
            keys.extend(is_wanted.then(|| body.key.clone()));
        }
        Ok(keys)
    }

    fn is_wanted_component(
        &mut self,
        options: &PickOptions,
        body: &BodyInfo,
        made: &str,
    ) -> Result<bool, String> {
        let switch = switch_of(body, made);
        let types = options.surface_types();
        if !options.is_on(switch) || switch != SURFACES || types == "All" {
            return Ok(options.is_on(switch));
        }
        let face = body.face_keys.iter().flatten().next();
        let Some(face) = face else {
            return Ok(false);
        };
        let [is_multi_span, is_trimmed] = self.face_type(body, face)?;
        Ok(is_wanted_surface(&types, is_multi_span, is_trimmed))
    }

    /// A work feature or an origin item at the pixel, when the panel lets it through.
    pub(super) fn construction_at(&mut self, at: [i32; 2]) -> Result<Vec<String>, String> {
        if !self.frame.pick_tools.options.is_on(CONSTRUCTION) {
            return Ok(Vec::new());
        }
        let item = self.filtered_item_at(at)?;
        let item = item.filter(|item| ModelItem::of(item).datum_kind().is_some());
        Ok(item.into_iter().collect())
    }

    /// Pick the objects with the typed name; `false` when the field is empty.
    pub(super) fn pick_by_name(&mut self) -> Result<bool, String> {
        let options = self.frame.pick_tools.options.clone();
        let Some(pattern) = options.name() else {
            return Ok(false);
        };
        let has_name = |body: &BodyInfo| {
            let names = [&body.name, &body.feature_name];
            names.into_iter().any(|name| matches_name(pattern, name))
        };
        let bodies = self.bodies_of(BodyKind::Normal)?;
        let named = bodies.iter().filter(|body| has_name(body));
        let named: Vec<_> = named.map(body_item).collect();
        if named.is_empty() {
            return Err(format!("No object has the name {pattern:?}"));
        }
        let hit = self.with_companions(named)?;
        self.change_picks(hit, options.left_button());
        Ok(true)
    }
}

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;
