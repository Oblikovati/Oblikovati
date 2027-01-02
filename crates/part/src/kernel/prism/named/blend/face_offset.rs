// SPDX-License-Identifier: GPL-2.0-only
//! Move flat faces of a solid; the faces next to them grow or shrink to meet them (#4428).
use super::thicken_offset_chain::{collect_shapes, planar_outward_normal};
use martensite_tkbo::bop_algo::BOPAlgoArgumentAnalyzer;
use martensite_tkbrep::{
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::message::ProgressRange;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::geom_abs::JoinType;
use martensite_tkoffset::brep_offset::{BRepOffsetError, BRepOffsetMakeOffset, MakeOffsetOptions};
use martensite_tktopalgo::brep_check::BRepCheckAnalyzer;
use std::collections::{BTreeMap, BTreeSet};

/// The moved solid, and the new shape of each entry of `tracked`.
type Moved = (Shape, Vec<Shape>);

/// Move `faces` of `solid` by `translation`. A flat face has no other place after a move along
/// itself, thus only the part of the vector along its normal counts.
pub(super) fn move_flat_faces(
    solid: &Shape,
    tracked: &[Shape],
    faces: &[Shape],
    translation: [f64; 3],
) -> Result<Moved, String> {
    let own = collect_shapes(solid, ShapeEnum::Face)?;
    let offsets = faces
        .iter()
        .map(|s| face_normal_offset(&own, s, translation))
        .collect::<Result<Vec<_>, _>>()?;
    if offsets.iter().all(|(_, along)| *along == 0.0) {
        return Ok((solid.clone(), tracked.to_vec()));
    }
    offset_faces(solid, tracked, &offsets)
}

/// Push or pull `faces` of `solid` along each face's outward normal by `offset`.
pub(super) fn size_faces(
    solid: &Shape,
    tracked: &[Shape],
    faces: &[Shape],
    offset: f64,
) -> Result<Moved, String> {
    if offset == 0.0 {
        return Ok((solid.clone(), tracked.to_vec()));
    }
    let own = collect_shapes(solid, ShapeEnum::Face)?;
    let offsets = faces
        .iter()
        .map(|s| own_face(&own, s).map(|f| (f, offset)))
        .collect::<Result<Vec<_>, _>>()?;
    offset_faces(solid, tracked, &offsets)
}

fn own_face<'a>(own: &'a [Shape], selected: &Shape) -> Result<&'a Shape, String> {
    own.iter()
        .find(|face| face.is_same(selected))
        .ok_or_else(|| "size of faces: expected faces that the solid has now".to_string())
}

fn face_normal_offset<'a>(
    own: &'a [Shape],
    selected: &Shape,
    translation: [f64; 3],
) -> Result<(&'a Shape, f64), String> {
    let face = own
        .iter()
        .find(|face| face.is_same(selected))
        .ok_or("move of faces: expected faces that the solid has now")?;
    let normal = planar_outward_normal(face)?.ok_or(
        "move of a curved face: expected flat faces; the kernel offsets a curved face and \
         does not translate it",
    )?;
    Ok((
        face,
        normal.iter().zip(translation).map(|(n, t)| n * t).sum(),
    ))
}

fn offset_faces(
    solid: &Shape,
    tracked: &[Shape],
    offsets: &[(&Shape, f64)],
) -> Result<Moved, String> {
    let mut maker = run_offset(solid, offsets)?;
    let moved = maker.shape().clone();
    if moved.is_null() {
        return Err(refusal("no solid is left"));
    }
    require_valid(&moved)?;
    let images = Images::new(&mut maker, solid, &moved)?;
    let tracked = tracked.iter().map(|old| images.of(old));
    let tracked = tracked.collect::<Result<Vec<_>, _>>()?;
    Ok((moved, tracked))
}

fn init_offset_maker(solid: &Shape) -> BRepOffsetMakeOffset {
    let mut maker = BRepOffsetMakeOffset::new();
    let options = MakeOffsetOptions {
        intersection: true,
        join: JoinType::Intersection,
        ..Default::default()
    };
    maker.initialize(
        solid,
        0.0,
        crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        options,
    );
    maker
}

fn run_offset(solid: &Shape, offsets: &[(&Shape, f64)]) -> Result<BRepOffsetMakeOffset, String> {
    let text = |cause: martensite_tkernel::standard::Failure| cause.to_string();
    let mut maker = init_offset_maker(solid);
    for (face, along) in offsets {
        maker.set_offset_on_face(&topods::face(face).map_err(text)?, *along);
    }
    maker
        .make_offset_shape(&ProgressRange::default())
        .map_err(text)?;
    match maker.error() {
        BRepOffsetError::NoError if maker.is_done() => Ok(maker),
        error => Err(refusal(&format!("{error:?}"))),
    }
}

fn refusal(cause: &str) -> String {
    format!(
        "move of faces: expected a distance at which each face, edge, and vertex of the solid \
         stays ({cause})"
    )
}

/// A face that moves past another one gives a closed shell that goes through itself, and the
/// topology check alone does not see that.
fn require_valid(moved: &Shape) -> Result<(), String> {
    let check = BRepCheckAnalyzer::new(moved, true, false, false);
    let is_valid = check.and_then(|check| check.is_valid());
    if !is_valid.map_err(|cause| cause.to_string())? {
        return Err(refusal("the result is not a valid solid"));
    }
    let mut analyzer = BOPAlgoArgumentAnalyzer::new();
    analyzer.set_shape1(moved);
    *analyzer.self_inter_mode() = true;
    analyzer.perform();
    match analyzer.has_faulty() {
        true => Err(refusal("the result goes through itself")),
        false => Ok(()),
    }
}

type OldVertexEdges = (
    IndexedMapOfShape,
    IndexedMapOfShape,
    BTreeMap<usize, BTreeSet<usize>>,
);

/// Where the faces, edges, and vertices of the old solid are in the new one.
struct Images {
    old: IndexedMapOfShape,
    new: BTreeMap<usize, Shape>,
}

impl Images {
    fn new(maker: &mut BRepOffsetMakeOffset, solid: &Shape, moved: &Shape) -> Result<Self, String> {
        let mut images = Self {
            old: IndexedMapOfShape::default(),
            new: BTreeMap::new(),
        };
        images.pair(solid, moved);
        for kind in [ShapeEnum::Face, ShapeEnum::Edge] {
            for old in collect_shapes(solid, kind)? {
                let image = sole_image(maker, &old)?;
                images.pair(&old, &image);
            }
        }
        images.pair_vertices(solid, moved)?;
        Ok(images)
    }

    fn pair(&mut self, old: &Shape, new: &Shape) {
        let index = self.old.add(old.clone());
        let _ = self.new.insert(index, new.clone());
    }

    /// The history of the kernel does not name the image of a vertex in all cases. The image is
    /// the vertex where the images of the same edges meet.
    fn pair_vertices(&mut self, solid: &Shape, moved: &Shape) -> Result<(), String> {
        let (mut edges, old_vertices, old_ends) = self.collect_old_vertex_edges(solid)?;
        let at = vertices_by_edges(&mut edges, moved)?;
        for (vertex, ends) in old_ends {
            let old = old_vertices
                .find_key(vertex)
                .map_err(|c| c.to_string())?
                .clone();
            match at.get(&ends).map(Vec::as_slice) {
                Some([new]) => self.pair(&old, new),
                found => {
                    return Err(refusal(&format!(
                        "{} vertices for one old vertex",
                        found.map_or(0, <[Shape]>::len)
                    )));
                }
            }
        }
        Ok(())
    }

    fn collect_old_vertex_edges(&self, solid: &Shape) -> Result<OldVertexEdges, String> {
        let (mut edges, mut old_vertices, mut old_ends) = (
            IndexedMapOfShape::default(),
            IndexedMapOfShape::default(),
            BTreeMap::<usize, BTreeSet<usize>>::new(),
        );
        for old in collect_shapes(solid, ShapeEnum::Edge)? {
            let edge = edges.add(self.of(&old)?);
            for vertex in collect_shapes(&old, ShapeEnum::Vertex)? {
                let _ = old_ends
                    .entry(old_vertices.add(vertex))
                    .or_default()
                    .insert(edge);
            }
        }
        Ok((edges, old_vertices, old_ends))
    }

    fn of(&self, old: &Shape) -> Result<Shape, String> {
        let index = self.old.find_index(old);
        let new = self.new.get(&index).cloned();
        new.ok_or_else(|| refusal("an entity of the solid has no place in the result"))
    }
}

fn vertices_by_edges(
    edges: &mut IndexedMapOfShape,
    moved: &Shape,
) -> Result<BTreeMap<BTreeSet<usize>, Vec<Shape>>, String> {
    let mut vertices = IndexedMapOfShape::default();
    let mut ends: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for new in collect_shapes(moved, ShapeEnum::Edge)? {
        let edge = edges.add(new.clone());
        for vertex in collect_shapes(&new, ShapeEnum::Vertex)? {
            let _ = ends.entry(vertices.add(vertex)).or_default().insert(edge);
        }
    }
    let mut at: BTreeMap<_, Vec<Shape>> = BTreeMap::new();
    for (vertex, edges) in ends {
        let shape = vertices.find_key(vertex);
        let shape = shape.map_err(|cause| cause.to_string())?;
        at.entry(edges).or_default().push(shape.clone());
    }
    Ok(at)
}

fn sole_image(maker: &mut BRepOffsetMakeOffset, old: &Shape) -> Result<Shape, String> {
    let made = maker.generated(old).map_err(|cause| cause.to_string())?;
    let mut images: Vec<Shape> = made.iter().cloned().collect();
    if images.is_empty() {
        let changed = maker.modified(old).map_err(|cause| cause.to_string())?;
        images = changed.iter().cloned().collect();
    }
    match images.as_slice() {
        [image] => Ok(image.clone()),
        [] => Err(refusal("one of them disappears")),
        parts => Err(refusal(&format!(
            "one of them becomes {} parts",
            parts.len()
        ))),
    }
}
