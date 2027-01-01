// SPDX-License-Identifier: GPL-2.0-only
//! Show Name: the name of a construction object in the view. The document keeps the switch as an
//! attribute of the work feature, thus Undo and the file include it (#4405).

use crate::runtime::{
    DesktopRuntime, body_flags::BodyAttribute, shell_actions::requests::WireRequest,
};
use oblikovati_api::{
    types::VariantValue,
    wire::{
        ListWorkAxesResult, ListWorkPlanesResult, ListWorkPointsResult, METHOD_FEATURES_RENAME,
        METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_LIST, METHOD_WORK_POINTS_LIST,
    },
};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

const ATTRIBUTE: BodyAttribute = ["oblikovati.display", "showName"];
const COLOR: [f32; 4] = [0.95, 0.85, 0.35, 1.0];
/// From the place of the object to its name, in pixels.
const OFFSET: [i32; 2] = [10, -18];

/// The names in the view, each with the place of its object in cm.
#[derive(Debug, Default)]
pub(in crate::runtime) struct ShownNames(Vec<(String, [f64; 3])>);

/// How a tool names what it makes.
pub(in crate::runtime::direct_body_tools) struct Naming<'a> {
    /// The text before the number; `None` keeps the name of the work feature.
    pub(in crate::runtime::direct_body_tools) prefix: Option<&'a str>,
    pub(in crate::runtime::direct_body_tools) is_shown: bool,
}

#[derive(Deserialize)]
struct Created {
    #[serde(rename = "ref")]
    reference: String,
    name: String,
}

/// The number of the feature in a reference such as `plane/4`.
fn feature_number(reference: &str) -> Option<u64> {
    reference.rsplit_once('/')?.1.parse().ok()
}

/// The first number after all numbers that have the prefix, thus no name comes back.
fn next_name<'a>(prefix: &str, names: impl Iterator<Item = &'a str>) -> String {
    let numbers = names.filter_map(|name| name.strip_prefix(prefix)?.parse::<u64>().ok());
    format!("{prefix}{}", numbers.max().unwrap_or(0) + 1)
}

fn place(values: Option<Vec<f64>>) -> Option<[f64; 3]> {
    values?.try_into().ok()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make a work feature as one undo step. The reply is its name.
    pub(in crate::runtime::direct_body_tools) fn create_named(
        &mut self,
        label: &str,
        create: &WireRequest,
        naming: &Naming,
    ) -> Result<String, String> {
        let name = naming.prefix.map(|prefix| self.free_name(prefix));
        let mut made = String::new();
        self.in_one_step(label, |rt| {
            let created = rt.created(label, create)?;
            if naming.is_shown {
                let on = Some(VariantValue::Boolean(true));
                rt.write_body_attribute(ATTRIBUTE, &created.reference, on)?;
            }
            made = rt.rename_created(created, name)?;
            Ok(())
        })?;
        self.sync_display_from_workspace()?;
        Ok(made)
    }

    fn created(&mut self, label: &str, create: &WireRequest) -> Result<Created, String> {
        let reply = self.request_reply(create)?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{label} reply: expected a reference: {cause}"))
    }

    fn rename_created(&mut self, made: Created, name: Option<String>) -> Result<String, String> {
        let Some(name) = name else {
            return Ok(made.name);
        };
        let id = feature_number(&made.reference);
        let id = id.ok_or_else(|| format!("{}: expected a work feature", made.reference))?;
        let args = json!({ "id": id, "name": name });
        self.request_reply(&WireRequest::new(METHOD_FEATURES_RENAME, &args)?)?;
        Ok(name)
    }

    fn free_name(&self, prefix: &str) -> String {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let features = part.map(|part| part.document().features().features());
        let features = features.into_iter().flatten();
        next_name(prefix, features.map(|feature| feature.name()))
    }

    /// Read the names again after a change of the document.
    pub(in crate::runtime) fn refresh_shown_names(&mut self) {
        match self.read_shown_names() {
            Ok(names) => self.frame.shown_names = ShownNames(names),
            Err(reason) => self.status_message = reason,
        }
    }

    /// A deleted object and a hidden object have no name in the view.
    fn read_shown_names(&mut self) -> Result<Vec<(String, [f64; 3])>, String> {
        let marked = self.body_attributes(ATTRIBUTE)?;
        if marked.is_empty() {
            return Ok(Vec::new());
        }
        let places = self.places_of_work_features()?;
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or("Show Name: expected an open part")?;
        let features = part.document().features().features().iter();
        let visible: BTreeMap<u64, &str> = features
            .filter(|feature| feature.is_visible())
            .map(|feature| (feature.id().0, feature.name()))
            .collect();
        let shown = marked.keys().filter_map(|reference| {
            let name = visible.get(&feature_number(reference)?)?;
            Some(((*name).to_owned(), *places.get(reference)?))
        });
        Ok(shown.collect())
    }

    fn places_of_work_features(&mut self) -> Result<BTreeMap<String, [f64; 3]>, String> {
        let none = json!({});
        let planes: ListWorkPlanesResult = self.read_reply(METHOD_WORK_PLANES_LIST, &none)?;
        let axes: ListWorkAxesResult = self.read_reply(METHOD_WORK_AXES_LIST, &none)?;
        let points: ListWorkPointsResult = self.read_reply(METHOD_WORK_POINTS_LIST, &none)?;
        let planes = planes.planes.into_iter().flatten();
        let axes = axes.axes.into_iter().flatten();
        let points = points.points.into_iter().flatten();
        let places = planes
            .map(|it| (it.ref_, it.origin))
            .chain(axes.map(|it| (it.ref_, it.origin)))
            .chain(points.map(|it| (it.ref_, it.position)));
        Ok(places
            .filter_map(|(key, at)| Some((key, place(at)?)))
            .collect())
    }

    pub(in crate::runtime) fn draw_shown_names(&self, commands: &mut GuiCommandState) {
        for (name, at) in &self.frame.shown_names.0 {
            if let Some([x, y]) = self.badge_pixel(*at) {
                let pixel = [x + OFFSET[0], y + OFFSET[1]];
                let label = (vec![pixel], COLOR, name.clone());
                commands.backed_labels.push(label);
            }
        }
    }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
