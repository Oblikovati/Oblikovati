// SPDX-License-Identifier: GPL-2.0-only
//! The request for the places that a sphere can touch (#4405).

use super::{bodies::keyed_bodies, contact_targets::contact_anchors, fields::RequestFields};
use crate::{
    PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    locators::{
        LocatorAnchor, LocatorOptions,
        contact_analysis::{Contact, ContactCheck, ContactPlace},
        number_field::{CONTACT_RADIUS, SPHERE_RADIUS, TRIANGLE_ANGLE},
        surface_grid::SurfaceGrid,
    },
    vec3::{cross, norm, sub},
};
use oblikovati_api::wire::{
    self, ContactAnalysisArgs, ContactAnalysisResult, ContactSample, METHOD_ANALYSIS_CONTACT,
};
use oblikovati_foundation::DomainError;

type Grids = [SurfaceGrid<ContactPlace>];

pub(super) fn analyse_contact(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ContactAnalysisArgs = decode_json(METHOD_ANALYSIS_CONTACT, json)?;
    let options = contact_options(doc, &args)?;
    let evaluated = eval.evaluate(doc)?;
    let anchors = contact_anchors(
        &keyed_bodies(&evaluated)?,
        &evaluated,
        args.targets.as_deref().unwrap_or_default(),
    )?;
    let found = evaluated.contact_result(&anchors, &options, args.include_samples);
    encode_json(&found.map_err(|cause| wire_err(METHOD_ANALYSIS_CONTACT, cause))?)
}

fn contact_options(
    doc: &PartDocument,
    args: &ContactAnalysisArgs,
) -> Result<LocatorOptions, DomainError> {
    let mut fields = RequestFields::new(doc);
    fields.measure(&SPHERE_RADIUS, ("sphereRadius", &args.sphere_radius))?;
    fields.measure(&CONTACT_RADIUS, ("radius", &args.radius))?;
    fields.measure(&TRIANGLE_ANGLE, ("angleTolerance", &args.angle_tolerance))?;
    fields.options()
}

impl EvaluatedPart {
    fn contact_result(
        &self,
        anchors: &[LocatorAnchor],
        options: &LocatorOptions,
        has_samples: bool,
    ) -> Result<ContactAnalysisResult, String> {
        let set = self.surface_set(anchors)?;
        let check = self.contact_check(&set, anchors, options)?;
        let grids = check.grids(TRIANGLE_ANGLE.of(options))?;
        let [compliant, sharp, blocked] = areas(&grids);
        Ok(ContactAnalysisResult {
            compliant_area: compliant,
            non_compliant_area: sharp,
            unreachable_area: blocked,
            worst: worst_place(&check, &grids)?.map(Box::new),
            samples: has_samples.then(|| samples(&grids)),
        })
    }
}

fn state_of(contact: Contact) -> (usize, &'static str) {
    match contact {
        Contact::Correct => (0, "compliant"),
        Contact::TooSharp => (1, "nonCompliant"),
        Contact::Blocked => (2, "unreachable"),
    }
}

/// The area of each state. Each corner has one third of its triangle.
fn areas(grids: &Grids) -> [f64; 3] {
    let mut areas = [0.0; 3];
    for grid in grids {
        for triangle in &grid.triangles {
            let corners = triangle.map(|index| &grid.places[index]);
            let [a, b, c] = corners.map(|place| place.at);
            let part = norm(cross(sub(b, a), sub(c, a))) / 6.0;
            corners
                .iter()
                .for_each(|place| areas[state_of(place.contact).0] += part);
        }
    }
    areas
}

/// The hollow with the smallest radius that the sphere can touch. The search starts at the smallest
/// radius, thus it examines few places.
fn worst_place(
    check: &ContactCheck<'_>,
    grids: &Grids,
) -> Result<Option<wire::ContactPlace>, String> {
    let places = grids.iter().flat_map(|grid| &grid.places);
    let mut hollows: Vec<&ContactPlace> = places.filter(|place| place.hollow > 0.0).collect();
    hollows.sort_by(|a, b| b.hollow.total_cmp(&a.hollow));
    for place in hollows {
        if !check.is_blocked(place.at, place.normal)? {
            return Ok(Some(wire::ContactPlace {
                at: place.at,
                radius: 1.0 / place.hollow,
            }));
        }
    }
    Ok(None)
}

fn samples(grids: &Grids) -> Vec<ContactSample> {
    let places = grids.iter().flat_map(|grid| &grid.places);
    let sample = |place: &ContactPlace| ContactSample {
        at: place.at,
        state: state_of(place.contact).1.into(),
    };
    places.map(sample).collect()
}
