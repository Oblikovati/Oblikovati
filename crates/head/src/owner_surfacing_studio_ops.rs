// SPDX-License-Identifier: GPL-2.0-only
//! Concrete Part-document operations for Advanced Surfacing Symmetry, Construction, and Transform
//! controls (M49 Section 5r; #4248, #4249).

use super::tools::next_surfacing_feature_name;
use crate::DesktopCommandNotice;
use oblikovati_gui::{GuiConstructionPlaneMode, GuiSymmetryPlanePreset};
use oblikovati_model::feature::mirror::{MirrorDefinition, MirrorRecipe};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::feature::work_axis::WorkAxisLine;
use oblikovati_model::feature::work_geometry::DatumLength;
use oblikovati_model::feature::{AuthoredFeature, FeatureId};
use oblikovati_model::surfacing::{
    ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid, ConstructionVectorAid,
    ObjectPivot, SymmetryPlane,
};

impl_desktop_owner! {
    pub(in crate::owner) fn set_studio_status(&mut self, message: impl Into<String>) {
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: message.into(),
        });
    }

    pub(super) fn append_construction_plane_datum(
        &mut self,
        plane: &ConstructionPlaneAid,
    ) -> Result<FeatureId, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "create construction plane: no active document".to_string())?;
        let definition = plane.to_work_plane_definition();
        let plane_name = plane.name.clone();
        let id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Create Construction Plane", |snapshot, ids| {
                let id = ids
                    .allocate_feature()
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                let feature = AuthoredFeature::datum(id, &plane_name, definition);
                snapshot
                    .work_geometry
                    .append(feature)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                snapshot
                    .work_geometry
                    .set_datum_visible(id, true)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                Ok::<_, oblikovati_api::Error>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.surfacing_studio.active_cplane_feature_id = Some(id);
        self.part_scenes.invalidate_presentation();
        Ok(id)
    }

    pub(super) fn create_construction_plane(
        &mut self,
        mode: GuiConstructionPlaneMode,
    ) -> Result<bool, String> {
        let name = self.construction_aids.next_plane_name();
        let pivot = self.surfacing_studio.pivot;
        let plane = match mode {
            GuiConstructionPlaneMode::World => ConstructionPlaneAid::world(name),
            GuiConstructionPlaneMode::View => {
                ConstructionPlaneAid::from_view(name, pivot.origin, pivot.x_axis, pivot.y_axis)?
            }
            GuiConstructionPlaneMode::Slice => {
                let end = [
                    pivot.origin[0] + pivot.x_axis[0],
                    pivot.origin[1] + pivot.x_axis[1],
                    pivot.origin[2] + pivot.x_axis[2],
                ];
                ConstructionPlaneAid::from_slice(
                    name,
                    pivot.origin,
                    end,
                    pivot.z_axis,
                    pivot.x_axis,
                )?
            }
            GuiConstructionPlaneMode::ThreePoint => {
                let pts = self.construction_aids.points();
                let (p1, p2, p3) = if pts.len() >= 3 {
                    let n = pts.len();
                    (pts[n - 3].position, pts[n - 2].position, pts[n - 1].position)
                } else {
                    (
                        pivot.origin,
                        [
                            pivot.origin[0] + pivot.x_axis[0],
                            pivot.origin[1] + pivot.x_axis[1],
                            pivot.origin[2] + pivot.x_axis[2],
                        ],
                        [
                            pivot.origin[0] + pivot.y_axis[0],
                            pivot.origin[1] + pivot.y_axis[1],
                            pivot.origin[2] + pivot.y_axis[2],
                        ],
                    )
                };
                ConstructionPlaneAid::from_three_points(name, p1, p2, p3)?
            }
            GuiConstructionPlaneMode::Geom => {
                let frame = self
                    .construction_aids
                    .active_plane()
                    .map(|p| p.frame)
                    .unwrap_or_else(oblikovati_model::sketch::SketchPlane::xy);
                ConstructionPlaneAid::from_sketch_plane(name, frame, ConstructionPlaneMode::Geom)
            }
        };
        let plane_name = plane.name.clone();
        let idx = self.construction_aids.add_plane(plane.clone());
        self.construction_aids.set_active_plane(Some(idx))?;
        self.append_construction_plane_datum(&plane)?;
        self.set_studio_status(format!(
            "Created construction plane '{plane_name}' ({}).",
            mode.label()
        ));
        Ok(true)
    }

    pub(super) fn promote_active_construction_plane(&mut self) -> Result<bool, String> {
        let plane = self
            .construction_aids
            .active_plane()
            .cloned()
            .ok_or_else(|| "promote construction plane: no active construction plane".to_string())?;
        self.append_construction_plane_datum(&plane)?;
        self.set_studio_status(format!("Promoted construction plane '{}'.", plane.name));
        Ok(true)
    }

    pub(super) fn set_symmetry_plane(
        &mut self,
        preset: GuiSymmetryPlanePreset,
    ) -> Result<bool, String> {
        let plane = match preset {
            GuiSymmetryPlanePreset::Xz => SymmetryPlane::world_xz(),
            GuiSymmetryPlanePreset::Yz => SymmetryPlane::world_yz(),
            GuiSymmetryPlanePreset::Xy => SymmetryPlane::world_xy(),
            GuiSymmetryPlanePreset::ActiveConstructionPlane => {
                let cplane = self.construction_aids.active_plane().ok_or_else(|| {
                    "align symmetry plane: no active construction plane".to_string()
                })?;
                let wp = cplane.to_work_plane_definition();
                SymmetryPlane::from_work_plane_definition(&wp)
                    .ok_or_else(|| "align symmetry plane: expected a fixed plane frame".to_string())?
                    .with_name(cplane.name.clone())
            }
        };
        let label = plane
            .name
            .clone()
            .unwrap_or_else(|| "Symmetry Plane".to_string());
        self.surfacing_studio.symmetry.set_plane(plane.clone());
        self.surfacing_studio
            .studio_shell
            .layers
            .set_symmetry_plane(plane);
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!("Symmetry plane set to {label}."));
        Ok(true)
    }

    pub(super) fn create_construction_point(&mut self) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "create construction point: no active document".to_string())?;
        let idx = self.construction_aids.points().len() + 1;
        let name = format!("CPoint{idx}");
        let pivot = self.surfacing_studio.pivot.origin;
        let offset = (idx.saturating_sub(1)) as f64 * 1.0;
        let position = [pivot[0] + offset, pivot[1], pivot[2]];
        self.construction_aids.add_point(ConstructionPointAid {
            name: name.clone(),
            position,
        });
        let coords = position.map(DatumLength::Constant);
        let point_name = name.clone();
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Create Construction Point", |snapshot, ids| {
                let id = ids
                    .allocate_feature()
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                let feature = AuthoredFeature::datum(id, &point_name, PartFeatureDefinition::Point(coords));
                snapshot
                    .work_geometry
                    .append(feature)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                snapshot
                    .work_geometry
                    .set_datum_visible(id, true)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                Ok::<_, oblikovati_api::Error>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!(
            "Created construction point {name} at ({:.2}, {:.2}, {:.2}).",
            position[0], position[1], position[2]
        ));
        Ok(true)
    }

    pub(super) fn create_construction_vector(&mut self) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "create construction vector: no active document".to_string())?;
        let idx = self.construction_aids.vectors().len() + 1;
        let name = format!("CVector{idx}");
        let pivot = self.surfacing_studio.pivot;
        let dir = pivot.z_axis;
        let end = [
            pivot.origin[0] + dir[0] * 5.0,
            pivot.origin[1] + dir[1] * 5.0,
            pivot.origin[2] + dir[2] * 5.0,
        ];
        let vector = ConstructionVectorAid::from_points(name.clone(), pivot.origin, end)?;
        self.construction_aids.add_vector(vector);
        let axis = WorkAxisLine::new(pivot.origin, dir).map_err(|cause| cause.to_string())?;
        let vec_name = name.clone();
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Create Construction Vector", |snapshot, ids| {
                let id = ids
                    .allocate_feature()
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                let feature =
                    AuthoredFeature::datum(id, &vec_name, PartFeatureDefinition::Axis(axis));
                snapshot
                    .work_geometry
                    .append(feature)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                snapshot
                    .work_geometry
                    .set_datum_visible(id, true)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                Ok::<_, oblikovati_api::Error>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!("Created construction vector {name}."));
        Ok(true)
    }

    pub(super) fn toggle_construction_plane_visibility(&mut self) -> Result<bool, String> {
        self.construction_aids.toggle_active_plane();
        let active_name = self
            .construction_aids
            .active_plane()
            .map(|plane| plane.name.clone());
        let visible = active_name.is_some();
        if let (Some(document), Some(id)) = (
            self.files.workspace().active_document(),
            self.surfacing_studio.active_cplane_feature_id,
        ) {
            let _ = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Toggle Construction Plane", |snapshot, _| {
                    let _ = snapshot.work_geometry.set_datum_visible(id, visible);
                    Ok::<_, oblikovati_api::Error>(())
                });
        }
        self.part_scenes.invalidate_presentation();
        match active_name {
            Some(name) => self.set_studio_status(format!("Construction plane '{name}' active.")),
            None => self.set_studio_status("Construction plane deactivated."),
        }
        Ok(true)
    }

    pub(super) fn set_surfacing_pivot(&mut self, origin: [f64; 3]) -> Result<bool, String> {
        if !origin.iter().all(|v| v.is_finite()) {
            return Err("set pivot: coordinates must be finite".to_string());
        }
        self.surfacing_studio.pivot = ObjectPivot::at(origin);
        self.surfacing_studio.show_pivot_marker = true;
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!(
            "Pivot set to ({:.2}, {:.2}, {:.2}).",
            origin[0], origin[1], origin[2]
        ));
        Ok(true)
    }

    pub(super) fn toggle_local_axes(&mut self) -> Result<bool, String> {
        let next = !self.surfacing_studio.local_axes_active;
        self.surfacing_studio.local_axes_active = next;
        self.surfacing_studio.show_pivot_marker = true;
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(if next {
            "Local transform axes enabled."
        } else {
            "World transform axes active."
        });
        Ok(true)
    }

    pub(super) fn realize_symmetric_geometry(&mut self) -> Result<bool, String> {
        if !self.surfacing_studio.symmetry.enabled {
            return Err(
                "realize mirror: enable Symmetric Modeling before realizing mirrored geometry"
                    .to_string(),
            );
        }
        let plane = SymmetryPlane::new(
            self.surfacing_studio.symmetry.plane.origin,
            self.surfacing_studio.symmetry.plane.normal,
        )?;
        let mut mirrored_name: Option<String> = None;
        if let Some(document) = self.files.workspace().active_document() {
            let target = {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                find_mirrorable_feature(
                    session.snapshot(),
                    session.selected_browser_feature(),
                    &plane,
                )
            };
            match target {
                Some(MirrorTarget::AssociativeFeature { id, mirror_name }) => {
                    let mirror_def = MirrorDefinition::new(MirrorRecipe::v1_features(
                        vec![id],
                        plane.origin,
                        plane.normal,
                    ))
                    .map_err(|cause| cause.to_string())?;
                    self.files
                        .commands(document)
                        .map_err(|cause| cause.to_string())?
                        .run("Realize Mirror", |snapshot, ids| {
                            snapshot
                                .create_mirrored_features(&mirror_name, mirror_def, ids)
                                .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                        })
                        .map_err(|cause| cause.to_string())?;
                    mirrored_name = Some(mirror_name);
                }
                Some(MirrorTarget::MirroredCurve { name, op }) => {
                    let definition = SurfacingFeatureDefinition::new(*op)?;
                    self.files
                        .commands(document)
                        .map_err(|cause| cause.to_string())?
                        .run("Realize Mirror", |snapshot, ids| {
                            snapshot
                                .create_surfacing_feature(&name, definition, ids)
                                .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                        })
                        .map_err(|cause| cause.to_string())?;
                    mirrored_name = Some(name);
                }
                None => {}
            }
        }
        self.surfacing_studio.symmetric_geometry_count += 1;
        self.part_scenes.invalidate_presentation();
        match mirrored_name {
            Some(name) => self.set_studio_status(format!(
                "Committed associative Mirror feature '{name}' across {}.",
                self.surfacing_studio
                    .symmetry
                    .plane
                    .name
                    .as_deref()
                    .unwrap_or("XZ Plane")
            )),
            None => self.set_studio_status(format!(
                "Symmetric geometry realized ({} total).",
                self.surfacing_studio.symmetric_geometry_count
            )),
        }
        Ok(true)
    }
}

enum MirrorTarget {
    AssociativeFeature {
        id: FeatureId,
        mirror_name: String,
    },
    MirroredCurve {
        name: String,
        op: Box<SurfacingOperation>,
    },
}

fn is_associative_mirror_source(feature: &AuthoredFeature<PartFeatureDefinition>) -> bool {
    if feature.suppressed() {
        return false;
    }
    match feature.definition() {
        PartFeatureDefinition::Surfacing(def) => {
            !matches!(def.operation(), SurfacingOperation::Curve3D { .. })
        }
        PartFeatureDefinition::SketchPrism(_)
        | PartFeatureDefinition::SketchRevolve(_)
        | PartFeatureDefinition::SketchLoft(_)
        | PartFeatureDefinition::SketchSweep(_)
        | PartFeatureDefinition::Freeform(_)
        | PartFeatureDefinition::Stitch(_)
        | PartFeatureDefinition::BoundaryPatch(_)
        | PartFeatureDefinition::RuledSurface(_)
        | PartFeatureDefinition::NonParametricBase(_) => true,
        _ => false,
    }
}

fn find_mirrorable_feature(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    selected: Option<FeatureId>,
    plane: &SymmetryPlane,
) -> Option<MirrorTarget> {
    let features = snapshot.work_geometry.features();
    if let Some(chosen) = selected
        .and_then(|id| {
            features
                .iter()
                .find(|f| f.id() == id && is_associative_mirror_source(f))
        })
        .or_else(|| {
            features
                .iter()
                .rev()
                .find(|f| is_associative_mirror_source(f))
        })
    {
        return Some(MirrorTarget::AssociativeFeature {
            id: chosen.id(),
            mirror_name: next_surfacing_feature_name(snapshot, "Mirror"),
        });
    }
    let curve_feat = features.iter().rev().find(|f| {
        !f.suppressed()
            && matches!(
                f.definition(),
                PartFeatureDefinition::Surfacing(def)
                    if matches!(def.operation(), SurfacingOperation::Curve3D { .. })
            )
    })?;
    let PartFeatureDefinition::Surfacing(def) = curve_feat.definition() else {
        return None;
    };
    let SurfacingOperation::Curve3D { kind, curve } = def.operation() else {
        return None;
    };
    let mut mirrored_curve = curve.clone();
    for pt in &mut mirrored_curve.control_points {
        *pt = plane.mirror_point(*pt);
    }
    Some(MirrorTarget::MirroredCurve {
        name: next_surfacing_feature_name(snapshot, "MirrorCurve"),
        op: Box::new(SurfacingOperation::Curve3D {
            kind: *kind,
            curve: mirrored_curve,
        }),
    })
}
