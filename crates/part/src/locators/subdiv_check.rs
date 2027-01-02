// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Check Model: the parts of a control cage that make a limit surface worse (#4405).

use super::{
    LocatorOptions,
    pick::amount_text,
    subdiv_check_fields::{CV_TOLERANCE, EDGE_TOLERANCE, LEAST_SIDES, LEAST_VALENCE},
};
use crate::{
    PartDocument,
    feature::{FeatureId, surfacing_feature::cage_of_feature},
    surfacing::subd::{SubdCage, canonical_edge},
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};
use std::collections::{BTreeMap, BTreeSet};

type Vec3 = [f64; 3];

/// The list has this number of faults of each check. The counts have all of them.
pub(super) const MOST_LISTED: usize = 1000;

/// One check of a control cage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CageCheck {
    StarPoints,
    Triangles,
    FacesBySides,
    OverlappingCvs,
    ShortEdges,
}

/// One part of a cage that a check found.
#[derive(Clone, Debug, PartialEq)]
pub struct CageFault {
    pub check: CageCheck,
    /// The name of the feature that has the cage.
    pub object: String,
    /// The feature that has the cage; the first one when the fault is between two cages.
    pub form: u64,
    /// The type of the part and its value, such as "Star Point with 5 edges".
    pub problem: String,
    /// The middle of the part in cm.
    pub at: Vec3,
    /// The corners of the part in cm: one for a vertex, two for an edge, and all of a face.
    pub corners: Vec<Vec3>,
    /// How the view marks the part.
    pub mark: CageMark,
}

/// The color and the shape of the mark of a fault.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CageMark {
    /// The name of the mark in the legend.
    pub name: &'static str,
    pub color: [f32; 4],
    /// The number of the sides of a ring around each corner. Without it, a line joins the corners.
    pub ring: Option<u32>,
}

/// What the checks found on all cages.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CageFaults {
    pub faults: Vec<CageFault>,
    /// The number of the faults of each check that is on.
    pub counts: BTreeMap<CageCheck, usize>,
    /// The cages that the checks could not read, each with the cause.
    pub unread: Vec<String>,
    /// The number of the cages that were checked.
    pub cages: usize,
}

/// A cage with its feature and the name of it.
pub(super) struct NamedCage {
    pub(super) form: u64,
    pub(super) name: String,
    pub(super) cage: SubdCage,
}

/// The place of a vertex, and its cage.
type PlacedCv<'a> = (Vec3, &'a NamedCage);

/// The edges of a cage, each with the number of its faces.
fn face_counts(cage: &SubdCage) -> BTreeMap<(usize, usize), usize> {
    let mut edges = BTreeMap::new();
    for face in &cage.faces {
        for (index, start) in face.iter().enumerate() {
            let end = face[(index + 1) % face.len()];
            *edges.entry(canonical_edge(*start, end)).or_insert(0) += 1;
        }
    }
    edges
}

fn middle(corners: &[Vec3]) -> Vec3 {
    let sum = corners.iter().fold([0.0; 3], |sum, at| vec3::add(sum, *at));
    sum.map(|part| part / corners.len() as f64)
}

/// The irregular vertices with the number of their edges. A regular vertex has four edges, or three
/// on a border.
fn star_points(cage: &SubdCage, least: f64) -> Vec<(usize, usize)> {
    let (mut valences, mut borders) = (BTreeMap::new(), BTreeSet::new());
    for ((a, b), faces) in face_counts(cage) {
        for end in [a, b] {
            *valences.entry(end).or_insert(0) += 1;
            if faces == 1 {
                borders.insert(end);
            }
        }
    }
    let regular = |vertex: &usize| if borders.contains(vertex) { 3 } else { 4 };
    let found = valences.into_iter();
    found
        .filter(|(vertex, edges)| *edges as f64 >= least && *edges != regular(vertex))
        .collect()
}

/// The pairs of places that are closer than `limit`. A grid with cells of this size gives the
/// neighbours, thus a large cage does not compare all its vertices.
fn close_pairs(places: &[PlacedCv<'_>], limit: f64) -> Vec<[usize; 2]> {
    let cell = |at: Vec3| at.map(|part| (part / limit).floor() as i64);
    let mut cells: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
    let mut pairs = Vec::new();
    for (index, (at, _)) in places.iter().enumerate() {
        for near in cells_around(cell(*at)) {
            let others = cells.get(&near).into_iter().flatten();
            let close = others.filter(|other| vec3::dist(places[**other].0, *at) < limit);
            pairs.extend(close.map(|other| [*other, index]));
        }
        cells.entry(cell(*at)).or_default().push(index);
    }
    pairs
}

fn cells_around([x, y, z]: [i64; 3]) -> impl Iterator<Item = [i64; 3]> {
    let steps = || -1..=1;
    steps().flat_map(move |dx| {
        steps().flat_map(move |dy| steps().map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

/// The running checks with their options.
pub(super) struct SubdivCheck<'a> {
    pub(super) options: &'a LocatorOptions,
    pub(super) units: &'a UnitsOfMeasure,
}

impl SubdivCheck<'_> {
    pub(super) fn run(&self, cages: &[NamedCage]) -> CageFaults {
        let mut found = CageFaults {
            cages: cages.len(),
            ..CageFaults::default()
        };
        for check in CageCheck::ALL {
            if check.is_on(self.options) {
                let mut faults = self.faults_of(check, cages);
                found.counts.insert(check, faults.len());
                faults.truncate(MOST_LISTED);
                found.faults.extend(faults);
            }
        }
        found
    }

    fn faults_of(&self, check: CageCheck, cages: &[NamedCage]) -> Vec<CageFault> {
        if check == CageCheck::OverlappingCvs {
            return self.overlapping(cages);
        }
        let of_cage = |named: &NamedCage| {
            let parts = match check {
                CageCheck::StarPoints => self.stars(&named.cage),
                CageCheck::ShortEdges => self.short_edges(&named.cage),
                _ => self.faces(check, &named.cage),
            };
            let owner = (named.form, named.name.as_str());
            let fault = |(problem, corners)| CageFault::new(check, owner, problem, corners);
            parts.into_iter().map(fault).collect::<Vec<_>>()
        };
        cages.iter().flat_map(of_cage).collect()
    }

    fn stars(&self, cage: &SubdCage) -> Vec<(String, Vec<Vec3>)> {
        let found = star_points(cage, LEAST_VALENCE.of(self.options)).into_iter();
        let told = found.map(|(vertex, edges)| {
            let problem = format!("Star Point with {edges} edges");
            (problem, vec![cage.vertices[vertex]])
        });
        told.collect()
    }

    fn faces(&self, check: CageCheck, cage: &SubdCage) -> Vec<(String, Vec<Vec3>)> {
        let least = LEAST_SIDES.of(self.options);
        let is_found = |face: &&Vec<usize>| match check {
            CageCheck::Triangles => face.len() == 3,
            _ => face.len() as f64 >= least,
        };
        let told = cage.faces.iter().filter(is_found).map(|face| {
            let problem = match check {
                CageCheck::Triangles => "Triangle".to_owned(),
                _ => format!("Face with {} sides", face.len()),
            };
            let corners = face.iter().map(|vertex| cage.vertices[*vertex]);
            (problem, corners.collect())
        });
        told.collect()
    }

    fn short_edges(&self, cage: &SubdCage) -> Vec<(String, Vec<Vec3>)> {
        let limit = EDGE_TOLERANCE.of(self.options);
        let edges = face_counts(cage).into_keys();
        let ends = edges.map(|(a, b)| [cage.vertices[a], cage.vertices[b]]);
        let short = ends.filter(|[a, b]| vec3::dist(*a, *b) < limit);
        let told = short.map(|[a, b]| {
            let problem = format!("Short Edge {}", self.length(vec3::dist(a, b)));
            (problem, vec![a, b])
        });
        told.collect()
    }

    /// The pairs are in one cage or in two different ones.
    fn overlapping(&self, cages: &[NamedCage]) -> Vec<CageFault> {
        let places = cages.iter().flat_map(|named| {
            let used: BTreeSet<usize> = named.cage.faces.iter().flatten().copied().collect();
            used.into_iter()
                .map(move |vertex| (named.cage.vertices[vertex], named))
        });
        let places: Vec<PlacedCv<'_>> = places.collect();
        let pairs = close_pairs(&places, CV_TOLERANCE.of(self.options)).into_iter();
        let told = pairs.map(|pair| {
            let [(a, first), (b, second)] = pair.map(|index| places[index]);
            let problem = format!("Overlapping CVs {}", self.length(vec3::dist(a, b)));
            let object = match first.form == second.form {
                true => first.name.clone(),
                false => format!("{}, {}", first.name, second.name),
            };
            let owner = (first.form, object.as_str());
            CageFault::new(CageCheck::OverlappingCvs, owner, problem, vec![a, b])
        });
        told.collect()
    }

    fn length(&self, value: f64) -> String {
        amount_text(value, Dimension::Length, self.units)
    }
}

impl CageFault {
    fn new(
        check: CageCheck,
        (form, object): (u64, &str),
        problem: String,
        corners: Vec<Vec3>,
    ) -> Self {
        Self {
            check,
            form,
            object: object.to_owned(),
            problem,
            at: middle(&corners),
            corners,
            mark: check.mark(),
        }
    }
}

impl PartDocument {
    /// The faults of the control cages of the features `forms` with the `fields` of the window.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.cage_faults(&[], &part.shown_forms()).faults.is_empty());
    /// ```
    pub fn cage_faults(&self, fields: &[(String, PanelValue)], forms: &[u64]) -> CageFaults {
        let options = LocatorOptions::shown(fields, self.parameters().units());
        self.checked_cages(&options, forms)
    }

    /// The window and a request make the same check.
    pub(super) fn checked_cages(&self, options: &LocatorOptions, forms: &[u64]) -> CageFaults {
        let units = self.parameters().units();
        let snapshot = self.to_eval_snapshot();
        let (mut cages, mut unread) = (Vec::new(), Vec::new());
        for form in forms {
            match cage_of_feature(&snapshot, FeatureId(*form)) {
                Ok((name, cage)) => cages.push(NamedCage {
                    form: *form,
                    name,
                    cage,
                }),
                Err(cause) => unread.push(cause),
            }
        }
        let found = SubdivCheck { options, units }.run(&cages);
        CageFaults { unread, ..found }
    }
}
