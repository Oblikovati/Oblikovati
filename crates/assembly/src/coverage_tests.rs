// SPDX-License-Identifier: GPL-2.0-only
//! Focused unit tests for the constraint solver, recipes, and tools.

use crate::assembly::{AssemblyRelationshipKind as K, AssemblyRelationshipRecipe as Rel, *};
use crate::assembly_constraint::{AssemblyConstraintRef as R, solver as cs, *};
use crate::slices::{AssemblyCommandKind as Cmd, AssemblyCommandSlice as Slice};
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken as Tok, InteractiveTool, PanelValue as PV,
    ToolLaunchMode as Mode, ToolPick as Pick, ToolStepOutcome as Out,
};
use oblikovati_foundation::{Dimension, FeatureId, Quantity};
use std::slice::from_ref;

const ID16: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

fn rel(id: u64, kind: K, offset: f64) -> Rel {
    let mut r = Rel::default();
    (r.id, r.kind, r.offset) = (id, kind, offset);
    r.name = format!("{kind:?}:{id}");
    r
}

fn start(kind: Cmd, mode: Mode) -> Box<dyn InteractiveTool> {
    Slice::new(kind).start_tool(mode).into_option().unwrap()
}

#[test]
fn constraint_solver_all_modes_and_conflicts() {
    use K::*;
    let mut base = ID16;
    (base[3], base[7], base[11]) = (10., 20., 30.);
    let solve = |m: &[f64; 16], r: &Rel| cs::solve_occurrence_transform(m, r, "A:1");
    let sin = cs::solve_occurrence_transform_in_assembly;
    let conflict = |ex: &[Rel], c: &Rel| cs::detect_relationship_conflict(ex, c).is_some();

    let mut sup = rel(1, Mate, 5.0);
    sup.suppressed = true;
    assert_eq!(solve(&base, &sup), base);
    assert_eq!(sin(&[], &base, &sup, "A:1"), base);

    let op = |o: &str, p: &str| R::OccurrenceOriginPlane {
        occurrence: o.into(),
        plane: p.into(),
    };
    let mut mate_xz = rel(2, Mate, 4.0);
    mate_xz.references = vec![op("A:1", "XZ Plane")];
    assert_eq!(solve(&base, &mate_xz)[7], 16.0);
    assert_eq!(sin(&[], &base, &mate_xz, "A:1")[7], 16.0);
    assert_eq!(solve(&base, &rel(3, Flush, 6.0))[11], 36.0);

    let mut ucs_f = rel(4, Flush, 7.0);
    ucs_f.references = vec![op("M:1", "UCS1 YZ"), op("X:1", "UCS1 YZ")];
    let mut m_occ = AssemblyOccurrenceRecipe::default();
    (m_occ.name, m_occ.transform) = ("M:1".into(), base.to_vec());
    assert_eq!(sin(&[m_occ], &base, &ucs_f, "M:1")[3], 7.0);

    let mut ang = rel(5, Angle, 120.0);
    ang.limits.min_enabled = true;
    (ang.limits.max_enabled, ang.limits.max_value) = (true, 90.0);
    let a0 = solve(&ID16, &ang);
    assert!(a0[0].abs() < 1e-9 && (a0[4] - 1.0).abs() < 1e-9);
    (ang.limits.max_enabled, ang.offset, ang.solution) = (false, 0.0, 1);
    assert!((solve(&ID16, &ang)[4] - 1.5_f64.to_radians().sin()).abs() < 1e-9);
    (ang.limits.use_resting, ang.solution) = (true, 2);
    let edge = |start, end| R::OccurrenceStraightEdge {
        occurrence: "A".into(),
        edge_id: "E".into(),
        start,
        end,
    };
    let p_xy = R::AssemblyOriginPlane("XY".into());
    ang.references = vec![p_xy.clone(), p_xy, edge([0.; 3], [5., 0., 0.])];
    let a2 = solve(&ID16, &ang);
    assert!((a2[0] - 1.0).abs() < 1e-9 && (a2[9] - 3.0_f64.to_radians().sin()).abs() < 1e-9);
    ang.references[2] = edge([1.; 3], [1.; 3]);
    assert!((solve(&ID16, &ang)[4] - 3.0_f64.to_radians().sin()).abs() < 1e-9);

    let mut tan = rel(6, Tangent, 2.0);
    assert_eq!(solve(&base, &tan)[3], -2.0);
    tan.solution = 1;
    assert_eq!(solve(&base, &tan)[3], 22.0);

    let mut ins = rel(7, Insert, 3.0);
    let i0 = solve(&base, &ins);
    assert_eq!((i0[3], i0[7], i0[11], i0[5]), (0.0, 0.0, 5.0, 1.0));
    ins.solution = 1;
    let i1 = solve(&base, &ins);
    assert_eq!((i1[11], i1[5], i1[10]), (-5.0, -1.0, -1.0));

    let mut sym = rel(8, Symmetry, 0.0);
    assert_eq!(solve(&base, &sym)[3], -40.0);
    sym.solution = 1;
    let c = R::AssemblyOriginCenterPoint;
    let wp = R::AssemblyWorkPlane {
        name: "WP1".into(),
        offset_mm: 25.0,
    };
    sym.references = vec![c.clone(), c, wp];
    assert_eq!(solve(&base, &sym)[3], 14.0);
    assert_eq!(solve(&base, &rel(9, Rotation, 1.0)), base);

    let mut bad = rel(10, Mate, 0.0);
    bad.inconsistent = true;
    let (ri, rr, rm) = (rel(11, Insert, 0.), rel(12, Rigid, 0.), rel(13, Mate, 0.));
    assert!(!conflict(from_ref(&ri), &sup) && conflict(&[], &bad));
    assert!(conflict(from_ref(&ri), &rel(14, Tangent, 0.)));
    assert!(conflict(&[ri], &rel(15, Transitional, 0.)));
    assert!(conflict(from_ref(&rr), &rel(16, Angle, 0.)));
    assert!(conflict(from_ref(&rm), &rel(17, Tangent, 2.)));
    assert!(!conflict(&[rm], &rel(18, Flush, 1.)));
}

#[test]
fn occurrence_recipes_refuse_bad_placements() {
    let mk = |n: &str, c: &str, tf: Vec<f64>, v: bool| {
        let mut o = AssemblyOccurrenceRecipe::default();
        (o.name, o.component, o.transform, o.virtual_) = (n.into(), c.into(), tf, v);
        o
    };
    let mut recs = vec![mk("A:1", "a.opd", vec![], false)];
    recs.push(mk("A:2", "a.opd", ID16.to_vec(), false));
    recs.push(mk("V:1", "v.opd", vec![], true));
    assign_open_occurrence_ids(&mut recs).unwrap();
    assert!(assign_open_occurrence_ids(&mut recs).is_err());
    assert_eq!(recs[0].placement().unwrap().cells, ID16);
    assert_eq!(recs[1].placement().unwrap().cells, ID16);

    let mut bad = mk("B:1", "", vec![1.0], false);
    assert!(bad.validate().is_err());
    bad.transform = vec![f64::NAN; 16];
    assert!(bad.placement().is_err());
    bad.transform.clear();
    bad.child_transforms.insert("sub".into(), vec![]);
    assert!(bad.validate().is_err());
    bad.child_transforms.insert("sub".into(), ID16.to_vec());
    bad.opacity = 0.5;
    assert!(bad.validate().is_ok());
    assert!(serde_json::to_string(&bad).unwrap().contains("0.5"));
}

#[test]
fn constraint_refs_limits_and_interactive_tool() {
    let center = R::OccurrenceOriginCenterPoint {
        occurrence: "A".into(),
    };
    assert_eq!(center.occurrence_name(), Some("A"));
    assert_eq!(R::AssemblyOriginCenterPoint.occurrence_name(), None);

    let mut inv = AssemblyRelationshipLimits::default();
    (inv.min_enabled, inv.min_value) = (true, 20.0);
    (inv.max_enabled, inv.max_value) = (true, 10.0);
    assert!(!inv.is_default() && inv.any_enabled());
    let rej = |o| matches!(o, Out::Rejected { .. });
    let cont = |o| matches!(o, Out::Continue { .. });
    let done = |o| matches!(o, Out::Committed { .. });
    let kw = |s: &str| Tok::Keyword(s.into());
    let target_id = FeatureId::new(7).unwrap();
    let mut xf = start(Cmd::Transform, Mode::Edit { target_id });
    assert_eq!(xf.command_id(), "Assembly.Transform");
    assert!(xf.dimension_input_focused() && xf.options() == ["DONE"]);
    assert!(xf.panel_spec().title.starts_with("Edit ") && rej(xf.on_enter()));
    assert!(rej(xf.on_panel_edit("?", PV::Toggle(true))));
    assert!(rej(xf.on_panel_edit("offset", PV::Toggle(true))));
    let q = PV::Quantity(Quantity::new(2., Dimension::Length));
    assert!(cont(xf.on_panel_edit("offset", q)));
    assert!(rej(xf.on_command_token(&Tok::Value(f64::NAN))));
    assert!(cont(xf.on_command_token(&Tok::Value(12.5))) && xf.prompt().contains("12.5"));
    assert!(rej(xf.on_command_token(&kw("BAD"))));
    let cc = Tok::Coord(CommandCoord::default());
    assert!(cont(xf.on_command_token(&cc)));
    assert!(cont(xf.on_viewport_pick(Pick::Point2D([4., 5.]))));
    assert!(done(xf.on_command_token(&kw("DONE"))));
    assert!(matches!(xf.on_escape(), Out::Cancelled { .. }));
    let mut pl = start(Cmd::Place, Mode::Create);
    assert!(!pl.dimension_input_focused());
    assert!(cont(pl.on_command_token(&kw("ground"))));
    assert!(cont(pl.on_command_token(&Tok::Value(5.0))));
    assert!(cont(pl.on_panel_edit("grounded", PV::Toggle(true))));
    let (id, role) = ("1".into(), "body".into());
    assert!(cont(pl.on_viewport_pick(Pick::Entity { id, role })));
    let mut lf = start(Cmd::LoadFull, Mode::Create);
    assert!(done(lf.on_command_token(&kw("OK"))));
}
