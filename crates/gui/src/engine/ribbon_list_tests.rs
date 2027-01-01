// SPDX-License-Identifier: GPL-2.0-only
//! The list of each ribbon panel stays in a small window (#4405).
use super::*;
use crate::application::ribbon_display::{
    RibbonDisplay, RibbonPlacement, SideAnchor, TemporaryPanel,
};
use crate::ribbon_panels::{RibbonPanel, available_panels};
use crate::{GuiAccessibleRole, GuiAuthoringContext, GuiCommandState, GuiFrameRequest};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DocumentType};

const WINDOW: [u32; 2] = [480, 360];

fn request_for(kind: DocumentType, authoring: GuiAuthoringContext) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: WINDOW,
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(7),
            document_type: Some(kind),
            authoring,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    }
}

/// The place of the open list, from its left and top to its right and bottom.
fn list_place(engine: &mut GuiFrameEngine, request: &GuiFrameRequest) -> [i32; 4] {
    for _ in 0..3 {
        engine.frame(request).expect("a frame of the small window");
    }
    let shown = engine.frame(request).expect("the frame with the list");
    let list = shown.accessible_widgets.iter().find(|widget| {
        widget.role == GuiAccessibleRole::Toolbar && widget.label == "Temporary ribbon panel"
    });
    list.expect("the open list").bounds.map(|edge| edge as i32)
}

fn assert_list_in_window(request: &GuiFrameRequest, panel: RibbonPanel, side: Option<SideAnchor>) {
    let mut engine = GuiFrameEngine::new().expect("engine");
    engine.panels.home.active = false;
    engine.ribbon.display.mode = RibbonDisplay::PanelButtons;
    if side.is_some() {
        engine.ribbon.display.placement = RibbonPlacement::Left;
    }
    engine.frame(request).expect("the first frame");
    engine.ribbon.display.temporary = Some(TemporaryPanel::Group(panel));
    engine.ribbon.display.temporary_anchor = 400.;
    engine.ribbon.display.side_anchor = side;
    let [left, top, right, bottom] = list_place(&mut engine, request);
    let is_inside = left >= 0 && top >= 0 && right <= 480 && bottom <= 360;
    assert!(is_inside, "{panel:?}: {left}, {top}, {right}, {bottom}");
}

/// Each panel of the documents and of the 2D sketch, with a window that shows its ribbon.
fn assert_each_list(side: Option<SideAnchor>) {
    let _lease = crate::test_context::acquire();
    let kinds = [
        (DOCUMENT_PART, GuiAuthoringContext::Part),
        (DOCUMENT_PART, GuiAuthoringContext::Sketch),
        (DOCUMENT_ASSEMBLY, GuiAuthoringContext::Part),
        (DOCUMENT_DRAWING, GuiAuthoringContext::Part),
    ];
    for (kind, authoring) in kinds {
        let request = request_for(kind, authoring);
        let mut ribbon = crate::ribbon::DocumentRibbon::default();
        for tab in ribbon.prepare(&request.commands).tabs {
            for panel in available_panels(tab, &request.commands, &ribbon.customization) {
                assert_list_in_window(&request, panel, side);
            }
        }
    }
}

#[test]
fn the_list_of_each_panel_stays_in_a_small_window() {
    assert_each_list(None);
}

/// The list opened at the height of its button, and the last buttons of a side ribbon are low.
#[test]
fn the_list_beside_a_side_ribbon_stays_in_a_small_window() {
    assert_each_list(Some(SideAnchor {
        x: 120.,
        y: 330.,
        ends_at_x: false,
    }));
}
