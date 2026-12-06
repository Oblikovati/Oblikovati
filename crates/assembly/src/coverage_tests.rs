// SPDX-License-Identifier: GPL-2.0-only
//! Focused unit tests for constraint/joint solvers, recipes, patterns, BOM, and tools.

use crate::assembly::{AssemblyRelationshipKind as K, AssemblyRelationshipRecipe as Rel, *};
use crate::assembly_bom::*;
use crate::assembly_constraint::{
    self as ac, AssemblyConstraintRef as R, AssemblyConstraintUnit as U, solver as cs, *,
};
use crate::assembly_joint::{solver as js, *};
use crate::assembly_pattern::*;
use crate::slices::{AssemblyCommandKind as Cmd, AssemblyCommandSlice as Slice};
use oblikovati_api::types::Matrix;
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
    r.name = format!("{}:{id}", kind.name_prefix());
    r
}

fn jrel(id: u64, kind: K, a: &str, pa: [f64; 3], b: &str, pb: [f64; 3]) -> Rel {
    let first_origin = Some(JointOriginRef::corner(a, pa));
    let second_origin = Some(JointOriginRef::corner(b, pb));
    let jr = AssemblyJointRecipe {
        first_origin,
        second_origin,
        ..Default::default()
    };
    Rel {
        joint: Some(jr),
        ..rel(id, kind, 0.0)
    }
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
fn joint_domain_limits_labels_expressions_and_solver() {
    use AssemblyJointType::{self as JT, *};
    use JointDriveParameter::*;
    for jt in JT::ALL {
        let exp = if jt == Automatic { Rigid } else { jt };
        assert!(jt.icon_name().starts_with("joint-"));
        assert_eq!(JT::from_label(&format!(" {} ", jt.label())), Some(jt));
        assert_eq!(jt.supports_modify(), !matches!(jt, Ball | Automatic));
        assert_eq!(jt.supports_lock_protect(), !matches!(jt, Rigid | Automatic));
        assert_eq!(JT::from_kind(jt.resolved_kind()), Some(exp));
    }
    assert!(JT::from_label("?").is_none() && JT::from_kind(K::Mate).is_none());
    assert!(Angular.label() == "Angular" && Linear.label() == "Linear");
    assert!(Angular.unit() == U::Degrees && Linear.unit() == U::Millimeters);

    let mut lim = AssemblyJointLimits::default();
    assert!(!lim.any_enabled() && lim.is_angular_within_limits(999.0));
    (lim.angular_start_enabled, lim.linear_start_enabled) = (true, true);
    assert!(lim.any_enabled());
    lim.normalize_on_commit(K::Rigid);
    assert!(!lim.any_enabled());

    let mut cyl = AssemblyJointLimits::default();
    (cyl.angular_start_enabled, cyl.angular_end_enabled) = (true, true);
    (cyl.angular_end_deg, cyl.angular_current_deg) = (30., 60.);
    (cyl.linear_start_mm, cyl.linear_end_enabled) = (5., true);
    (cyl.linear_end_mm, cyl.linear_current_mm) = (20., 20.);
    cyl.normalize_on_commit(K::Cylindrical);
    assert_eq!((cyl.angular_current_deg, cyl.linear_start_mm), (30., 0.));
    assert_eq!(cyl.linear_current_mm, 0.0);
    (cyl.angular_end_enabled, cyl.linear_end_enabled) = (false, false);
    cyl.normalize_on_commit(K::Cylindrical);
    assert_eq!((cyl.angular_start_deg, cyl.linear_end_mm), (0.0, 0.0));

    let fl = format_joint_browser_label;
    let mut r = rel(1, K::Rotational, 0.0);
    assert_eq!(fl(&r), "Rotational:1");
    r.offset = 2.5;
    assert_eq!(fl(&r), "Rotational:1 (2.500 mm)");
    r.limits.min_enabled = true;
    assert_eq!(fl(&r), "Rotational:1 (2.500 mm, +/-)");
    r.offset = 0.0;
    assert_eq!(fl(&r), "Rotational:1 (+/-)");
    assert_eq!(format_joint_mm(-1e-12), "0.000 mm");
    assert_eq!(format_joint_deg(-1e-12), "0.00 deg");
    assert_eq!(format_joint_deg(12.345), "12.35 deg");
    let pj = |s| parse_joint_expression(s, U::Millimeters);
    assert_eq!(pj("10 mm - 3 mm"), Ok(7.0));
    assert!([" ", "bad + 1", "mm", "NaN"].iter().all(|s| pj(s).is_err()));

    let empty = rel(1, K::Rigid, 0.0);
    let no_orig = Rel {
        joint: Some(Default::default()),
        ..empty.clone()
    };
    assert_eq!(js::solve_joint_transform(&empty, ID16, ID16, false), ID16);
    assert_eq!(js::solve_joint_transform(&no_orig, ID16, ID16, true), ID16);
    assert!(js::joint_occurrences(&empty).is_none());
    assert!(!js::same_occurrence_pair(&empty, &empty));

    let (pa, pb) = ([1., 0., 2.], [5., 0., 2.]);
    let mut j1 = jrel(10, K::Rotational, "A:1", pa, "B:1", pb);
    j1.offset = 3.0;
    let jr = j1.joint.as_mut().unwrap();
    (jr.align_flip, jr.connect_flip, jr.limits.linear_current_mm) = (true, true, 1.0);
    let m1 = js::solve_joint_transform(&j1, ID16, ID16, true);
    assert!(m1[0].abs() < 1e-9 && (m1[4] - 1.0).abs() < 1e-9 && (m1[10] + 1.0).abs() < 1e-9);

    let j2 = jrel(11, K::Slider, "B:1", pb, "A:1", pa);
    let j3 = jrel(12, K::Rigid, "B:1", pb, "C:1", [0.; 3]);
    let s1 = from_ref(&j1);
    assert!(js::same_occurrence_pair(&j1, &j2));
    assert!(js::has_existing_joint_between(s1, "B:1", "A:1", None));
    assert!(!js::has_existing_joint_between(s1, "B:1", "A:1", Some(10)));
    assert!(js::detect_joint_conflict(&[j1.clone(), j3.clone(), empty.clone()], &j2).is_none());
    let mut j2r = j2;
    j2r.kind = K::Rigid;
    assert!(js::detect_joint_conflict(s1, &j2r).is_some());
    j2r.suppressed = true;
    assert!(js::detect_joint_conflict(s1, &j2r).is_none());
    assert!(js::detect_joint_conflict(&[j3], &empty).is_none());
}

#[test]
fn assembly_recipes_and_patterns() {
    use AssemblyCircularOrientation as COri;
    use AssemblyCircularPositioning as CPos;
    use AssemblyPatternAxis as Ax;
    use K::*;
    let chk = |ks: &[K]| {
        for &k in ks {
            let (t, i) = k.dialog_tab_and_type();
            let exp = if k.is_joint() {
                U::None
            } else {
                constraint_unit(t, i)
            };
            assert!(!k.name_prefix().is_empty() && k.unit() == exp);
        }
    };
    chk(&[Mate, Flush, Angle, Tangent, Insert, Symmetry, Rotation]);
    chk(&[RotationTranslation, Transitional, Rigid, Rotational, Slider]);
    chk(&[Cylindrical, Planar, Ball]);
    assert_eq!(rel(1, Mate, 5.0).browser_label(), "Mate:1 (5.000 mm)");
    assert_eq!(rel(2, Symmetry, 0.0).browser_label(), "Symmetry:2");
    assert_eq!(rel(3, Rigid, 2.0).browser_label(), "Rigid:3 (2.000 mm)");
    let mut lr = rel(4, Angle, 30.0);
    lr.limits.max_enabled = true;
    assert_eq!(lr.browser_label(), "Angle:4 (+/-)");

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
    assert_eq!(component_references(&recs), vec!["a.opd"]);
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

    assert!(AssemblyPatternMode::default() == AssemblyPatternMode::Associative);
    assert!([Ax::X, Ax::Y, Ax::Z].map(Ax::label) == ["X Axis", "Y Axis", "Z Axis"]);
    assert_eq!([Ax::X, Ax::Y, Ax::Z].map(Ax::origin_row_index), [3, 4, 5]);
    assert_eq!(Ax::Z.unit_vector(), [0., 0., 1.]);
    let names = ["X", "Component Pattern bad:1", "Component Pattern 3:1"];
    assert_eq!(next_pattern_name(&names), "Component Pattern 4:1");
    let mut seed = Matrix { cells: ID16 };
    (seed.cells[3], seed.cells[11]) = (10., 5.);
    let rev = rectangular_instance_transform(&seed, Ax::Z, 2, 4., true, Some(Ax::Y), 1, 3., true);
    assert_eq!((rev.cells[7], rev.cells[11]), (-3.0, -3.0));
    let rt = |n, row, rn| rectangular_transforms(&seed, Ax::X, n, 2., false, row, rn, 3., false);
    assert_eq!((rt(0, None, 0).len(), rt(2, Some(Ax::Y), 2).len()), (1, 4));
    assert_eq!(circular_step_angle_deg(1, 90., CPos::Fitted), 0.0);
    assert_eq!(circular_step_angle_deg(4, 45., CPos::Incremental), 45.0);
    let ctf = |ax, r, o| circular_instance_transform(&seed, ax, 1, 4, 90., r, CPos::Incremental, o);
    let fx = ctf(Ax::X, true, COri::Fixed);
    let ry = ctf(Ax::Y, false, COri::Rotational);
    assert!((fx.cells[0] - 1.0).abs() < 1e-9 && (fx.cells[7] - 5.0).abs() < 1e-9);
    assert!((ry.cells[11] + 10.0).abs() < 1e-9);
    let ct = circular_transforms(&seed, Ax::Z, 0, 90., false, CPos::Fitted, COri::Fixed);
    assert_eq!(ct.len(), 1);
}

#[test]
fn constraint_refs_limits_bom_and_interactive_tool() {
    use AssemblyConstraintTab::*;
    use BomColumnId as Col;
    use LimitViolationField as LVF;
    let (o, x, y, z) = ([0.; 3], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]);
    let (a, b) = (String::from("A"), String::from("B"));
    let ua = R::AssemblyUcs {
        name: "U1".into(),
        origin: o,
        x_dir: x,
        y_dir: y,
        z_dir: z,
    };
    let uo = R::OccurrenceUcs {
        occurrence: a.clone(),
        name: "U2".into(),
        origin: o,
        x_dir: x,
        y_dir: y,
        z_dir: z,
    };
    let pa = R::AssemblyOriginPlane("XY".into());
    let aa = R::AssemblyOriginAxis("X".into());
    let ca = R::AssemblyOriginCenterPoint;
    let wp = R::AssemblyWorkPlane {
        name: "WP".into(),
        offset_mm: 5.0,
    };
    let po = R::OccurrenceOriginPlane {
        occurrence: a.clone(),
        plane: "XY".into(),
    };
    let ao = R::OccurrenceOriginAxis {
        occurrence: b.clone(),
        axis: "Z".into(),
    };
    let co = R::OccurrenceOriginCenterPoint {
        occurrence: a.clone(),
    };
    let fo = R::OccurrencePlanarFace {
        occurrence: b.clone(),
        face_id: "F".into(),
        normal: z,
        origin: o,
    };
    let cf = |occ: String| R::OccurrenceCurvedFace {
        occurrence: occ,
        face_id: "C".into(),
        axis: z,
        center: o,
        radius: 5.,
    };
    let (cfa, cfb) = (cf(a.clone()), cf(b.clone()));
    let cea = R::OccurrenceCircularEdge {
        occurrence: a,
        edge_id: "E".into(),
        center: o,
        axis: z,
        radius: 3.,
    };
    let seb = R::OccurrenceStraightEdge {
        occurrence: b,
        edge_id: "S".into(),
        start: o,
        end: x,
    };
    let all_r = [
        &pa, &aa, &ca, &wp, &ua, &po, &ao, &co, &uo, &fo, &cfa, &cea, &seb,
    ];
    assert!(all_r.iter().all(|r| !r.summary_label().is_empty()));
    assert_eq!(ua.ucs_info().map(|(n, f)| (n, f.x_dir)), Some(("U1", x)));
    assert!(pa.ucs_info().is_none() && ca.occurrence_name().is_none());
    assert_eq!(co.occurrence_name(), Some("A"));

    let ok = is_reference_accepted;
    assert!(!ok(Assembly, 0, 0, 0, None, &aa, false));
    assert!(ok(Assembly, 1, 2, 0, None, &pa, false));
    assert!(ok(Assembly, 1, 2, 1, Some(&pa), &fo, false));
    assert!(ok(Assembly, 1, 2, 2, Some(&pa), &seb, false));
    assert!(!ok(Assembly, 1, 2, 3, None, &seb, false));
    assert!(ok(Assembly, 2, 0, 0, None, &cfa, false));
    assert!(!ok(Assembly, 2, 0, 1, None, &cfb, false));
    assert!(!ok(Assembly, 2, 0, 1, Some(&cfa), &po, false));
    assert!(ok(Assembly, 2, 0, 1, Some(&cfa), &fo, false));
    assert!(ok(Assembly, 2, 0, 1, Some(&cfa), &cfb, false));
    assert!(!ok(Assembly, 2, 0, 2, Some(&cfa), &cfb, false));
    assert!(ok(Assembly, 3, 0, 1, Some(&cea), &ao, false));
    assert!(!ok(Assembly, 3, 0, 1, Some(&cea), &cea, false));
    assert!(ok(Assembly, 4, 0, 0, None, &wp, false));
    assert!(ok(Motion, 0, 0, 1, Some(&cfa), &ao, false));
    assert!(!ok(Motion, 1, 0, 0, None, &fo, false));
    assert!(!ok(Motion, 1, 0, 1, Some(&cfa), &cfa, false));
    assert!(ok(Transitional, 0, 0, 0, None, &cea, false));
    assert!(ok(Transitional, 0, 0, 1, Some(&cea), &fo, true));
    assert!(!ok(Transitional, 0, 0, 1, Some(&cea), &fo, false));
    assert!(!ok(Transitional, 0, 0, 2, None, &cea, false));
    assert!(!ok(ConstraintSet, 0, 0, 2, None, &ua, false));
    assert!(!ok(Assembly, 9, 0, 0, None, &pa, false));

    let drv = AssemblyDriveSettings::for_value(5.0);
    assert_eq!((drv.start, drv.end), (5.0, 15.0));
    let mut inv = AssemblyRelationshipLimits::default();
    (inv.min_enabled, inv.min_value) = (true, 20.0);
    (inv.max_enabled, inv.max_value) = (true, 10.0);
    assert!(!inv.is_default() && validate_limits(15., &inv) == Err(LVF::Minimum));
    let vf = validate_limits_with_focus;
    assert_eq!(vf(15., &inv, None), Err(LVF::Minimum));
    assert_eq!(vf(15., &Default::default(), None), Ok(()));
    assert!(ac::parse_constraint_expression("", U::None).is_err());
    assert!(ac::parse_constraint_expression("NaN", U::None).is_err());
    assert_eq!(ac::parse_constraint_expression("45°", U::Degrees), Ok(45.0));
    assert_eq!(ac::parse_constraint_expression("3.5", U::None), Ok(3.5));
    assert_eq!(format_constraint_value(-1e-12, U::Millimeters), "0.000 mm");
    assert_eq!(format_constraint_value(1., U::None), "");
    assert_eq!(constraint_unit(ConstraintSet, 0), U::None);

    use BomViewTab::*;
    let tabs = [ModelData, Structured, PartsOnly].map(BomViewTab::base_label);
    assert_eq!(tabs, ["Model Data", "Structured", "Parts Only"]);
    let sl = [StructuredLevel::FirstLevel, StructuredLevel::AllLevels];
    assert_eq!(
        sl.map(StructuredLevel::label),
        ["First Level", "All Levels"]
    );
    let bn = [BomNumberingKind::Numeric, BomNumberingKind::Alpha];
    assert_eq!(bn.map(BomNumberingKind::label), ["Numeric", "Alpha"]);
    assert!(BomAlphaCase::Upper.label() == "Upper" && BomAlphaCase::Lower.label() == "Lower");
    assert_eq!(Col::model_data_columns().len(), 8);
    assert_eq!(Col::numbered_view_columns().len(), 9);
    let props = BomCustomPropertyType::ALL;
    assert!(props.iter().all(|ty| !ty.label().is_empty()));
    for f in BomExportFileFormat::ALL {
        let is_wb = f == BomExportFileFormat::SpreadsheetWorkbook;
        assert!(!f.label().is_empty() && f.supports_spreadsheet_options() == is_wb);
    }
    let mut sort = BomSortSpec::default();
    sort.keys[0].column = Some(Col::Qty);
    sort.clear();
    assert_eq!(sort, BomSortSpec::default());
    let mut row = BomRow {
        qty: 4,
        ..Default::default()
    };
    row.custom_values.insert("V".into(), "A".into());
    for c in Col::numbered_view_columns() {
        assert!(!c.label().is_empty() && c.default_width() > 0.0);
        let _ = row.cell_text(&c);
    }
    let (cv, cx) = (Col::Custom("V".into()), Col::Custom("X".into()));
    assert!(row.cell_text(&Col::Qty) == "4" && row.cell_text(&cv) == "A");
    assert!(cv.label() == "V" && cv.default_width() == 110.0 && row.cell_text(&cx).is_empty());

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
