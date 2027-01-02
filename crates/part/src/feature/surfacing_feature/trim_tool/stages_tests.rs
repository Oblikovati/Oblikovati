// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{NurbsCurve3D, trim_extend::RegionAction};

fn plane() -> SurfaceTrimTool {
    SurfaceTrimTool::Plane {
        origin: [0.0; 3],
        normal: [1.0, 0.0, 0.0],
    }
}

fn curve() -> SurfaceTrimTool {
    let cvs = vec![[0.0; 3], [1.0, 0.0, 0.0]];
    SurfaceTrimTool::Curve3D {
        curve: NurbsCurve3D::from_cvs(1, cvs, None).unwrap(),
        direction: None,
    }
}

fn reference(name: &str) -> SurfacingGeometryRef {
    SurfacingGeometryRef::WorkPlane {
        plane: name.into(),
        feature_id: None,
    }
}

fn regions(stages: Vec<Vec<SurfaceTrimTool>>) -> TrimRegions {
    let pins = vec![RegionPin {
        uv: [0.5, 0.5],
        action: RegionAction::Keep,
    }];
    let stage = |tools| TrimStage {
        tools,
        pins: pins.clone(),
    };
    TrimRegions {
        stages: stages.into_iter().map(stage).collect(),
        ..Default::default()
    }
}

#[test]
fn each_tool_gets_its_own_reference() {
    let made = regions(vec![vec![curve(), plane()], vec![plane()]]);
    let planes = ["a", "b"].map(reference);
    let curves = ["p", "q"].map(reference);
    let found = ToolReferences::new(&made, (&planes, &curves)).unwrap();
    assert_eq!(found.first, Some(&curves[0]));
    let expected = vec![vec![&curves[1], &planes[0]], vec![&planes[1]]];
    assert_eq!(found.stages, expected);
}

#[test]
fn a_first_tool_can_be_without_a_reference_and_a_later_one_cannot() {
    let made = regions(vec![vec![plane()]]);
    let planes = [reference("a")];
    let found = ToolReferences::new(&made, (&planes, &[])).unwrap();
    assert_eq!((found.first, found.stages), (None, vec![vec![&planes[0]]]));
    assert!(ToolReferences::new(&made, (&[], &planes)).is_err());
}

#[test]
fn a_trim_without_options_stores_no_new_field() {
    let text = serde_json::to_string(&TrimRegions::default()).unwrap();
    assert_eq!(text, "{}");
    let made = regions(vec![vec![plane()]]);
    let text = serde_json::to_string(&made).unwrap();
    assert_eq!(serde_json::from_str::<TrimRegions>(&text).unwrap(), made);
    assert!(!made.is_default());
}
