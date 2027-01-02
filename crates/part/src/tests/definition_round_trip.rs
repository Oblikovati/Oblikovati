// SPDX-License-Identifier: GPL-2.0-only
//! A native body goes to a definition and back without a change of its faces or its volume.
use crate::kernel::{
    body_queries::shape_to_brep_model,
    export::{ExportFormat, StepSchema, encode_shapes},
    step_bodies::read_step_bodies,
    transient_brep::{build_model_definition_shape, certify_shape},
};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICommon, BRepAlgoAPICut};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{GeomCurve, GeomEllipse};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis1, Axis2, Direction3, Ellipse3, Point3, Transform3, Vector3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCone, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
    BRepPrimAPIMakePrism, BRepPrimAPIMakeRevol, BRepPrimAPIMakeSphere, BRepPrimAPIMakeTorus,
};
use martensite_tktopalgo::{
    brep_builder_api::{
        BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape,
        BRepBuilderAPIMakeWire, BRepBuilderAPINurbsConvert, BRepBuilderAPITransform,
    },
    brep_gprop::BRepGProp,
};

const VOLUME_RATIO: f64 = 1.0e-5; // tol:quadrature — relative error of the volume integral over rational edges

/// A frame whose X direction is not the one that the builder takes from the main axis.
fn turned_frame() -> Axis2 {
    let main = Direction3::new(1.0, 2.0, 3.0).unwrap();
    let across = Direction3::new(3.0, 0.0, -1.0).unwrap();
    Axis2::with_x_direction(Point3::new(0.5, -0.25, 1.0), main, across).unwrap()
}

fn cylinder() -> Shape {
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(turned_frame(), 1.0, 3.0);
    Shape::from(maker.solid().unwrap())
}

fn slab(from: [f64; 3], to: [f64; 3]) -> Shape {
    let corner = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
    let mut maker = BRepPrimAPIMakeBox::from_points(corner(from), corner(to)).unwrap();
    Shape::from(maker.solid().unwrap())
}

/// A flat face with an elliptical edge; its sweeps have no analytic surface kind.
fn elliptical_face(center: [f64; 3]) -> Shape {
    let across = Direction3::new(0.0, 1.0, 0.0).unwrap();
    let frame = Axis2::new(Point3::new(center[0], center[1], center[2]), across).unwrap();
    let ellipse = GeomEllipse::from_elips(Ellipse3::new(frame, 1.0, 0.5).unwrap());
    let curve: Handle<dyn GeomCurve> = Handle::new(ellipse).cast();
    let edge = BRepBuilderAPIMakeEdge::from_curve(&curve).unwrap().edge();
    let mut wire = BRepBuilderAPIMakeWire::new();
    wire.add_edge(&edge.unwrap()).unwrap();
    let face = BRepBuilderAPIMakeFace::from_wire(&wire.wire().unwrap(), true).unwrap();
    face.face().unwrap().into()
}

fn swept_solids() -> [(&'static str, Shape); 2] {
    let along = Vector3::new(0.5, 2.0, 0.0);
    let mut prism =
        BRepPrimAPIMakePrism::new(&elliptical_face([0.0; 3]), along, true, true).unwrap();
    let axis = Axis1::new(Point3::default(), Direction3::new(0.0, 0.0, 1.0).unwrap());
    let mut ring =
        BRepPrimAPIMakeRevol::full(&elliptical_face([3.0, 0.0, 0.0]), axis, true).unwrap();
    [
        ("elliptical prism", prism.shape().unwrap().clone()),
        ("elliptical ring", ring.shape().unwrap().clone()),
    ]
}

fn curved_solids() -> Vec<(&'static str, Shape)> {
    let frame = turned_frame();
    let mut cone = BRepPrimAPIMakeCone::with_axes(frame, 2.0, 0.5, 3.0).unwrap();
    let mut sphere = BRepPrimAPIMakeSphere::with_axis(frame, 1.5).unwrap();
    let mut torus = BRepPrimAPIMakeTorus::with_axes(frame, 2.0, 0.5).unwrap();
    let slab = slab([-0.4, -9.0, -9.0], [9.0, 0.3, 9.0]);
    let sphere = Shape::from(sphere.solid().unwrap());
    let quarter = BRepAlgoAPICommon::from_shapes(&sphere, &slab).unwrap();
    let oblique = BRepAlgoAPICut::from_shapes(&cylinder(), &slab).unwrap();
    let mut nurbs = BRepBuilderAPINurbsConvert::with_shape(&cylinder(), true).unwrap();
    let mut mirror = Transform3::default();
    mirror.set_mirror_plane(turned_frame());
    let mut mirrored =
        BRepBuilderAPITransform::with_shape(&cylinder(), mirror, true, false).unwrap();
    vec![
        ("cylinder", cylinder()),
        ("cone", cone.solid().unwrap().into()),
        ("torus", torus.solid().unwrap().into()),
        ("cut sphere", quarter.shape().to_shape()),
        ("oblique cylinder", oblique.shape().to_shape()),
        ("NURBS cylinder", nurbs.shape().unwrap().clone()),
        ("mirrored cylinder", mirrored.shape().unwrap().clone()),
        ("sphere", sphere),
    ]
}

fn volume(shape: &Shape) -> f64 {
    let mut properties = GProps::default();
    BRepGProp::volume_properties(shape, &mut properties, true, false, false).unwrap();
    properties.mass()
}

fn assert_round_trip(label: &str, shape: &Shape) {
    let definition = shape_to_brep_model(shape, true, false).expect(label);
    let rebuilt = build_model_definition_shape(&definition)
        .expect(label)
        .shape;
    certify_shape(&rebuilt, label).unwrap();
    let (actual, expected) = (volume(&rebuilt), volume(shape));
    let error = (actual - expected).abs() / expected;
    assert!(
        error < VOLUME_RATIO,
        "{label}: {actual}, expected {expected}"
    );
    let again = shape_to_brep_model(&rebuilt, true, false).expect(label);
    let kinds = |model: &crate::feature::non_parametric_base::BrepBodyModel| {
        let faces = model.faces.iter().map(|face| face.surface.kind.clone());
        faces.collect::<Vec<_>>()
    };
    assert_eq!(kinds(&again), kinds(&definition), "{label}");
}

#[test]
fn a_curved_solid_survives_its_definition() {
    for (label, shape) in curved_solids().into_iter().chain(swept_solids()) {
        assert_round_trip(label, &shape);
    }
}

#[test]
fn a_curved_step_solid_survives_its_definition() {
    let step = ExportFormat::Step {
        schema: StepSchema::Ap214,
    };
    let folder = tempfile::tempdir().unwrap();
    for (label, shape) in curved_solids().into_iter().chain(swept_solids()) {
        let encoded = encode_shapes(&[&shape], step, label).expect(label);
        let path = folder.path().join("solid.step");
        std::fs::write(&path, encoded.bytes).unwrap();
        let bodies = read_step_bodies(label, &std::fs::read(&path).unwrap()).expect(label);
        assert_round_trip(label, &bodies[0].shape);
    }
}

/// Two disjoint solids and one void, in the single lump that older documents hold.
#[test]
fn a_lump_with_several_shells_finds_its_voids() {
    let outer = slab([0.0; 3], [4.0; 3]);
    let inner = slab([1.0; 3], [2.0; 3]);
    let apart = slab([9.0, 0.0, 0.0], [10.0, 1.0, 1.0]);
    let mut joined = shape_to_brep_model(&outer, true, false).unwrap();
    for solid in [&inner, &apart] {
        append(
            &mut joined,
            shape_to_brep_model(solid, true, false).unwrap(),
        );
    }
    let rebuilt = build_model_definition_shape(&joined).unwrap().shape;
    certify_shape(&rebuilt, "lump").unwrap();
    assert!((volume(&rebuilt) - 64.0).abs() < 64.0 * VOLUME_RATIO);
    let lumps = shape_to_brep_model(&rebuilt, true, false).unwrap().lumps;
    let mut shells: Vec<usize> = lumps.iter().map(|lump| lump.shells.len()).collect();
    shells.sort_unstable();
    assert_eq!(shells, [1, 2]);
}

fn append(
    joined: &mut crate::feature::non_parametric_base::BrepBodyModel,
    mut other: crate::feature::non_parametric_base::BrepBodyModel,
) {
    let shift = |index: &mut i32, by: usize| *index += i32::try_from(by).unwrap();
    for edge in &mut other.edges {
        shift(&mut edge.start_vertex, joined.vertices.len());
        shift(&mut edge.end_vertex, joined.vertices.len());
    }
    let uses = other.faces.iter_mut().flat_map(|face| &mut face.loops);
    uses.flat_map(|lp| &mut lp.uses)
        .for_each(|u| shift(&mut u.edge, joined.edges.len()));
    let mut shell = other.lumps.remove(0).shells.remove(0);
    shell
        .faces
        .iter_mut()
        .for_each(|face| shift(face, joined.faces.len()));
    joined.lumps[0].shells.push(shell);
    joined.vertices.append(&mut other.vertices);
    joined.edges.append(&mut other.edges);
    joined.faces.append(&mut other.faces);
}
