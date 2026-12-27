// SPDX-License-Identifier: GPL-2.0-only
//! Surface boundary edge chaining and shell assembly for Extend Surface (#3918).
use super::extend_surface_geom::{edge_endpoints, extend_planar_face, points_near};
use super::thicken_offset_chain::collect_shapes;
use super::*;
use crate::feature::{FeatureId, extend_surface::ResolvedExtendSurface};
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkg3d::top_abs::ShapeEnum;
use std::collections::{BTreeSet, VecDeque};

type BoundaryEdgePairs = (Vec<Vec<u8>>, Vec<[[f64; 3]; 2]>);

impl NamedSolid {
    /// Compute total analytic surface area of this body in `mm²`.
    /// Example: `surface_body.surface_area_mm2(&history, document)?`.
    pub fn surface_area_mm2(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<f64, String> {
        let mut cm2 = 0.0_f64;
        for key in self.face_reference_keys(history, document)? {
            cm2 += self.face_area(history, document, &key)?;
        }
        Ok(cm2 * 100.0)
    }

    /// Resolve a free boundary edge on a surface body, optionally chaining connected boundary edges.
    /// Example: `body.surface_boundary_edge_chain(&history, document, &edge, true)?`.
    pub fn surface_boundary_edge_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_edge: &[u8],
        edge_chain: bool,
    ) -> Result<Vec<Vec<u8>>, String> {
        if !self.is_surface() {
            return Err("extend surface: expected an open surface body".into());
        }
        let (keys, ends) = self.collect_boundary_edges(history, document)?;
        let seed_idx = find_seed_boundary_idx(&keys, seed_edge)?;
        let idxs = if edge_chain {
            bfs_boundary_chain(&ends, seed_idx)
        } else {
            vec![seed_idx]
        };
        Ok(idxs.into_iter().map(|i| keys[i].clone()).collect())
    }

    fn collect_boundary_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BoundaryEdgePairs, String> {
        let face_edges = self.collect_face_edge_groups(history, document)?;
        let (mut keys, mut ends) = (Vec::new(), Vec::new());
        for key in self.edge_reference_keys(history, document)? {
            let edge = self.native_edge_shape(history, document, &key)?;
            if is_free_boundary_edge(&face_edges, edge) {
                keys.push(key);
                ends.push(edge_endpoints(edge)?);
            }
        }
        Ok((keys, ends))
    }

    fn collect_face_edge_groups(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<Shape>>, String> {
        self.face_reference_keys(history, document)?
            .iter()
            .map(|fk| {
                let face = self.native_face(history, document, fk)?;
                collect_shapes(face, ShapeEnum::Edge)
            })
            .collect()
    }

    pub(in crate::kernel::prism::named) fn evaluate_extend_surface_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedExtendSurface,
    ) -> Result<NamedSolid, String> {
        if !self.is_surface() {
            return Err("extend surface: expected an open surface body".into());
        }
        let selected_shapes = self.resolve_extend_edge_shapes(history, document, input)?;
        let shell_shape = self.build_extended_shell(history, document, &selected_shapes, input)?;
        let result = self.wrap_extended_shell(history, document, feature, shell_shape)?;
        verify_enlarged_surface(self, &result, history, document)?;
        Ok(result)
    }

    fn resolve_extend_edge_shapes(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedExtendSurface,
    ) -> Result<Vec<Shape>, String> {
        self.expand_extend_edge_keys(history, document, input)?
            .iter()
            .map(|key| self.native_edge_shape(history, document, key).cloned())
            .collect()
    }

    fn build_extended_shell(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        selected_shapes: &[Shape],
        input: &ResolvedExtendSurface,
    ) -> Result<Shape, String> {
        let (builder, mut shell) = (Builder, Shell::default());
        builder.make_shell(&mut shell);
        let (mut shell_shape, mut extended_any) = (shell.into_shape(), false);
        for face_key in self.face_reference_keys(history, document)? {
            let face = self.native_face(history, document, &face_key)?;
            extended_any |=
                extend_or_keep_face(&builder, &mut shell_shape, face, selected_shapes, input)?;
        }
        extended_any.then_some(shell_shape).ok_or_else(|| {
            "extend surface: selected edges do not belong to any surface face".into()
        })
    }

    fn wrap_extended_shell(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let primary = self.body_reference_key(history, document)?.to_vec();
        let deleted = self.prior_non_body_keys(history, document, &primary)?;
        let res = self.surface_resolution();
        let spec =
            build_preserved_body_spec(history, document, feature, (primary, deleted), shape, res);
        let topo = BlendNamedTopology::from_extended_shell_preserving_body(spec)?
            .inherit_splits_from(self);
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn surface_resolution(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }

    fn expand_extend_edge_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedExtendSurface,
    ) -> Result<Vec<Vec<u8>>, String> {
        let (mut out, mut seen) = (Vec::new(), BTreeSet::new());
        for key in &input.edges {
            let group =
                self.surface_boundary_edge_chain(history, document, key, input.edge_chain)?;
            out.extend(group.into_iter().filter(|m| seen.insert(m.clone())));
        }
        if out.is_empty() {
            return Err("extend surface: expected at least one valid boundary edge".into());
        }
        Ok(out)
    }

    fn native_edge_shape<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<&'a Shape, String> {
        match self {
            Self::Prism(body) => body
                .subentity_bindings
                .as_ref()
                .ok_or("extend surface edge: expected certified subentities")?
                .bind(history, document, key, 2)
                .map(|entry| &entry.shape),
            Self::Derived(body) => body.native_edge(history, document, key),
        }
    }
}

fn bfs_boundary_chain(boundary_ends: &[[[f64; 3]; 2]], seed_idx: usize) -> Vec<usize> {
    let mut visited = BTreeSet::from([seed_idx]);
    let mut order = vec![seed_idx];
    let mut queue = VecDeque::from([seed_idx]);
    while let Some(current) = queue.pop_front() {
        let [a0, a1] = boundary_ends[current];
        for (other, &[b0, b1]) in boundary_ends.iter().enumerate() {
            if !visited.contains(&other) && segments_share_endpoint([a0, a1], [b0, b1]) {
                visited.insert(other);
                order.push(other);
                queue.push_back(other);
            }
        }
    }
    order
}

fn segments_share_endpoint([a0, a1]: [[f64; 3]; 2], [b0, b1]: [[f64; 3]; 2]) -> bool {
    points_near(a0, b0) || points_near(a0, b1) || points_near(a1, b0) || points_near(a1, b1)
}

fn find_seed_boundary_idx(keys: &[Vec<u8>], seed_edge: &[u8]) -> Result<usize, String> {
    keys.iter()
        .position(|k| k.as_slice() == seed_edge)
        .ok_or_else(|| {
            "extend surface edge: expected a free boundary edge on the surface body".into()
        })
}

fn build_preserved_body_spec<'a>(
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    (primary_body, deleted): (Vec<u8>, Vec<Vec<u8>>),
    shape: Shape,
    resolution: Option<PrismResolution>,
) -> PreservedDerivedBody<'a> {
    PreservedDerivedBody {
        history,
        document,
        feature,
        primary_body,
        deleted,
        shape,
        resolution,
    }
}

fn is_free_boundary_edge(face_edges: &[Vec<Shape>], edge: &Shape) -> bool {
    face_edges
        .iter()
        .filter(|e| e.iter().any(|c| c.is_same(edge)))
        .count()
        <= 1
}

fn extend_or_keep_face(
    builder: &Builder,
    shell_shape: &mut Shape,
    face: &Shape,
    selected_shapes: &[Shape],
    input: &ResolvedExtendSurface,
) -> Result<bool, String> {
    let touches = collect_shapes(face, ShapeEnum::Edge)?
        .iter()
        .any(|e| selected_shapes.iter().any(|s| s.is_same(e)));
    let faces = if touches {
        extend_planar_face(face, selected_shapes, &input.extent, input.method)?
    } else {
        vec![face.clone()]
    };
    for built in &faces {
        builder.add(shell_shape, built).map_err(|c| c.to_string())?;
    }
    Ok(touches)
}

fn verify_enlarged_surface(
    original: &NamedSolid,
    result: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<(), String> {
    let before_area = original.surface_area_mm2(history, document)?;
    let after_area = result.surface_area_mm2(history, document)?;
    if !after_area.is_finite() || after_area <= before_area {
        return Err(format!(
            "extend surface area {after_area:.4} mm^2 <= {before_area:.4} mm^2: expected an enlarged surface"
        ));
    }
    Ok(())
}
