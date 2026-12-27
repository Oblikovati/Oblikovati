// SPDX-License-Identifier: GPL-2.0-only
//! Focused unit tests for the recipes, and tools.

use crate::assembly::*;
use crate::assembly_constraint::{AssemblyConstraintRef as R, *};
use crate::slices::{AssemblyCommandKind as Cmd, AssemblyCommandSlice as Slice};
use oblikovati_command_core::{
    CommandCoord, CommandSlice, CommandToken as Tok, InteractiveTool, PanelValue as PV,
    ToolLaunchMode as Mode, ToolPick as Pick, ToolStepOutcome as Out,
};
use oblikovati_foundation::{Dimension, FeatureId, Quantity};

const ID16: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

fn start(kind: Cmd, mode: Mode) -> Box<dyn InteractiveTool> {
    Slice::new(kind).start_tool(mode).into_option().unwrap()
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
