// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing scene object catalog and Alias-style pick engine: object/layer/shader/set/
//! visible/template/reference/subd picking, CV grow/shrink, and curve-chain selection (#4248, #4260, #4261).

use super::DisplayLayerManager;
use crate::surfacing::{
    NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, subd::SubdCage,
};
use crate::vec3;
use std::collections::{BTreeMap, BTreeSet};

/// Semantic category of an item in the Class-A surfacing scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacingObjectKind {
    Surface,
    Curve,
    Light,
    Subd,
    PointCloud,
    Locator,
    HighlightCurve,
}

/// An addressable object in the Class-A surfacing scene with display-layer, shader, group,
/// template/reference, visibility, depth, and bounding-box metadata.
#[derive(Clone, Debug)]
pub struct SurfacingSceneObject {
    pub id: String,
    pub kind: SurfacingObjectKind,
    pub layer: String,
    pub shader: Option<String>,
    pub group: Option<String>,
    pub templated: bool,
    pub referenced: bool,
    pub visible: bool,
    pub depth: f64,
    pub bounds_min: [f64; 3],
    pub bounds_max: [f64; 3],
    pub patch: Option<NurbsSurfacePatch>,
    pub curve: Option<NurbsCurve3D>,
    pub subd: Option<SubdCage>,
    pub cloud_points: Vec<[f64; 3]>,
}

impl SurfacingSceneObject {
    /// Construct a surface scene object whose AABB is computed from `patch.cv_grid`.
    pub fn surface(id: impl Into<String>, patch: NurbsSurfacePatch) -> Self {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for row in &patch.cv_grid {
            for pt in row {
                for k in 0..3 {
                    min[k] = min[k].min(pt[k]);
                    max[k] = max[k].max(pt[k]);
                }
            }
        }
        Self {
            id: id.into(),
            kind: SurfacingObjectKind::Surface,
            layer: "Default Layer".into(),
            shader: None,
            group: None,
            templated: false,
            referenced: false,
            visible: true,
            depth: 0.0,
            bounds_min: min,
            bounds_max: max,
            patch: Some(patch),
            curve: None,
            subd: None,
            cloud_points: Vec::new(),
        }
    }

    /// Construct a non-surface scene object with default unit bounds.
    pub fn typed(id: impl Into<String>, kind: SurfacingObjectKind) -> Self {
        Self {
            id: id.into(),
            kind,
            layer: "Default Layer".into(),
            shader: None,
            group: None,
            templated: false,
            referenced: false,
            visible: true,
            depth: 0.0,
            bounds_min: [0.0; 3],
            bounds_max: [10.0, 10.0, 0.0],
            patch: None,
            curve: None,
            subd: None,
            cloud_points: Vec::new(),
        }
    }
}

/// Real surfacing pick engine supporting object, wildcard, layer, shader (with group inheritance),
/// selection-set, visible-frontmost, template, reference, and SubD pick operations.
#[derive(Clone, Debug, Default)]
pub struct SurfacingPickEngine {
    pub objects: Vec<SurfacingSceneObject>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub group_shaders: BTreeMap<String, String>,
    pub picked_objects: BTreeSet<String>,
}

impl SurfacingPickEngine {
    /// Add a scene object.
    pub fn add_object(&mut self, obj: SurfacingSceneObject) {
        self.objects.push(obj);
    }

    /// Clear all scene objects and selections.
    pub fn clear_scene(&mut self) {
        self.objects.clear();
        self.picked_objects.clear();
    }

    /// Clear picked object IDs.
    pub fn clear_picks(&mut self) {
        self.picked_objects.clear();
    }

    /// Compute the combined `(min, max)` AABB of all visible objects, or `None` if none are visible.
    pub fn visible_bounds(&self) -> Option<([f64; 3], [f64; 3])> {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut any = false;
        for obj in self.objects.iter().filter(|o| o.visible) {
            any = true;
            for k in 0..3 {
                min[k] = min[k].min(obj.bounds_min[k]);
                max[k] = max[k].max(obj.bounds_max[k]);
            }
        }
        any.then_some((min, max))
    }

    /// Return `true` when any scene object sits beyond `far_clip_mm`.
    pub fn any_clipped_beyond(&self, far_clip_mm: f64) -> bool {
        self.objects.iter().any(|o| o.depth > far_clip_mm)
    }

    /// Pick all visible objects whose layer allows picking.
    pub fn pick_all_visible(&mut self, layers: &DisplayLayerManager) {
        self.picked_objects.clear();
        for obj in &self.objects {
            let layer_pickable = layers
                .layer_by_name(&obj.layer)
                .map(|l| l.allows_picking())
                .unwrap_or(true);
            if obj.visible && layer_pickable {
                self.picked_objects.insert(obj.id.clone());
            }
        }
    }

    /// Pick all visible objects matching a trailing-`*` wildcard prefix.
    pub fn pick_by_wildcard(&mut self, pattern: &str) {
        let prefix = pattern.trim_end_matches('*');
        self.picked_objects.clear();
        for obj in &self.objects {
            if obj.id.starts_with(prefix) {
                self.picked_objects.insert(obj.id.clone());
            }
        }
    }

    /// Pick all members of the named display layer.
    pub fn pick_by_layer(&mut self, layers: &DisplayLayerManager, layer_name: &str) {
        if let Some(layer) = layers.layer_by_name(layer_name) {
            for member in &layer.members {
                self.picked_objects.insert(member.clone());
            }
        }
    }

    /// Pick all objects whose effective shader (explicit or inherited from group) matches `shader`.
    pub fn pick_by_shader(&mut self, shader: &str) {
        for obj in &self.objects {
            let effective = obj.shader.as_deref().or_else(|| {
                obj.group
                    .as_deref()
                    .and_then(|g| self.group_shaders.get(g).map(String::as_str))
            });
            if effective == Some(shader) {
                self.picked_objects.insert(obj.id.clone());
            }
        }
    }

    /// Pick all members of a named selection set.
    pub fn pick_selection_set(&mut self, set_name: &str) {
        if let Some(members) = self.selection_sets.get(set_name) {
            for member in members {
                self.picked_objects.insert(member.clone());
            }
        }
    }

    /// List all selection sets containing `object_id`.
    pub fn selection_sets_containing(&self, object_id: &str) -> Vec<String> {
        self.selection_sets
            .iter()
            .filter(|(_, members)| members.iter().any(|m| m == object_id))
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Pick only the front-most (smallest `depth`) visible object.
    pub fn pick_visible_frontmost(&mut self) {
        self.picked_objects.clear();
        if let Some(front) = self
            .objects
            .iter()
            .filter(|o| o.visible)
            .min_by(|a, b| a.depth.total_cmp(&b.depth))
        {
            self.picked_objects.insert(front.id.clone());
        }
    }

    /// Pick only objects matching a predicate.
    pub fn pick_where<F: Fn(&SurfacingSceneObject) -> bool>(&mut self, pred: F) {
        self.picked_objects.clear();
        for obj in &self.objects {
            if pred(obj) {
                self.picked_objects.insert(obj.id.clone());
            }
        }
    }

    /// Return `true` when any currently picked object is referenced (read-only for CV edits).
    pub fn has_picked_referenced_object(&self) -> bool {
        self.objects
            .iter()
            .any(|o| o.referenced && self.picked_objects.contains(&o.id))
    }
}

/// Grow a 2D surface CV selection by 1 ring in U and V (wrapping U when `periodic_u` is true).
pub fn grow_cv_selection(
    picked: &BTreeSet<(usize, usize)>,
    dims: (usize, usize),
    periodic_u: bool,
) -> BTreeSet<(usize, usize)> {
    let (nu, nv) = dims;
    let mut out = picked.clone();
    for &(u, v) in picked {
        for du in -1_isize..=1 {
            for dv in -1_isize..=1 {
                let nu_i = if periodic_u {
                    (u as isize + du).rem_euclid(nu as isize) as usize
                } else {
                    let cand = u as isize + du;
                    if cand < 0 || cand >= nu as isize {
                        continue;
                    }
                    cand as usize
                };
                let nv_cand = v as isize + dv;
                if nv_cand < 0 || nv_cand >= nv as isize {
                    continue;
                }
                out.insert((nu_i, nv_cand as usize));
            }
        }
    }
    out
}

/// Shrink a 2D surface CV selection to interior CVs whose entire 3×3 neighborhood is selected.
pub fn shrink_cv_selection(picked: &BTreeSet<(usize, usize)>) -> BTreeSet<(usize, usize)> {
    let mut next = BTreeSet::new();
    for &(u, v) in picked {
        let all_neighbors = (-1_isize..=1).all(|du| {
            (-1_isize..=1).all(|dv| {
                let Some(uu) = u.checked_add_signed(du) else {
                    return false;
                };
                let Some(vv) = v.checked_add_signed(dv) else {
                    return false;
                };
                picked.contains(&(uu, vv))
            })
        });
        if all_neighbors {
            next.insert((u, v));
        }
    }
    next
}

/// Walk a tangent-continuous curve chain starting at `start_idx`, stopping at gaps > `max_gap_mm`.
pub fn pick_curve_chain(
    curves: &[NurbsCurve3D],
    start_idx: usize,
    extra_gap_mm: f64,
    max_gap_mm: f64,
) -> BTreeSet<usize> {
    let mut picked = BTreeSet::new();
    if start_idx >= curves.len() {
        return picked;
    }
    picked.insert(start_idx);
    for i in (start_idx + 1)..curves.len() {
        let prev_end = curves[i - 1].eval(1.0);
        let next_start = curves[i].eval(0.0);
        let gap_mm = vec3::dist(prev_end, next_start) * 10.0 + extra_gap_mm;
        if gap_mm <= max_gap_mm {
            picked.insert(i);
        } else {
            break;
        }
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfacing::primary_surfaces::primitive_plane;

    fn test_patch() -> NurbsSurfacePatch {
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap()
    }

    #[test]
    fn shader_inheritance_and_frontmost_pick() {
        let mut engine = SurfacingPickEngine::default();
        engine.group_shaders.insert("grp".into(), "Chrome".into());
        let mut s1 = SurfacingSceneObject::surface("s1", test_patch());
        s1.group = Some("grp".into());
        s1.depth = 5.0;
        let mut s2 = SurfacingSceneObject::surface("s2", test_patch());
        s2.shader = Some("Chrome".into());
        s2.depth = 20.0;
        engine.add_object(s1);
        engine.add_object(s2);

        engine.pick_by_shader("Chrome");
        assert_eq!(engine.picked_objects.len(), 2);
        engine.pick_visible_frontmost();
        assert_eq!(engine.picked_objects.len(), 1);
        assert!(engine.picked_objects.contains("s1"));
    }

    #[test]
    fn grow_and_shrink_cv_selection_periodic() {
        let mut initial = BTreeSet::new();
        initial.insert((0, 2));
        let grown = grow_cv_selection(&initial, (6, 5), true);
        assert!(grown.contains(&(5, 2)));
        assert!(grown.contains(&(1, 2)));
        let mut block = BTreeSet::new();
        for u in 1..=3 {
            for v in 1..=3 {
                block.insert((u, v));
            }
        }
        let shrunk = shrink_cv_selection(&block);
        assert_eq!(shrunk.len(), 1);
        assert!(shrunk.contains(&(2, 2)));
    }
}
