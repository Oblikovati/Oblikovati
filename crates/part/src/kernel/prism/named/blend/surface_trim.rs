// SPDX-License-Identifier: GPL-2.0-only
//! Detached B-rep surface trimming against a cutting plane or surface face (#3918).
use super::{
    split_tool::{body_bounds_center_and_extent, build_plane_tool},
    *,
};
use crate::feature::{
    FeatureId,
    surface_trim::{ResolvedSurfaceTrim, ResolvedSurfaceTrimTool, SurfaceTrimSide},
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISplitter;
use martensite_tkbrep::{
    topexp,
    topods::{Builder, Shape, Shell},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};

/// Tessellated candidate halves and cutting plane frame for interactive Trim Surface preview.
#[derive(Clone, Debug)]
pub struct SurfaceTrimRegionPreview {
    pub positive_triangles: Vec<crate::kernel::DisplayTriangle>,
    pub negative_triangles: Vec<crate::kernel::DisplayTriangle>,
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub positive_area: f64,
    pub negative_area: f64,
}

struct SplitSurfaceHalves {
    positive_shell: Shape,
    negative_shell: Shape,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    positive_area: f64,
    negative_area: f64,
    before_area: f64,
}

struct BuiltTrimTool {
    surface: Shape,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
}

impl NamedSolid {
    /// Evaluate a B-rep surface trim, removing `input.remove_side` and retaining the opposite half (#3918).
    pub(in crate::kernel::prism::named) fn evaluate_surface_trim_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        tool_body: Option<&NamedSolid>,
        input: &ResolvedSurfaceTrim,
    ) -> Result<NamedSolid, String> {
        let halves = self.compute_surface_trim_halves(history, document, tool_body, &input.tool)?;
        let kept_shell = select_kept_trim_shell(halves, input.remove_side)?;
        self.wrap_trimmed_shell(history, document, feature, kept_shell)
    }

    fn compute_surface_trim_halves(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tool_body: Option<&NamedSolid>,
        tool: &ResolvedSurfaceTrimTool,
    ) -> Result<SplitSurfaceHalves, String> {
        if !self.is_surface() {
            return Err("surface trim target: expected an open surface body".into());
        }
        let target_shape = self.native_shape(history, document)?;
        let built_tool = build_trim_tool(target_shape, tool_body, history, document, tool)?;
        split_surface_shell(target_shape, &built_tool)
    }

    fn wrap_trimmed_shell(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let p = self.preserved_trim_body(history, document, feature, shape)?;
        let topo =
            BlendNamedTopology::from_trimmed_shell_preserving_body(p)?.inherit_splits_from(self);
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn preserved_trim_body<'a>(
        &self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<PreservedDerivedBody<'a>, String> {
        let primary_body = self.body_reference_key(history, document)?.to_vec();
        let deleted = self.prior_non_body_keys(history, document, &primary_body)?;
        Ok(PreservedDerivedBody {
            history,
            document,
            feature,
            primary_body,
            deleted,
            shape,
            resolution: self.derived_resolution(),
        })
    }

    fn derived_resolution(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }

    /// Split a surface body into both candidate halves for interactive preview and region picking (#3918).
    /// Example: `surface.preview_surface_trim_regions(&history, doc, tool_body, &tool, options)?`.
    pub fn preview_surface_trim_regions(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tool_body: Option<&NamedSolid>,
        tool: &ResolvedSurfaceTrimTool,
        options: PrismMeshOptions,
    ) -> Result<SurfaceTrimRegionPreview, String> {
        let h = self.compute_surface_trim_halves(history, document, tool_body, tool)?;
        Ok(SurfaceTrimRegionPreview {
            positive_triangles: flatten_shell_triangles(&h.positive_shell, options)?,
            negative_triangles: flatten_shell_triangles(&h.negative_shell, options)?,
            plane_origin: h.plane_origin,
            plane_normal: h.plane_normal,
            positive_area: h.positive_area,
            negative_area: h.negative_area,
        })
    }
}

fn select_kept_trim_shell(
    halves: SplitSurfaceHalves,
    side: SurfaceTrimSide,
) -> Result<Shape, String> {
    let (kept_shell, kept_area) = match side {
        SurfaceTrimSide::Positive => (halves.negative_shell, halves.negative_area),
        SurfaceTrimSide::Negative => (halves.positive_shell, halves.positive_area),
    };
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if !(kept_area.is_finite() && kept_area > 0.0 && kept_area < halves.before_area - tol) {
        return Err(format!(
            "surface trim kept area {kept_area} from {}: expected strictly reduced positive area",
            halves.before_area
        ));
    }
    Ok(kept_shell)
}

fn flatten_shell_triangles(
    shell: &Shape,
    options: PrismMeshOptions,
) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
    let tris = crate::kernel::prism::mesh::body_face_display_triangles(shell, options)?;
    Ok(tris.into_iter().flatten().collect())
}

fn build_trim_tool(
    target_shape: &Shape,
    tool_body: Option<&NamedSolid>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tool: &ResolvedSurfaceTrimTool,
) -> Result<BuiltTrimTool, String> {
    match tool {
        ResolvedSurfaceTrimTool::Plane(plane) => build_plane_trim_tool(target_shape, *plane),
        ResolvedSurfaceTrimTool::SurfaceFace { face_key } => {
            build_face_trim_tool(tool_body, history, document, face_key)
        }
    }
}

fn build_plane_trim_tool(
    target_shape: &Shape,
    plane: crate::sketch::SketchPlane,
) -> Result<BuiltTrimTool, String> {
    let (center, extent) = body_bounds_center_and_extent(target_shape)?;
    let built = build_plane_tool(plane, center, extent)?;
    Ok(BuiltTrimTool {
        surface: built.surface,
        plane_origin: built.plane_origin,
        plane_normal: built.plane_normal,
    })
}

fn build_face_trim_tool(
    tool_body: Option<&NamedSolid>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    face_key: &[u8],
) -> Result<BuiltTrimTool, String> {
    let body = tool_body
        .ok_or_else(|| "surface trim tool face: expected the cutting tool body".to_string())?;
    let plane = body.face_plane(history, document, face_key)?;
    let source = body.native_face(history, document, face_key)?;
    let mut copier = crate::kernel::checked_shape::copy_shape(source, "surface trim tool")
        .map_err(|c| c.to_string())?;
    Ok(BuiltTrimTool {
        surface: copier.shape().map_err(|c| c.to_string())?.clone(),
        plane_origin: plane.recipe().origin,
        plane_normal: plane.normal(),
    })
}

fn split_surface_shell(target: &Shape, tool: &BuiltTrimTool) -> Result<SplitSurfaceHalves, String> {
    let before_area = require_positive_surface_area(target)?;
    let split_faces = run_surface_splitter(target, &tool.surface)?;
    let (pos, neg, positive_area, negative_area) = partition_split_faces(split_faces, tool)?;
    check_area_conservation(positive_area, negative_area, before_area)?;
    Ok(SplitSurfaceHalves {
        positive_shell: build_checked_shell(&pos, "surface trim positive region")?,
        negative_shell: build_checked_shell(&neg, "surface trim negative region")?,
        plane_origin: tool.plane_origin,
        plane_normal: tool.plane_normal,
        positive_area,
        negative_area,
        before_area,
    })
}

fn require_positive_surface_area(target: &Shape) -> Result<f64, String> {
    let area = shape_surface_area(target, "surface trim input")?;
    if !area.is_finite() || area <= 0.0 {
        return Err(format!(
            "surface trim input area {area}: expected positive finite surface area"
        ));
    }
    Ok(area)
}

fn run_surface_splitter(target: &Shape, tool_surface: &Shape) -> Result<Vec<Shape>, String> {
    let copied = crate::kernel::checked_shape::copy_shape(target, "surface trim input")
        .map_err(|c| c.to_string())?
        .shape()
        .map_err(|c| c.to_string())?
        .clone();
    let split = execute_splitter(copied, tool_surface.clone())?;
    let faces = collect_faces(&split)?;
    if faces.len() < 2 {
        return Err(format!(
            "surface trim produced {} faces: expected cutting tool to split surface into two regions",
            faces.len()
        ));
    }
    Ok(faces)
}

fn execute_splitter(target: Shape, tool: Shape) -> Result<Shape, String> {
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(target);
    tools.append(tool);
    let mut splitter = BRepAlgoAPISplitter::new();
    splitter.set_arguments(&args);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|c| format!("surface trim split build: {c}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("surface trim: BRepAlgoAPISplitter did not complete without errors".into());
    }
    Ok(splitter.shape().clone())
}

fn partition_split_faces(
    split_faces: Vec<Shape>,
    tool: &BuiltTrimTool,
) -> Result<(Vec<Shape>, Vec<Shape>, f64, f64), String> {
    let (mut pos, mut neg, mut pos_a, mut neg_a) = (Vec::new(), Vec::new(), 0.0, 0.0);
    for face in split_faces {
        if let Some((is_pos, area)) = classify_trim_face(&face, tool)? {
            let (bucket, sum) = if is_pos {
                (&mut pos, &mut pos_a)
            } else {
                (&mut neg, &mut neg_a)
            };
            *sum += area;
            bucket.push(face);
        }
    }
    require_both_sides(&pos, &neg)?;
    Ok((pos, neg, pos_a, neg_a))
}

fn classify_trim_face(face: &Shape, tool: &BuiltTrimTool) -> Result<Option<(bool, f64)>, String> {
    let (area, com) = face_area_and_center(face)?;
    if area <= crate::tolerances::SINGULARITY_TOL {
        return Ok(None);
    }
    let off = signed_plane_offset(com, tool.plane_origin, tool.plane_normal);
    if off > 0.0 {
        Ok(Some((true, area)))
    } else if off < 0.0 {
        Ok(Some((false, area)))
    } else {
        Err("surface trim: split face centroid lies on the cutting plane".into())
    }
}

fn require_both_sides(pos: &[Shape], neg: &[Shape]) -> Result<(), String> {
    if pos.is_empty() || neg.is_empty() {
        return Err(format!(
            "surface trim regions (positive={}, negative={}): expected cutting tool to divide the surface into two sides",
            pos.len(),
            neg.len()
        ));
    }
    Ok(())
}

fn signed_plane_offset(pt: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> f64 {
    (pt[0] - origin[0]) * normal[0]
        + (pt[1] - origin[1]) * normal[1]
        + (pt[2] - origin[2]) * normal[2]
}

fn check_area_conservation(pos: f64, neg: f64, before: f64) -> Result<(), String> {
    if ((pos + neg) - before).abs() > 1e-4 * before.max(1.0) {
        return Err(format!(
            "surface trim combined area {} from {before}: expected surface area conservation",
            pos + neg
        ));
    }
    Ok(())
}

fn build_checked_shell(faces: &[Shape], label: &str) -> Result<Shape, String> {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    for face in faces {
        Builder
            .add(&mut shape, face)
            .map_err(|c| format!("{label} add face: {c}"))?;
    }
    crate::kernel::checked_shape::require_geometry(&shape, label).map_err(|c| c.to_string())?;
    let valid = BRepCheckAnalyzer::new(&shape, true, false, false)
        .and_then(|a| a.is_valid())
        .map_err(|c| format!("{label} BRepCheck failed: {c}"))?;
    if !valid {
        return Err(format!(
            "{label}: resulting shell failed BRepCheck validation"
        ));
    }
    Ok(shape)
}

fn collect_faces(shape: &Shape) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut map)
        .map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|index| {
            map.find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())
        })
        .collect()
}

fn shape_surface_area(shape: &Shape, label: &str) -> Result<f64, String> {
    let mut props = GProps::new();
    BRepGProp::surface_properties(shape, &mut props, false, false)
        .map_err(|cause| format!("{label} surface area: {cause}"))?;
    Ok(props.mass())
}

fn face_area_and_center(face: &Shape) -> Result<(f64, [f64; 3]), String> {
    let mut props = GProps::new();
    BRepGProp::surface_properties(face, &mut props, false, false)
        .map_err(|cause| format!("surface trim face properties: {cause}"))?;
    let area = props.mass();
    let com = props.centre_of_mass();
    let center = [com.x(), com.y(), com.z()];
    if !area.is_finite() || center.iter().any(|c| !c.is_finite()) {
        return Err("surface trim face properties: expected finite area and centroid".into());
    }
    Ok((area, center))
}
