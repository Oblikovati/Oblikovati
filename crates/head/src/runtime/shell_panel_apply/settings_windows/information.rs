// SPDX-License-Identifier: GPL-2.0-only
//! The Information Window: the name, the degree and the spans of the picked surfaces. Different
//! values of two surfaces show as a dash (#4405).

use super::{Changes, section, text_field};
use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::BSplineSurfaceDef,
    wire::{BodyInfo, METHOD_FEATURES_RENAME},
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

pub(super) const COMMAND: &str = "Inspect.InformationWindow";
const TITLE: &str = "Information Window";
const NAME: &str = "Name";
pub(super) const MIXED: &str = "\u{2014}";
const FIELDS: [&str; 4] = ["U Degree", "V Degree", "U Spans", "V Spans"];

/// The values of one surface: its name and then `FIELDS`.
type Values = [String; 5];

/// The number of different knots without the first one.
fn spans(knots: &[f64]) -> usize {
    let first = knots.first().copied().unwrap_or_default();
    let last = knots.last().copied().unwrap_or_default();
    let weld = (last - first).abs() * 1e-12; // tol:parametric
    knots
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > weld)
        .count()
}

fn numbers(surface: &BSplineSurfaceDef) -> [String; 4] {
    let knots = [&surface.knots_u, &surface.knots_v];
    let [u, v] = knots.map(|knots| spans(knots.as_deref().unwrap_or_default()).to_string());
    [
        surface.degree_u.to_string(),
        surface.degree_v.to_string(),
        u,
        v,
    ]
}

/// The common value of all surfaces, or the dash.
pub(super) fn common(values: &[Values], index: usize) -> String {
    let mut all = values.iter().map(|one| &one[index]);
    let first = all.next().cloned().unwrap_or_default();
    match all.all(|one| *one == first) {
        true => first,
        false => MIXED.into(),
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn picked_surfaces(&mut self) -> Result<Vec<BodyInfo>, String> {
        let mut bodies = self.picked_bodies()?;
        bodies.retain(|body| body.faces > 0);
        match bodies.is_empty() {
            true => Err(format!("{TITLE}: select a surface first")),
            false => Ok(bodies),
        }
    }

    fn surface_values(&mut self, body: &BodyInfo) -> Result<Values, String> {
        let face = body.face_keys.iter().flatten().next().cloned();
        let face = face.ok_or_else(|| format!("{}: expected a face", body.key))?;
        let read = self.read_face(body, &face)?;
        let surface = read.surface.b_spline;
        let surface = surface.ok_or_else(|| format!("{face}: expected a B-spline surface"))?;
        let [du, dv, su, sv] = numbers(&surface);
        Ok([self.feature_name(body.feature_id), du, dv, su, sv])
    }

    fn feature_name(&self, id: u64) -> String {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let features = part.map_or(&[][..], |part| part.document().features().features());
        let feature = features.iter().find(|feature| feature.id().0 == id);
        feature.map_or_else(String::new, |feature| feature.name().to_owned())
    }

    /// A body with more than one face shows the values of its first face, and the title of the
    /// section tells the number of the faces.
    pub(super) fn information_panel(&mut self) -> Result<PropertyPanelSpec, String> {
        let bodies = self.picked_surfaces()?;
        let values = bodies.iter().map(|body| self.surface_values(body));
        let values = values.collect::<Result<Vec<_>, _>>()?;
        let faces: i64 = bodies.iter().map(|body| body.faces).sum();
        let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
        let name = text_field(NAME, &common(&values, 0));
        let fields = FIELDS.iter().enumerate();
        let fields = fields.map(|(index, label)| text_field(label, &common(&values, index + 1)));
        let object = format!("Objects: {}, Faces: {faces}", bodies.len());
        panel.sections = vec![
            section(&object, vec![name]),
            section("First Face", fields.collect()),
        ];
        panel.set_enabled(NAME, bodies.len() == 1);
        FIELDS
            .iter()
            .for_each(|field| panel.set_enabled(field, false));
        Ok(panel)
    }

    /// Only the name can change here. Rebuild Surface changes the degree and the spans.
    pub(super) fn store_information(&mut self, changes: &Changes) -> Result<(), String> {
        let Some(PanelValue::Text(name)) = changes.get(NAME) else {
            return Ok(());
        };
        let bodies = self.picked_surfaces()?;
        let [body] = bodies.as_slice() else {
            return Err(format!(
                "{NAME}: expected one surface, got {}",
                bodies.len()
            ));
        };
        let args = json!({ "id": body.feature_id, "name": name });
        self.run_request(&WireRequest::new(METHOD_FEATURES_RENAME, &args)?)
    }
}
