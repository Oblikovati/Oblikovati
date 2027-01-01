// SPDX-License-Identifier: GPL-2.0-only
//! The triangles of exported bodies: is the mesh closed, and what are its slices (#4405).

use std::collections::BTreeMap;

mod contour_file;

/// Two corners nearer than this distance (mm) are one corner, also on different surfaces.
const STITCH_MM: f64 = 0.01;
/// A binary STL file has 84 bytes before its triangles.
const STL_HEADER: usize = 84;
/// Each triangle has a normal, three corners and two spare bytes.
const STL_RECORD: usize = 50;

/// Closed outlines at one height. Seen from +Z, an outer one runs to the left and a hole to the
/// right.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Slice {
    pub(crate) height_mm: f64,
    pub(crate) contours: Vec<Vec<[f64; 2]>>,
}

/// The stitched triangles of one or more bodies, in mm.
/// Example: `ExportedMesh::from_binary_stl(&bytes)?.open_edge_count()`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExportedMesh {
    corners: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
}

/// Finds the corner that is at a place already. The cells are as large as the stitch distance,
/// thus only the 27 cells around a place can have that corner.
#[derive(Default)]
struct Stitcher {
    cells: BTreeMap<[i64; 3], Vec<usize>>,
    corners: Vec<[f64; 3]>,
}

impl Stitcher {
    fn corner(&mut self, at: [f64; 3]) -> usize {
        let cell = at.map(|value| (value / STITCH_MM).floor() as i64);
        if let Some(known) = self.near(cell, at) {
            return known;
        }
        self.corners.push(at);
        let index = self.corners.len() - 1;
        self.cells.entry(cell).or_default().push(index);
        index
    }

    fn near(&self, [x, y, z]: [i64; 3], at: [f64; 3]) -> Option<usize> {
        let steps = (0..27).map(|n| [x + n % 3 - 1, y + n / 3 % 3 - 1, z + n / 9 - 1]);
        let known = steps.filter_map(|cell| self.cells.get(&cell)).flatten();
        let gap = |index: &usize| {
            let corner = self.corners[*index];
            (0..3)
                .map(|axis| (corner[axis] - at[axis]).powi(2))
                .sum::<f64>()
        };
        let near = known.filter(|index| gap(index) <= STITCH_MM * STITCH_MM);
        near.min_by(|a, b| gap(a).total_cmp(&gap(b))).copied()
    }
}

fn corner_of_record(record: &[u8], corner: usize) -> [f64; 3] {
    let start = 12 * (corner + 1);
    std::array::from_fn(|axis| {
        let at = start + 4 * axis;
        let bytes = [record[at], record[at + 1], record[at + 2], record[at + 3]];
        f64::from(f32::from_le_bytes(bytes))
    })
}

fn sides([a, b, c]: [usize; 3]) -> [[usize; 2]; 3] {
    [[a, b], [b, c], [c, a]]
}

/// The stitch can make a narrow triangle a line.
fn is_area([a, b, c]: &[usize; 3]) -> bool {
    a != b && b != c && c != a
}

/// Take the contour from the side `first` out of `next`; `None` when it does not close.
fn take_contour(
    next: &mut BTreeMap<[usize; 2], [usize; 2]>,
    first: [usize; 2],
) -> Option<Vec<[usize; 2]>> {
    let (mut side, mut contour) = (first, Vec::new());
    while let Some(following) = next.remove(&side) {
        contour.push(side);
        side = following;
    }
    (side == first).then_some(contour)
}

impl ExportedMesh {
    /// Read the triangles of a binary STL file, and stitch their corners.
    /// Example: `ExportedMesh::from_binary_stl(&bytes)?.open_edge_count()`.
    pub(crate) fn from_binary_stl(bytes: &[u8]) -> Result<Self, String> {
        let body = bytes.get(STL_HEADER..).unwrap_or_default();
        let records = body.chunks_exact(STL_RECORD);
        if records.len() == 0 || !records.remainder().is_empty() {
            return Err(format!(
                "mesh of {} bytes: expected a binary STL file with triangles",
                bytes.len()
            ));
        }
        let mut stitcher = Stitcher::default();
        let corners = records.map(|record| [0, 1, 2].map(|it| corner_of_record(record, it)));
        let triangles = corners.map(|corners| corners.map(|at| stitcher.corner(at)));
        let triangles = triangles.filter(is_area).collect();
        let mut mesh = Self {
            corners: stitcher.corners,
            triangles,
        };
        mesh.turn_outwards();
        Ok(mesh)
    }

    /// The volume of a closed mesh is negative when its triangles look to the inside.
    fn turn_outwards(&mut self) {
        let volume = |triangle: &[usize; 3]| {
            let [a, b, c] = triangle.map(|corner| self.corners[corner]);
            a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0])
        };
        if self.triangles.iter().map(volume).sum::<f64>() < 0.0 {
            self.triangles.iter_mut().for_each(|it| it.swap(1, 2));
        }
    }

    /// The number of sides that do not have exactly two triangles. A closed mesh has none.
    /// Example: `let is_closed = mesh.open_edge_count() == 0;`.
    pub(crate) fn open_edge_count(&self) -> usize {
        let mut uses = BTreeMap::<[usize; 2], usize>::new();
        for [a, b] in self.triangles.iter().copied().flat_map(sides) {
            *uses.entry([a.min(b), a.max(b)]).or_default() += 1;
        }
        uses.values().filter(|count| **count != 2).count()
    }

    /// Cut the mesh in the middle of each layer. The last layer stays away when it is thinner
    /// than half of `thickness_mm`.
    /// Example: a box of 10 mm has 20 slices of 0.5 mm.
    pub(crate) fn slices(&self, thickness_mm: f64) -> Result<Vec<Slice>, String> {
        if self.open_edge_count() > 0 {
            return Err("slices: expected a closed shell".into());
        }
        let heights = self.corners.iter().map(|corner| corner[2]);
        let lowest = heights.clone().fold(f64::INFINITY, f64::min);
        let highest = heights.fold(f64::NEG_INFINITY, f64::max);
        let layers = ((highest - lowest) / thickness_mm + 0.5).floor() as usize;
        let middles = (0..layers).map(|layer| lowest + (layer as f64 + 0.5) * thickness_mm);
        let inside = middles.filter(|height| *height < highest);
        inside.map(|height| self.slice_at(height)).collect()
    }

    fn slice_at(&self, height_mm: f64) -> Result<Slice, String> {
        let crossings = self.triangles.iter();
        let crossings = crossings.filter_map(|it| self.crossing(*it, height_mm));
        let mut next: BTreeMap<_, _> = crossings.collect();
        let mut contours = Vec::new();
        while let Some((&first, _)) = next.first_key_value() {
            let contour = take_contour(&mut next, first)
                .ok_or_else(|| format!("slice at {height_mm} mm: expected a closed contour"))?;
            let points = contour.into_iter();
            contours.push(points.map(|side| self.point_on(side, height_mm)).collect());
        }
        Ok(Slice {
            height_mm,
            contours,
        })
    }

    /// The sides where a triangle goes down and up through the height. From the first one to the
    /// second one, the material is on the left. A corner at the height counts as above, thus a
    /// corner never gives a gap.
    fn crossing(&self, triangle: [usize; 3], height: f64) -> Option<([usize; 2], [usize; 2])> {
        let is_above = |corner: usize| self.corners[corner][2] >= height;
        let all = sides(triangle);
        let down = all.iter().find(|[a, b]| is_above(*a) && !is_above(*b))?;
        let up = all.iter().find(|[a, b]| !is_above(*a) && is_above(*b))?;
        let key = |[a, b]: &[usize; 2]| [*a.min(b), *a.max(b)];
        Some((key(down), key(up)))
    }

    fn point_on(&self, side: [usize; 2], height: f64) -> [f64; 2] {
        let [a, b] = side.map(|corner| self.corners[corner]);
        let part = (height - a[2]) / (b[2] - a[2]);
        [0, 1].map(|axis| a[axis] + part * (b[axis] - a[axis]))
    }
}

#[cfg(test)]
#[path = "exported_mesh_tests.rs"]
mod tests;
