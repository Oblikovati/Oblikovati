// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Symmetry owner state and viewport face ray-picking (#3918).
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformBoxSide, GuiFreeformSymmetryFace, GuiFreeformSymmetryPick, GuiFreeformSymmetryTarget,
};
use oblikovati_model::{
    feature::{
        freeform::{FreeformBoxDirection, FreeformBoxSpec, FreeformPrimitive},
        part::PartFeatureDefinition,
    },
    sketch::SketchPlane,
};

#[derive(Default)]
pub(in crate::owner) struct FreeformSymmetryOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) target: GuiFreeformSymmetryTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformSymmetryPick>,
}

impl FreeformSymmetryOwnerState {
    pub(super) fn open(&mut self) {
        self.active = true;
        self.target = GuiFreeformSymmetryTarget::Face1;
        self.pick = None;
    }

    pub(super) fn clear(&mut self) {
        self.active = false;
        self.target = GuiFreeformSymmetryTarget::Face1;
        self.pick = None;
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_freeform_symmetry_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformSymmetryPick> {
        self.create_features
            .freeform
            .symmetry
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn pick_freeform_symmetry_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.symmetry.active {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Some(false));
        };
        let (generation, primitives) = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
                return Ok(Some(false));
            };
            let PartFeatureDefinition::Freeform(def) = feature.definition() else {
                return Ok(Some(false));
            };
            (session.generation(), def.primitives().to_vec())
        };
        let mut best: Option<(f64, GuiFreeformSymmetryFace)> = None;
        for (primitive_index, primitive) in primitives.iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                if let Some((t, side, cell)) = intersect_ray_with_box(line, &plane, spec)
                    && best.as_ref().is_none_or(|(best_t, _)| t < *best_t)
                {
                    best = Some((
                        t,
                        GuiFreeformSymmetryFace {
                            primitive_index,
                            side,
                            cell,
                        },
                    ));
                }
            }
        }
        let Some((_, face)) = best else {
            return Ok(Some(false));
        };
        let sym = &mut self.create_features.freeform.symmetry;
        sym.pick_seq += 1;
        sym.pick = Some(GuiFreeformSymmetryPick {
            document,
            generation,
            sequence: sym.pick_seq,
            face,
        });
        Ok(Some(true))
    }
}

fn world_to_box_local(plane: &SketchPlane, center_cm: [f64; 2], world: [f64; 3]) -> [f64; 3] {
    let recipe = plane.recipe();
    let rel = [
        world[0] - recipe.origin[0],
        world[1] - recipe.origin[1],
        world[2] - recipe.origin[2],
    ];
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    [
        rel[0] * x[0] + rel[1] * x[1] + rel[2] * x[2] - center_cm[0],
        rel[0] * y[0] + rel[1] * y[1] + rel[2] * y[2] - center_cm[1],
        rel[0] * n[0] + rel[1] * n[1] + rel[2] * n[2],
    ]
}

fn world_dir_to_box_local(plane: &SketchPlane, dir: [f64; 3]) -> [f64; 3] {
    let recipe = plane.recipe();
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    [
        dir[0] * x[0] + dir[1] * x[1] + dir[2] * x[2],
        dir[0] * y[0] + dir[1] * y[1] + dir[2] * y[2],
        dir[0] * n[0] + dir[1] * n[1] + dir[2] * n[2],
    ]
}

pub(super) fn intersect_ray_with_box(
    line: [[f64; 3]; 2],
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> Option<(f64, GuiFreeformBoxSide, (u32, u32))> {
    let p0 = world_to_box_local(plane, spec.center_cm, line[0]);
    let dir = world_dir_to_box_local(plane, line[1]);
    let hx = spec.length_cm * 0.5;
    let hy = spec.width_cm * 0.5;
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (0.0, spec.height_cm),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    };
    let eps = 1e-6;
    let mut best: Option<(f64, GuiFreeformBoxSide, (u32, u32))> = None;

    let mut check_slab = |axis: usize,
                          coord: f64,
                          side: GuiFreeformBoxSide,
                          u_axis: usize,
                          u_range: (f64, f64),
                          u_cells: u32,
                          v_axis: usize,
                          v_range: (f64, f64),
                          v_cells: u32| {
        if dir[axis].abs() <= 1e-9 {
            return;
        }
        let t = (coord - p0[axis]) / dir[axis];
        if !t.is_finite() {
            return;
        }
        let u = p0[u_axis] + dir[u_axis] * t;
        let v = p0[v_axis] + dir[v_axis] * t;
        if u < u_range.0 - eps || u > u_range.1 + eps || v < v_range.0 - eps || v > v_range.1 + eps
        {
            return;
        }
        let cu = cell_index(u, u_range, u_cells);
        let cv = cell_index(v, v_range, v_cells);
        if best.as_ref().is_none_or(|(best_t, _, _)| t < *best_t) {
            best = Some((t, side, (cu, cv)));
        }
    };

    check_slab(
        2,
        z1,
        GuiFreeformBoxSide::Top,
        0,
        (-hx, hx),
        spec.length_faces,
        1,
        (-hy, hy),
        spec.width_faces,
    );
    check_slab(
        2,
        z0,
        GuiFreeformBoxSide::Bottom,
        0,
        (-hx, hx),
        spec.length_faces,
        1,
        (-hy, hy),
        spec.width_faces,
    );
    check_slab(
        1,
        -hy,
        GuiFreeformBoxSide::Front,
        0,
        (-hx, hx),
        spec.length_faces,
        2,
        (z0, z1),
        spec.height_faces,
    );
    check_slab(
        1,
        hy,
        GuiFreeformBoxSide::Back,
        0,
        (-hx, hx),
        spec.length_faces,
        2,
        (z0, z1),
        spec.height_faces,
    );
    check_slab(
        0,
        -hx,
        GuiFreeformBoxSide::Left,
        1,
        (-hy, hy),
        spec.width_faces,
        2,
        (z0, z1),
        spec.height_faces,
    );
    check_slab(
        0,
        hx,
        GuiFreeformBoxSide::Right,
        1,
        (-hy, hy),
        spec.width_faces,
        2,
        (z0, z1),
        spec.height_faces,
    );
    best
}

fn cell_index(val: f64, range: (f64, f64), count: u32) -> u32 {
    let span = (range.1 - range.0).max(1e-9);
    let norm = ((val - range.0) / span).clamp(0.0, 0.999_999);
    let cells = count.max(1);
    (norm * cells as f64).floor() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};

    fn default_box() -> FreeformBoxSpec {
        FreeformBoxSpec {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: 7.5,
            width_cm: 5.0,
            height_cm: 2.5,
            length_faces: 2,
            width_faces: 2,
            height_faces: 2,
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
        }
    }

    #[test]
    fn ray_picks_top_and_front_faces_of_default_box() {
        let plane = SketchPlane::xy();
        let spec = default_box();
        let top_hit = intersect_ray_with_box([[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]], &plane, &spec);
        assert_eq!(top_hit.map(|(_, s, _)| s), Some(GuiFreeformBoxSide::Top));

        let front_hit =
            intersect_ray_with_box([[0.0, -10.0, 1.25], [0.0, 1.0, 0.0]], &plane, &spec);
        assert_eq!(
            front_hit.map(|(_, s, _)| s),
            Some(GuiFreeformBoxSide::Front)
        );

        let bottom_hit =
            intersect_ray_with_box([[0.0, 0.0, -10.0], [0.0, 0.0, 1.0]], &plane, &spec);
        assert_eq!(
            bottom_hit.map(|(_, s, _)| s),
            Some(GuiFreeformBoxSide::Bottom)
        );
    }
}
