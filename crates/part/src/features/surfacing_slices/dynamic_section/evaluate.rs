// SPDX-License-Identifier: GPL-2.0-only
//! Cut the shown shapes of the part, and measure the curvature of each section (#4405).

use super::{
    super::{contour::plane_source, source_args::SourceArgs},
    DynamicSectionConfig, NAME,
    settings::{CombSettings, SectionSettings, arguments},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::surfacing_feature::{SectionPlanes, faceted_mesh, section_plane},
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{live_snapshot, locate_surface_slot, surface_reference_in},
    },
    kernel::{
        body_queries::{hex_key, sheet_sections::sheet_section_curves},
        shape_bounding_box,
    },
    surfacing::{NurbsCurve3D, mesh::TriangleMesh},
    tolerances::{PLANARITY_SEW_TOL, SINGULARITY_TOL},
    vec3,
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// The places of the drawn curve. The curve of the kernel is exact, and only the view uses these.
const DRAWN_PLACES: usize = 64;
const LENGTH_SEGMENTS: usize = 32;
/// The longest comb line as a part of the largest section, for a scale of one.
const COMB_REACH: f64 = 0.2;

type Vec3 = [f64; 3];

/// One section curve in the view, in centimeters.
#[derive(Clone, Debug, PartialEq)]
pub struct ShownSection {
    pub plane: usize,
    pub surface: usize,
    pub path: Vec<Vec3>,
    /// The start and the end of each line of the curvature comb.
    pub quills: Vec<[Vec3; 2]>,
    pub length: f64,
    /// The largest curvature, per centimeter.
    pub max_curvature: f64,
}

/// The sections of a part and the plane that clips the view.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownDynamicSection {
    pub sections: Vec<ShownSection>,
    /// A place on the first plane.
    pub origin: Vec3,
    /// The unit normal of the planes.
    pub normal: Vec3,
    /// A place on the clip plane and its normal; the view hides the side of the normal.
    pub clip: Option<[Vec3; 2]>,
}

/// What the planes cut.
pub(super) enum CutSource {
    Shape(CutShape),
    Mesh(TriangleMesh),
}

impl CutSource {
    fn section(&self, plane: [Vec3; 2]) -> Result<Vec<NurbsCurve3D>, String> {
        match self {
            Self::Shape(shape) => shape.section(plane),
            Self::Mesh(mesh) => mesh.section_curves(plane),
        }
    }
}

/// A selected shape and the corners of its box.
pub(super) struct CutShape {
    shape: Shape,
    limits: [f64; 6],
}

impl CutShape {
    /// The kernel needs much time to find that a plane beside the shape has no section.
    fn reaches(&self, [origin, normal]: [Vec3; 2]) -> bool {
        let [x0, y0, z0, x1, y1, z1] = self.limits;
        let (low, high) = ([x0, y0, z0], [x1, y1, z1]);
        let middle = [0, 1, 2].map(|axis| 0.5 * (low[axis] + high[axis]));
        let halves = [0, 1, 2].map(|axis| 0.5 * (high[axis] - low[axis]) * normal[axis].abs());
        let distance = vec3::dot(vec3::sub(middle, origin), normal).abs();
        distance <= halves.iter().sum::<f64>() + PLANARITY_SEW_TOL
    }

    fn section(&self, plane: [Vec3; 2]) -> Result<Vec<NurbsCurve3D>, String> {
        match self.reaches(plane) {
            true => sheet_section_curves(&self.shape, plane),
            false => Ok(Vec::new()),
        }
    }
}

impl EvaluatedPart {
    /// The sections of `config` in the current model. This is a view: the part gets no geometry.
    /// Keep the result as long as the document and the settings stay, because each cut needs time.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_api::wire::DynamicSectionConfig;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let no_surface = DynamicSectionConfig::default();
    /// assert!(evaluated.dynamic_section(&doc, &no_surface).is_err());
    /// ```
    pub fn dynamic_section(
        &self,
        doc: &PartDocument,
        config: &DynamicSectionConfig,
    ) -> Result<ShownDynamicSection, DomainError> {
        let mut settings = SectionSettings::read(doc, config)?;
        self.follow_plane(doc, config, &mut settings.planes)?;
        let refuse = |cause: String| wire_err(NAME, cause);
        let surfaces = config.surfaces.as_deref().unwrap_or_default();
        let shapes = self.cut_shapes(doc, surfaces)?;
        let (planes, normal) = parallel_planes(&settings.planes).map_err(refuse)?;
        let curves = cut_all(&shapes, &planes).map_err(refuse)?;
        Ok(ShownDynamicSection {
            sections: with_combs(&curves, &settings.comb),
            origin: settings.planes.origin,
            normal,
            clip: clip_plane(&settings, config.clip_flip, normal),
        })
    }

    /// Put the first plane on the work plane or on the flat face of the settings.
    fn follow_plane(
        &self,
        doc: &PartDocument,
        config: &DynamicSectionConfig,
        planes: &mut SectionPlanes,
    ) -> Result<(), DomainError> {
        let args = arguments(config)?;
        let source = SourceArgs {
            args: &args,
            kind: NAME,
        };
        if let Some(plane) = plane_source(doc, self, source)? {
            let snapshot = live_snapshot(doc, self, [&plane]);
            let frame = section_plane(&snapshot, &plane, doc.first_rolled_back());
            let frame = frame.map_err(|cause| wire_err(source.label("planeRef"), cause))?;
            (planes.origin, planes.normal) = frame;
        }
        Ok(())
    }

    pub(super) fn cut_shapes(
        &self,
        doc: &PartDocument,
        surfaces: &[SurfacingEntityRef],
    ) -> Result<Vec<CutSource>, DomainError> {
        let snapshot = live_snapshot(doc, self, []);
        let surfaces = surfaces.iter().enumerate();
        surfaces
            .map(|(index, surface)| {
                let label = format!("{NAME}.surfaces[{index}]");
                let reference = surface_reference_in((doc, self), surface, &label)?;
                match faceted_mesh(&snapshot, &reference, doc.first_rolled_back()) {
                    Some(mesh) => Ok(CutSource::Mesh(mesh)),
                    None => self.cut_shape(doc, surface, &label).map(CutSource::Shape),
                }
            })
            .collect()
    }

    /// A key names a face or a full body. A body can have several faces, and all of them are cut.
    fn cut_shape(
        &self,
        doc: &PartDocument,
        surface: &SurfacingEntityRef,
        label: &str,
    ) -> Result<CutShape, DomainError> {
        let (feature, _, key) = locate_surface_slot(doc, self, surface, label)?;
        let slots = self.evaluation().ordered_body_slots();
        let mut own = slots.filter(|((owner, _), _)| *owner == feature);
        let shape = own.find_map(|(_, body)| self.keyed_shape(body, &key));
        let gone = || wire_err(label, "a surface that the part has now");
        let shape = shape.ok_or_else(gone)?;
        let limits = shape_bounding_box(&shape).map_err(|cause| wire_err(label, cause))?;
        Ok(CutShape { shape, limits })
    }

    fn keyed_shape(&self, body: &crate::kernel::NamedSolid, key: &str) -> Option<Shape> {
        let (scope, document) = (self.scope(), self.document_guid());
        let own = body.body_reference_key(scope, document).ok()?;
        if key.is_empty() || hex_key(own) == key {
            return body.native_shape(scope, document).ok().cloned();
        }
        let faces = body.face_reference_keys(scope, document).ok()?;
        let face = faces.iter().find(|face| hex_key(face) == key)?;
        body.native_face(scope, document, face).ok().cloned()
    }
}

/// The view clips at the first plane, or at a distance from it.
fn clip_plane(settings: &SectionSettings, flip: bool, normal: Vec3) -> Option<[Vec3; 2]> {
    let offset = settings.clip_offset?;
    let place = vec3::add(settings.planes.origin, vec3::scale(normal, offset));
    Some([place, vec3::scale(normal, if flip { -1.0 } else { 1.0 })])
}

/// Each plane, and the unit normal of all of them.
fn parallel_planes(planes: &SectionPlanes) -> Result<(Vec<[Vec3; 2]>, Vec3), String> {
    let normal = vec3::normalize(planes.normal, SINGULARITY_TOL);
    let normal =
        normal.ok_or_else(|| format!("normal {:?}: expected a direction", planes.normal))?;
    let place = |offset| vec3::add(planes.origin, vec3::scale(normal, offset));
    let plane = |offset| [place(offset), normal];
    Ok((planes.offsets()?.into_iter().map(plane).collect(), normal))
}

pub(super) type CutCurve = (usize, usize, NurbsCurve3D);

/// The curves in the order of the planes, and then of the shapes.
pub(super) fn cut_all(shapes: &[CutSource], planes: &[[Vec3; 2]]) -> Result<Vec<CutCurve>, String> {
    let mut found = Vec::new();
    for (index, plane) in planes.iter().enumerate() {
        for (surface, shape) in shapes.iter().enumerate() {
            for curve in shape.section(*plane)? {
                found.push((index, surface, curve));
            }
        }
    }
    Ok(found)
}

fn stations(curve: &NurbsCurve3D, count: usize) -> impl Iterator<Item = f64> {
    let (start, end) = curve.domain();
    let last = (count - 1) as f64;
    (0..count).map(move |index| start + (end - start) * index as f64 / last)
}

/// All combs have one scale, thus the user can compare the sections.
pub(super) fn with_combs(curves: &[CutCurve], comb: &CombSettings) -> Vec<ShownSection> {
    let measured = curves.iter().map(|cut| measured(cut, comb.samples));
    let mut sections: Vec<ShownSection> = measured.collect();
    let largest = |value: fn(&ShownSection) -> f64| sections.iter().map(value).fold(0.0, f64::max);
    let reach = COMB_REACH * comb.scale * largest(|it| it.length);
    let peak = largest(|it| it.max_curvature);
    let scale = if peak > 0.0 { reach / peak } else { 0.0 };
    if comb.is_shown {
        for (section, (_, _, curve)) in sections.iter_mut().zip(curves) {
            section.quills = quills(curve, comb.samples, scale);
        }
    }
    sections
}

/// The section without its comb.
fn measured((plane, surface, curve): &CutCurve, samples: usize) -> ShownSection {
    let bends = stations(curve, samples).map(|at| curve.curvature(at));
    ShownSection {
        plane: *plane,
        surface: *surface,
        path: drawn_places(curve),
        quills: Vec::new(),
        length: match curve.degree {
            1 => curve
                .control_points
                .windows(2)
                .map(|it| vec3::dist(it[0], it[1]))
                .sum(),
            _ => curve.arc_length(LENGTH_SEGMENTS),
        },
        max_curvature: bends.fold(0.0, f64::max),
    }
}

/// The section of a mesh has a corner at each side of a triangle, and the view shows all of them.
fn drawn_places(curve: &NurbsCurve3D) -> Vec<Vec3> {
    match curve.degree {
        1 => curve.control_points.clone(),
        _ => stations(curve, DRAWN_PLACES)
            .map(|at| curve.eval(at))
            .collect(),
    }
}

/// A comb line goes away from the center of the curvature.
fn quills(curve: &NurbsCurve3D, samples: usize, scale: f64) -> Vec<[Vec3; 2]> {
    let quill = |at| {
        let (foot, bend) = (curve.eval(at), curve.curvature_vector(at));
        [foot, vec3::sub(foot, vec3::scale(bend, scale))]
    };
    stations(curve, samples).map(quill).collect()
}
