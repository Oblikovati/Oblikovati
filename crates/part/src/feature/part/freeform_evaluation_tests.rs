// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a freeform body before and after a change of its cage (#4405).
use super::*;
use crate::feature::freeform::{
    FreeformBoxSpec, FreeformCylinderSpec, FreeformPlaneSpec, FreeformPrimitive,
    FreeformQuadballSpec, FreeformRecipe, FreeformSphereSpec, FreeformTorusSpec,
};

fn form(primitive: FreeformPrimitive) -> ResolvedFreeform {
    let recipe = FreeformRecipe {
        version: crate::feature::freeform::FORM_VERSION,
        finished: true,
        primitives: vec![primitive],
        thickens: Vec::new(),
    };
    let plane = crate::feature::work_plane::WorkPlaneOrigin::XY;
    let form = FreeformDefinition::from_recipe(recipe).unwrap();
    let resolved = form.resolve(
        |_| Ok(SketchPlane::from_origin(plane)),
        |_| Err("no axis".into()),
    );
    resolved.unwrap()
}

/// A cylinder was exact before its first change, and then it got smaller by 4.9 mm.
#[test]
fn a_change_that_moves_no_point_keeps_the_shape_of_each_primitive() {
    use FreeformPrimitive as P;
    let same_place = FreeformCageEdits {
        level: 1,
        vertex_offsets: [(0, [0.0; 3])].into(),
        edge_creases: Default::default(),
    };
    for primitive in [
        P::Box(FreeformBoxSpec::default()),
        P::Sphere(FreeformSphereSpec::default()),
        P::Cylinder(FreeformCylinderSpec::default()),
        P::Torus(FreeformTorusSpec::default()),
        P::Quadball(FreeformQuadballSpec::default()),
        P::Plane(FreeformPlaneSpec::default()),
    ] {
        let is_closed = !matches!(primitive, P::Plane(_));
        let form = form(primitive.clone());
        let body = |edits| {
            let surface = subdivided_form(&form, edits).unwrap();
            surface.build_body_model().unwrap()
        };
        let before = body(None);
        assert_eq!(before, body(Some(&same_place)), "{primitive:?}");
        assert_eq!(before.solid, is_closed, "{primitive:?}");
        let cage = form_cage(&form).unwrap();
        let has_corners = !matches!(primitive, P::Plane(_) | P::Torus(_));
        // A division makes one face at each corner of a face.
        let faces = cage.faces.iter();
        let faces = faces.map(|face| if has_corners { face.len() } else { 1 });
        assert_eq!(before.faces.len(), faces.sum::<usize>(), "{primitive:?}");
    }
}
