// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the gap between two sides, and its panel (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    deviation::{MAX, MIN, deviation_value, spans_of},
    deviation_samples::needle_samples,
    measurement::{LocatorReading, Resolved, wrong_items},
    number_field::{RADIUS, SAMPLES},
    panel::{range_fields, reset_button, section, switch},
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::{
        collect_unique_shapes,
        deviation_range::Deviation,
        gap_sections::{GapSearch, gap_sections},
        joined_faces::joined_faces,
        mesh_deviation::mesh_vertices::is_mesh,
    },
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_command_core::{PanelControlSpec, PanelSection};
use oblikovati_foundation::UnitsOfMeasure;

/// Each side is all surfaces that shared edges connect with the selected one.
pub(super) const CHAIN: &str = "Surfaces";
pub(super) const GUIDE: &str = "Guide Curve";
pub(super) const MODIFY_RANGE: &str = "Modify Range";

pub(super) fn gap_sections_of_panel(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    let numbers = [RADIUS, SAMPLES].map(|field| field.control(options, units));
    let mut flow = switches(options, [(MODIFY_RANGE, MODIFY_RANGE)]);
    if LocatorKind::GapCheck.shows(options, MODIFY_RANGE) {
        flow.extend(range_fields(options));
    }
    let chain = switches(options, [(CHAIN, CHAIN), (GUIDE, GUIDE)]);
    let mut control = switches(options, [(MIN, "Show Min Gap"), (MAX, "Show Max Gap")]);
    control.push(reset_button());
    vec![
        section("options", "Options", numbers.to_vec()),
        section("flow", "Flow Control", flow),
        section("chain", "Chain Select", chain),
        section("control", "Control Options", control),
    ]
}

/// A switch for each item with its label.
fn switches<const N: usize>(
    options: &LocatorOptions,
    items: [(&str, &str); N],
) -> Vec<PanelControlSpec> {
    let is_on = |item: &str| LocatorKind::GapCheck.shows(options, item);
    let items = items.map(|(item, label)| switch(item, label, is_on(item)));
    items.to_vec()
}

/// What the browser tells about the options of a gap check.
pub(super) fn gap_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    let mut rows = [RADIUS, SAMPLES]
        .map(|field| field.row(options, units))
        .to_vec();
    let is_shown = |item: &str| LocatorKind::GapCheck.shows(options, item);
    let hidden = [(MIN, "Show Min Gap: off"), (MAX, "Show Max Gap: off")];
    let hidden = hidden.into_iter().filter(|(item, _)| !is_shown(item));
    rows.extend(hidden.map(|(_, row)| row.to_owned()));
    if is_shown(MODIFY_RANGE) {
        let [start, end] = options.part();
        rows.push(format!("Range: {start} to {end}"));
    }
    rows
}

impl EvaluatedPart {
    pub(super) fn gap_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let (sides, guide) = match locator.anchors.as_slice() {
            [a, b] => ([a, b], None),
            [a, b, guide] => ([a, b], Some(self.locator_edge(edge_key(guide)?)?)),
            anchors => return Err(wrong_items(locator.kind, anchors)),
        };
        let is_chain = locator.kind.shows(&locator.options, CHAIN);
        let [a, b] = [(sides[0], sides[1]), (sides[1], sides[0])]
            .map(|(side, other)| self.side_faces(side, is_chain.then_some(other)));
        let search = gap_search(&locator.options, guide.as_ref());
        reading(locator, &gap_sections([&a?, &b?], &search)?)
    }

    /// The surface of a side. With the surface of the `other` side it is a chain: all surfaces that
    /// shared borders connect with it, also in other bodies, but not through the other side.
    pub(super) fn side_faces(
        &self,
        anchor: &LocatorAnchor,
        other: Option<&LocatorAnchor>,
    ) -> Result<Vec<Shape>, String> {
        let face = self.side_face(anchor)?;
        let Some(other) = other else {
            return Ok(vec![face]);
        };
        let other = self.side_face(other)?;
        let mut faces = self.faces_near(anchor)?;
        faces.retain(|it| !it.is_same(&other));
        joined_faces(&face, faces)
    }

    fn side_face(&self, anchor: &LocatorAnchor) -> Result<Shape, String> {
        match self.resolve(anchor)? {
            Resolved::Face(face) => Ok(face),
            _ => Err(format!("{anchor}: expected a surface")),
        }
    }

    /// The faces of the body of `anchor`, and of each other surface body. The triangles of a mesh
    /// are no surfaces.
    fn faces_near(&self, anchor: &LocatorAnchor) -> Result<Vec<Shape>, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let own = self.body_with_face(anchor)?;
        let mut faces = collect_unique_shapes(own, ShapeEnum::Face, ShapeEnum::Shape)?;
        let bodies = self.evaluation().ordered_bodies();
        for body in bodies.filter(|body| body.is_surface()) {
            let body = body.native_shape(scope, guid)?;
            if !body.is_same(own) && !is_mesh(body)? {
                let more = collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)?;
                faces.extend(more);
            }
        }
        Ok(faces)
    }

    /// The other surfaces that a gap depends on.
    pub(super) fn chained_sides(&self, locator: &Locator) -> Vec<Shape> {
        let is_chain =
            locator.kind == LocatorKind::GapCheck && locator.kind.shows(&locator.options, CHAIN);
        match locator.anchors.as_slice() {
            [a, b, ..] if is_chain => {
                let sides =
                    [(a, b), (b, a)].map(|(side, other)| self.side_faces(side, Some(other)));
                sides.into_iter().flatten().flatten().collect()
            }
            _ => Vec::new(),
        }
    }

    fn body_with_face(&self, anchor: &LocatorAnchor) -> Result<&Shape, String> {
        let LocatorAnchor::Face(key) = anchor else {
            return Err(format!("{anchor}: expected a surface"));
        };
        let key = crate::kernel::body_queries::decode_hex_key(&self.current_face_key(key))?;
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut bodies = self.evaluation().ordered_bodies();
        let body = bodies.find(|body| body.native_face(scope, guid, &key).is_ok());
        let body = body.ok_or("the surface is not in the model now")?;
        body.native_shape(scope, guid)
    }
}

fn edge_key(anchor: &LocatorAnchor) -> Result<&str, String> {
    match anchor {
        LocatorAnchor::Edge(key) => Ok(key),
        _ => Err(format!("{anchor}: expected a guide curve")),
    }
}

fn gap_search<'a>(options: &LocatorOptions, guide: Option<&'a Shape>) -> GapSearch<'a> {
    let has_range = LocatorKind::GapCheck.shows(options, MODIFY_RANGE);
    GapSearch {
        radius: RADIUS.of(options),
        samples: SAMPLES.of(options) as usize,
        range: if has_range {
            options.part()
        } else {
            [0.0, 1.0]
        },
        guide,
    }
}

fn reading(locator: &Locator, gaps: &[Option<Deviation>]) -> Result<LocatorReading, String> {
    let found: Vec<_> = gaps.iter().flatten().collect();
    let mut shown = limits_of(&found)?.to_vec();
    shown.retain(|(name, _)| locator.kind.shows(&locator.options, name));
    let outside = gaps.len() - found.len();
    let outside =
        (outside > 0).then(|| format!("Out of range: {outside} of {} samples", gaps.len()));
    let spans = spans_of(&shown);
    let values = shown.iter().map(|(name, it)| deviation_value(name, it));
    Ok(LocatorReading {
        values: values.collect(),
        lines: found.iter().map(|it| vec![it.at, it.foot]).collect(),
        marks: spans.iter().flat_map(|(_, ends)| *ends).collect(),
        spans,
        notes: outside.into_iter().collect(),
        samples: needle_samples(&found),
        ..LocatorReading::default()
    })
}

/// The smallest and the largest gap. The first one of equal gaps is the one with the lowest place.
fn limits_of<'a>(found: &[&'a Deviation]) -> Result<[(&'static str, &'a Deviation); 2], String> {
    let by_gap = |a: &&&Deviation, b: &&&Deviation| a.distance.total_cmp(&b.distance);
    let least = found.iter().min_by(by_gap);
    let most = found.iter().rev().max_by(by_gap);
    match (least, most) {
        (Some(least), Some(most)) => Ok([(MIN, *least), (MAX, *most)]),
        _ => Err("out of range: no gap is in the check radius".into()),
    }
}
