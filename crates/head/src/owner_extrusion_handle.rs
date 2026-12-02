// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_gui::{GuiExtrudeDirection, GuiExtrudePreview};
use oblikovati_martensite::{PrismFaceRole, PrismPresentation};
use oblikovati_model::history::DocumentSnapshot;

/// Primary (and optional opposing) 3D extrusion direction axes for viewport arrow gizmos (#4193).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::owner) struct ExtrudeHandleAxes {
    pub primary: [[f64; 3]; 2],
    pub secondary: Option<[[f64; 3]; 2]>,
}

pub(super) fn handle_axis(
    presentation: &PrismPresentation,
    snapshot: &DocumentSnapshot,
    draft: &GuiExtrudePreview,
) -> Option<ExtrudeHandleAxes> {
    let start = cap_center(presentation, PrismFaceRole::Start)?;
    let end = cap_center(presentation, PrismFaceRole::End)?;
    let offset = match draft.direction {
        GuiExtrudeDirection::Positive | GuiExtrudeDirection::Negative => 0.,
        GuiExtrudeDirection::Symmetric => 0.5,
        GuiExtrudeDirection::Asymmetric => {
            let evaluate =
                |value| oblikovati_automation::evaluated_extrude_distance(snapshot, value).ok();
            let a = evaluate(&draft.distance)?;
            let b = evaluate(draft.second_distance.as_ref()?)?;
            if a + b <= 0. {
                return None;
            }
            b / (a + b)
        }
    };
    let origin = std::array::from_fn(|i| start[i] + offset * (end[i] - start[i]));
    let secondary = matches!(
        draft.direction,
        GuiExtrudeDirection::Symmetric | GuiExtrudeDirection::Asymmetric
    )
    .then_some([origin, start]);
    Some(ExtrudeHandleAxes {
        primary: [origin, end],
        secondary,
    })
}

/// Fallback 3D direction axes computed directly from sketch plane and draft distances for
/// extended previews (Join/Cut/Intersect/Taper) where no standalone prism caps exist (#4193).
pub(super) fn fallback_handle_axes(
    snapshot: &DocumentSnapshot,
    draft: &GuiExtrudePreview,
) -> Option<ExtrudeHandleAxes> {
    let plane = snapshot.resolve_sketch_plane(draft.sketch).ok()?;
    let origin = plane.to_model([0., 0.]).ok()?;
    let normal = plane.normal();
    let dist_a =
        oblikovati_automation::evaluated_extrude_distance(snapshot, &draft.distance).ok()?;
    if !dist_a.is_finite() || dist_a <= 0. {
        return None;
    }
    let tip = |signed: f64| std::array::from_fn(|i| origin[i] + normal[i] * signed);
    match draft.direction {
        GuiExtrudeDirection::Positive => Some(ExtrudeHandleAxes {
            primary: [origin, tip(dist_a)],
            secondary: None,
        }),
        GuiExtrudeDirection::Negative => Some(ExtrudeHandleAxes {
            primary: [origin, tip(-dist_a)],
            secondary: None,
        }),
        GuiExtrudeDirection::Symmetric => Some(ExtrudeHandleAxes {
            primary: [origin, tip(dist_a * 0.5)],
            secondary: Some([origin, tip(-dist_a * 0.5)]),
        }),
        GuiExtrudeDirection::Asymmetric => {
            let dist_b = oblikovati_automation::evaluated_extrude_distance(
                snapshot,
                draft.second_distance.as_deref()?,
            )
            .ok()?;
            if !dist_b.is_finite() || dist_b <= 0. {
                return None;
            }
            Some(ExtrudeHandleAxes {
                primary: [origin, tip(dist_a)],
                secondary: Some([origin, tip(-dist_b)]),
            })
        }
    }
}

fn cap_center(presentation: &PrismPresentation, role: PrismFaceRole) -> Option<[f64; 3]> {
    let face = presentation.faces.iter().find(|face| face.role == role)?;
    let (lo, hi) = face.triangles.iter().flatten().fold(
        ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]),
        |(lo, hi), point| {
            (
                std::array::from_fn(|i| lo[i].min(point[i])),
                std::array::from_fn(|i| hi[i].max(point[i])),
            )
        },
    );
    let center = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
    center
        .iter()
        .all(|value| value.is_finite())
        .then_some(center)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_martensite::PrismFaceMesh;
    use oblikovati_model::{
        document_sketch::DocumentSketchId, parameter::ParameterCollection, units::UnitsOfMeasure,
    };

    fn empty_snapshot() -> DocumentSnapshot {
        DocumentSnapshot {
            assembly: None,
            drawing: None,
            model_states: None,
            ipart_factory: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Vec::new(),
            part_design_views: None,
            work_geometry: Default::default(),
            assets: Default::default(),
            sketch_settings: None,
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            parameters: ParameterCollection::new(UnitsOfMeasure::default()),
            properties: Default::default(),
        }
    }

    fn sample_prism(start_z: f64, end_z: f64) -> PrismPresentation {
        PrismPresentation {
            faces: vec![
                PrismFaceMesh {
                    role: PrismFaceRole::Start,
                    triangles: vec![[[0., 0., start_z], [2., 0., start_z], [2., 2., start_z]]],
                    normals: Vec::new(),
                },
                PrismFaceMesh {
                    role: PrismFaceRole::End,
                    triangles: vec![[[0., 0., end_z], [2., 0., end_z], [2., 2., end_z]]],
                    normals: Vec::new(),
                },
            ],
        }
    }

    fn draft(
        direction: GuiExtrudeDirection,
        distance: &str,
        second: Option<&str>,
    ) -> GuiExtrudePreview {
        GuiExtrudePreview {
            generation: Some(1),
            document: 1,
            sketch: DocumentSketchId(1),
            profile: 0,
            additional_profiles: Vec::new(),
            distance: distance.into(),
            second_distance: second.map(str::to_owned),
            direction,
            operation: None,
            target_body: None,
            reference_extent: None,
            flip_side_to_cut: false,
            taper: None,
        }
    }

    #[test]
    fn handle_axis_updates_for_positive_flip_symmetric_and_asymmetric() {
        let snapshot = empty_snapshot();
        let pos = handle_axis(
            &sample_prism(0., 2.),
            &snapshot,
            &draft(GuiExtrudeDirection::Positive, "2 cm", None),
        )
        .unwrap();
        assert_eq!(pos.primary, [[1., 1., 0.], [1., 1., 2.]]);
        assert_eq!(pos.secondary, None);

        let neg = handle_axis(
            &sample_prism(0., -2.),
            &snapshot,
            &draft(GuiExtrudeDirection::Negative, "2 cm", None),
        )
        .unwrap();
        assert_eq!(neg.primary, [[1., 1., 0.], [1., 1., -2.]]);
        assert_eq!(neg.secondary, None);

        let sym = handle_axis(
            &sample_prism(-1., 1.),
            &snapshot,
            &draft(GuiExtrudeDirection::Symmetric, "2 cm", None),
        )
        .unwrap();
        assert_eq!(sym.primary, [[1., 1., 0.], [1., 1., 1.]]);
        assert_eq!(sym.secondary, Some([[1., 1., 0.], [1., 1., -1.]]));

        let asym = handle_axis(
            &sample_prism(-1., 3.),
            &snapshot,
            &draft(GuiExtrudeDirection::Asymmetric, "3 cm", Some("1 cm")),
        )
        .unwrap();
        assert_eq!(asym.primary, [[1., 1., 0.], [1., 1., 3.]]);
        assert_eq!(asym.secondary, Some([[1., 1., 0.], [1., 1., -1.]]));
    }
}
