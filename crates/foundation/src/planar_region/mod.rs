// SPDX-License-Identifier: GPL-2.0-only
//! A flat region with holes and its triangles. This is the only polygon triangulator: the caps of a
//! section view and the repair of a mesh use it (#4400).

mod ear_clip;
mod orientation;
mod ring;

use crate::DomainError;

/// The area inside one outer loop and outside its holes. A loop does not repeat its first point.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanarRegion {
    outer: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
}

impl PlanarRegion {
    /// A region from loops in any direction.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarRegion;
    /// let triangle = PlanarRegion::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], Vec::new());
    /// assert_eq!(triangle.triangles().unwrap().len(), 1);
    /// ```
    pub fn new(outer: Vec<[f64; 2]>, holes: Vec<Vec<[f64; 2]>>) -> Self {
        Self { outer, holes }
    }

    /// Sort loops into regions. The material is on the left of each loop, thus a loop that goes
    /// counterclockwise is an outer loop. A hole belongs to the smallest outer loop around it, thus
    /// a body in the cavity of another body keeps its own region. The second list has the holes
    /// without an outer loop.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarRegion;
    /// let square = |r: f64| vec![[-r, -r], [r, -r], [r, r], [-r, r]];
    /// let hole = square(1.0).into_iter().rev().collect();
    /// let (regions, alone) = PlanarRegion::from_loops(vec![square(2.0), hole]);
    /// assert_eq!((regions[0].area(), regions.len(), alone.len()), (12.0, 1, 0));
    /// ```
    pub fn from_loops(loops: Vec<Vec<[f64; 2]>>) -> (Vec<Self>, Vec<Vec<[f64; 2]>>) {
        let (outer, others): (Vec<_>, Vec<_>) = loops
            .into_iter()
            .filter(|ring| ring::signed_area(ring) != 0.0)
            .partition(|ring| ring::signed_area(ring) > 0.0);
        let mut regions: Vec<Self> = outer
            .into_iter()
            .map(|outer| Self::new(outer, Vec::new()))
            .collect();
        let mut alone = Vec::new();
        for hole in others {
            assign_hole(&mut regions, &mut alone, hole);
        }
        (regions, alone)
    }

    /// The points of the outer loop, then the points of each hole. The triangles refer to these.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarRegion;
    /// let triangle = PlanarRegion::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], Vec::new());
    /// assert_eq!(triangle.points()[1], [1.0, 0.0]);
    /// ```
    pub fn points(&self) -> Vec<[f64; 2]> {
        self.loops().flatten().copied().collect()
    }

    /// The area of the outer loop minus the area of the holes.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarRegion;
    /// let triangle = PlanarRegion::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], Vec::new());
    /// assert_eq!(triangle.area(), 0.5);
    /// ```
    pub fn area(&self) -> f64 {
        let holes = self.holes.iter().map(|hole| ring::signed_area(hole).abs());
        ring::signed_area(&self.outer).abs() - holes.sum::<f64>()
    }

    /// Triangles that cover the region and leave the holes open. They turn in the direction of the
    /// outer loop and use only the points of the loops.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarRegion;
    /// let square = |r: f64| vec![[-r, -r], [r, -r], [r, r], [-r, r]];
    /// let ring = PlanarRegion::new(square(2.0), vec![square(1.0)]);
    /// assert_eq!(ring.triangles().unwrap().len(), 8);
    /// ```
    pub fn triangles(&self) -> Result<Vec<[usize; 3]>, DomainError> {
        let points = self.points();
        if let Some(bad) = points.iter().find(|p| !p.iter().all(|v| v.is_finite())) {
            return Err(refusal(&format!("point {bad:?}"), "finite coordinates"));
        }
        let (outer, holes) = self.rings();
        ring::refuse_crossings(&points, &outer, &holes)?;
        let joined = ring::bridge_holes(&points, outer, holes)?;
        let mut triangles = ear_clip::clip_ears(&points, &joined)?;
        if ring::signed_area(&self.outer) < 0.0 {
            let each = triangles.iter_mut();
            each.for_each(|triangle| triangle.swap(1, 2));
        }
        Ok(triangles)
    }

    /// The point indices of the outer loop and, in the opposite direction, of the holes.
    fn rings(&self) -> (Vec<usize>, Vec<Vec<usize>>) {
        let mut first = 0;
        let mut rings = self.loops().map(|points| {
            let start = first;
            first += points.len();
            ring::oriented(points, start)
        });
        let outer = rings.next().unwrap_or_default();
        let mut holes: Vec<_> = rings.filter(|hole| hole.len() >= 3).collect();
        holes.iter_mut().for_each(|hole| hole.reverse());
        (outer, holes)
    }

    fn loops(&self) -> impl Iterator<Item = &Vec<[f64; 2]>> {
        std::iter::once(&self.outer).chain(&self.holes)
    }
}

fn assign_hole(regions: &mut [PlanarRegion], alone: &mut Vec<Vec<[f64; 2]>>, hole: Vec<[f64; 2]>) {
    let owner = regions
        .iter_mut()
        .filter(|region| ring::encloses(&region.outer, &hole))
        .min_by(|a, b| ring::signed_area(&a.outer).total_cmp(&ring::signed_area(&b.outer)));
    match owner {
        Some(owner) => owner.holes.push(hole),
        None => alone.push(hole),
    }
}

fn refusal(found: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: format!("planar region: {found}"),
        expected: expected.into(),
    }
}
