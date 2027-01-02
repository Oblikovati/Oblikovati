// SPDX-License-Identifier: GPL-2.0-only
//! Where a sphere touches surfaces, and where they are sharper than the smallest radius (#4405).
//!
//! A head can touch a place when a sphere at it does not go through the surfaces. A hollow with less
//! than the smallest radius, and the strip that a round of this radius would take from a sharp edge,
//! are not correct.

use super::{
    Locator, LocatorAnchor, LocatorOptions, angle_between,
    measurement::LocatorReading,
    number_field::{ANGLE_LIMIT, CONTACT_RADIUS, NumberField, SPHERE_RADIUS, TRIANGLE_ANGLE},
    paint::{Color, GREEN, GREY, LocatorPaint, PaintLegend, RED},
    panel::{reset_button, section},
    surface_grid::{GridPlace, SurfaceGrid, largest_side},
    surface_set::{SurfaceFace, SurfaceSet, box_limits},
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::{
        face_samples::face_place_near,
        locator_geometry::{edge_place, nearest_place},
        mesh_triangles::distance_to_box,
    },
    tolerances::PICK_HIT_TOL_CM,
    vec3::{add, dist, scale},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_command_core::{PanelSection, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;
use std::f64::consts::PI;

type Vec3 = [f64; 3];

const FIELDS: [&NumberField; 3] = [&SPHERE_RADIUS, &CONTACT_RADIUS, &TRIANGLE_ANGLE];
/// The tracks of the sliders in cm and in radians: a head, a small round, and the usual angles.
const TRACKS: [[f64; 2]; 3] = [[1.0, 50.0], [0.01, 2.0], [PI / 3600.0, PI / 36.0]]; // tol:input-range
/// The sides of the triangles are not longer than this part of the largest side of the surfaces.
const PARTS: f64 = 24.0;
/// A side divides down to this part of the usual length where its ends are different.
const FINEST: f64 = 0.125;
/// A side that turns more than this angle can have a small hollow between its ends, thus it divides
/// down to a part of the smallest radius.
const HOLLOW_TURN: f64 = 0.15; // tol:display — about 9 degrees
const HOLLOW_PART: f64 = 0.25;
/// The places of an edge where its two faces are compared.
const STATIONS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Contact {
    Correct,
    TooSharp,
    /// The sphere cannot touch the place.
    Blocked,
}

#[derive(Clone)]
pub(super) struct ContactPlace {
    pub(super) at: Vec3,
    pub(super) normal: Vec3,
    /// The largest curvature (1/cm) toward the sphere.
    pub(super) hollow: f64,
    pub(super) contact: Contact,
}

impl GridPlace for ContactPlace {
    fn at(&self) -> Vec3 {
        self.at
    }
}

/// An edge, and how far from it a round with the smallest radius goes.
struct SharpEdge {
    edge: Shape,
    limits: [Vec3; 2],
    strip: f64,
}

pub(super) struct ContactCheck<'a> {
    set: &'a SurfaceSet,
    sharp: Vec<SharpEdge>,
    sphere: f64,
    smallest: f64,
}

impl ContactCheck<'_> {
    fn place(&self, face: &SurfaceFace, at: Vec3) -> Result<ContactPlace, String> {
        let found = face.places.place_near(at)?;
        let contact = if found.hollow * self.smallest > 1.0 || self.is_in_strip(found.at)? {
            Contact::TooSharp
        } else if self.is_blocked(found.at, found.normal)? {
            Contact::Blocked
        } else {
            Contact::Correct
        };
        Ok(ContactPlace {
            at: found.at,
            normal: found.normal,
            hollow: found.hollow,
            contact,
        })
    }

    fn is_in_strip(&self, at: Vec3) -> Result<bool, String> {
        for sharp in &self.sharp {
            let is_near = distance_to_box(at, sharp.limits) <= sharp.strip;
            if is_near && dist(nearest_place(&sharp.edge, at)?, at) <= sharp.strip {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Another place is inside the sphere that touches this one.
    pub(super) fn is_blocked(&self, at: Vec3, normal: Vec3) -> Result<bool, String> {
        let center = add(at, scale(normal, self.sphere));
        Ok(self.set.distance(center)? < self.sphere - PICK_HIT_TOL_CM)
    }
}

/// The edges where the normals of the two faces are different.
fn sharp_edges(shared: Vec<(Shape, [Shape; 2])>, smallest: f64) -> Result<Vec<SharpEdge>, String> {
    let limit = ANGLE_LIMIT.of(&LocatorOptions::default());
    let mut sharp = Vec::new();
    for (edge, faces) in shared {
        let turn = largest_turn(&edge, &faces)?;
        if turn > limit {
            sharp.push(SharpEdge::new(edge, turn, smallest)?);
        }
    }
    Ok(sharp)
}

impl SharpEdge {
    /// A round touches each side at this distance. At a fold it has no end, thus the size of the
    /// round limits it.
    fn new(edge: Shape, turn: f64, smallest: f64) -> Result<Self, String> {
        Ok(Self {
            limits: box_limits(&edge)?,
            edge,
            strip: smallest * (0.5 * turn).tan().min(PARTS),
        })
    }
}

fn largest_turn(edge: &Shape, [first, second]: &[Shape; 2]) -> Result<f64, String> {
    let mut largest = 0.0_f64;
    for station in 0..STATIONS {
        let part = (f64::from(station) + 0.5) / f64::from(STATIONS);
        let at = edge_place(edge, part)?;
        let [a, b] = [face_place_near(first, at)?, face_place_near(second, at)?];
        largest = largest.max(angle_between([a.normal, b.normal]));
    }
    Ok(largest)
}

pub(super) fn contact_sections(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    let fields = FIELDS.iter().map(|field| field.control(options, units));
    let controls = fields.chain([reset_button()]).collect();
    vec![section("options", "Options", controls)]
}

pub(super) fn add_contact_sliders(panel: &mut PropertyPanelSpec, units: &UnitsOfMeasure) {
    let tracks = FIELDS.iter().zip(TRACKS);
    let tracks = tracks.map(|(field, track)| (field.id.to_owned(), field.track(track, units)));
    panel.sliders.extend(tracks);
}

pub(super) fn contact_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    FIELDS
        .iter()
        .map(|field| field.row(options, units))
        .collect()
}

/// The colors have no values, thus the texts of the limits are the names of the results.
pub(super) fn contact_legend() -> PaintLegend {
    let names = [
        (0.5, "Smaller than the radius"),
        (1.5, "Cannot touch"),
        (2.5, "Correct"),
    ];
    PaintLegend {
        title: "Contact".into(),
        colors: vec![RED, GREY, GREEN],
        limits: names.map(|(at, name)| (at / 3.0, name.to_owned())).to_vec(),
    }
}

fn color_of(place: &ContactPlace) -> Option<Color> {
    match place.contact {
        Contact::Correct => Some(GREEN),
        Contact::TooSharp => Some(RED),
        Contact::Blocked => Some(GREY),
    }
}

impl EvaluatedPart {
    pub(super) fn contact_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let set = self.surface_set(&locator.anchors)?;
        let check = self.contact_check(&set, &locator.anchors, &locator.options)?;
        Ok(reading_of(
            &check.grids(TRIANGLE_ANGLE.of(&locator.options))?,
        ))
    }

    /// The check of the `anchors`, whose surfaces are in `set`.
    pub(super) fn contact_check<'a>(
        &self,
        set: &'a SurfaceSet,
        anchors: &[LocatorAnchor],
        options: &LocatorOptions,
    ) -> Result<ContactCheck<'a>, String> {
        if !set.meshes.is_empty() {
            return Err("The triangles of a mesh have no radius: expected a surface".into());
        }
        let smallest = CONTACT_RADIUS.of(options);
        Ok(ContactCheck {
            sharp: sharp_edges(self.edges_between_faces(anchors)?, smallest)?,
            set,
            sphere: SPHERE_RADIUS.of(options),
            smallest,
        })
    }
}

fn reading_of(grids: &[SurfaceGrid<ContactPlace>]) -> LocatorReading {
    let mut paint = LocatorPaint::default();
    for grid in grids {
        paint.add(grid, color_of, None);
    }
    let is_coarse = grids.iter().any(|grid| grid.is_coarse);
    let note = is_coarse.then(|| "The map is coarser than the angle tolerance".to_owned());
    LocatorReading {
        paint,
        notes: note.into_iter().collect(),
        ..LocatorReading::default()
    }
}

impl ContactCheck<'_> {
    /// A side divides where the normal turns more than `angle`, and where the result changes.
    pub(super) fn grids(&self, angle: f64) -> Result<Vec<SurfaceGrid<ContactPlace>>, String> {
        let limit = largest_side(self.set.triangles()) / PARTS;
        let grid = |face: &SurfaceFace| {
            let place = |at: &Vec3| self.place(face, *at);
            // The results come first, because a full map divides no more.
            let mut grid = SurfaceGrid::new(&face.triangles, place, |a, b| {
                self.can_hide_a_hollow([a, b], limit)
            })?;
            grid.divide_long_sides(place, |a, b| {
                dist(a.at, b.at) > FINEST * limit && angle_between([a.normal, b.normal]) > angle
            })?;
            Ok(grid)
        };
        self.set.faces.iter().map(grid).collect()
    }

    fn can_hide_a_hollow(&self, [a, b]: [&ContactPlace; 2], limit: f64) -> bool {
        let fine = (FINEST * limit).min(self.smallest * HOLLOW_PART);
        let length = dist(a.at, b.at);
        let is_different =
            a.contact != b.contact || angle_between([a.normal, b.normal]) > HOLLOW_TURN;
        length > limit || (length > fine && is_different)
    }
}
