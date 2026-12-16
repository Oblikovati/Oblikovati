// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PropertyPanelSpec` definitions for Part panels without an `oblikovati-part`
//! vertical slice yet (`Coil`, `Slot`, `SketchDrivenPattern`, `Rib`, `Emboss`, `Decal`,
//! `Thread`, `BendPart`, `Mark`, `Finish`, `Unwrap`, `Ucs`) and fallback controls (#4305).

use super::part_panels::PartPanelKind;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::Dimension;

/// Build a non-empty declarative [`PropertyPanelSpec`] for `kind` with `title`.
pub(crate) fn build_declarative_part_panel_spec(
    kind: PartPanelKind,
    title: String,
) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(kind.command_id(), title);
    spec.sections
        .push(panel_section("inputs", "Inputs", controls_for_kind(kind)));
    spec
}

fn controls_for_kind(kind: PartPanelKind) -> Vec<PanelControlSpec> {
    match kind {
        PartPanelKind::Coil => coil_controls(),
        PartPanelKind::Slot => slot_controls(),
        PartPanelKind::SketchDrivenPattern => sketch_pattern_controls(),
        PartPanelKind::Rib => rib_controls(),
        PartPanelKind::Emboss => emboss_controls(),
        PartPanelKind::Decal => decal_controls(),
        PartPanelKind::Thread => thread_controls(),
        PartPanelKind::BendPart => bend_part_controls(),
        PartPanelKind::Mark => mark_controls(),
        PartPanelKind::Finish => finish_controls(),
        PartPanelKind::Unwrap => unwrap_controls(),
        PartPanelKind::Ucs => ucs_controls(),
        _ => vec![selector("target", "Geometry", SelectorKind::AnyEntity, 1)],
    }
}

fn coil_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("profile", "Profile", SelectorKind::Profile, 1),
        selector("axis", "Axis", SelectorKind::Axis, 1),
        qty("pitch", "Pitch", Dimension::Length, "10 mm"),
        qty("revolutions", "Revolutions", Dimension::Unitless, "3"),
        qty("taper", "Taper", Dimension::Angle, "0 deg"),
    ]
}

fn slot_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("placement", "Placement", SelectorKind::Face, 1),
        choice(
            "slot_type",
            "Slot Type",
            &["Center to Center", "Overall", "Arc"],
            "Center to Center",
        ),
        qty("width", "Width", Dimension::Length, "6 mm"),
        qty("depth", "Depth", Dimension::Length, "10 mm"),
    ]
}

fn sketch_pattern_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("features", "Features", SelectorKind::AnyEntity, 1),
        selector("points", "Sketch Points", SelectorKind::SketchEntity, 1),
        toggle("use_base_point", "Use Base Point", false),
    ]
}

fn rib_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("profile", "Profile", SelectorKind::Profile, 1),
        qty("thickness", "Thickness", Dimension::Length, "2 mm"),
        choice(
            "direction",
            "Direction",
            &["Parallel to Sketch Plane", "Normal to Sketch Plane"],
            "Parallel to Sketch Plane",
        ),
        qty("draft", "Draft Angle", Dimension::Angle, "0 deg"),
    ]
}

fn emboss_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("profile", "Profile", SelectorKind::Profile, 1),
        qty("depth", "Depth", Dimension::Length, "1 mm"),
        choice(
            "mode",
            "Mode",
            &["Emboss from Face", "Engrave from Face"],
            "Emboss from Face",
        ),
        toggle("wrap_to_face", "Wrap to Face", false),
    ]
}

fn decal_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("image", "Image", SelectorKind::SketchEntity, 1),
        selector("face", "Face", SelectorKind::Face, 1),
        toggle("wrap_to_face", "Wrap to Face", false),
        toggle("chain_faces", "Chain Faces", false),
    ]
}

fn thread_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("face", "Face", SelectorKind::Face, 1),
        choice("thread_type", "Thread Type", &["ISO", "ANSI", "JIS"], "ISO"),
        text_input("designation", "Designation", "M8x1.25", true),
        toggle("full_length", "Full Length", true),
        qty("length", "Length", Dimension::Length, "10 mm"),
        toggle("right_hand", "Right Hand", true),
    ]
}

fn bend_part_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("bend_line", "Bend Line", SelectorKind::SketchEntity, 1),
        qty("radius", "Radius", Dimension::Length, "10 mm"),
        qty("angle", "Angle", Dimension::Angle, "90 deg"),
        choice("side", "Side", &["Left", "Right", "Both"], "Left"),
    ]
}

fn mark_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("geometry", "Geometry", SelectorKind::SketchEntity, 1),
        choice(
            "style",
            "Mark Style",
            &["Mark Surface", "Mark Through"],
            "Mark Surface",
        ),
        qty("depth", "Depth", Dimension::Length, "0.5 mm"),
    ]
}

fn finish_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("included", "Faces / Bodies", SelectorKind::Face, 1),
        choice(
            "finish_type",
            "Finish Type",
            &[
                "Appearance",
                "Material Coating",
                "Heat Treatment",
                "Surface Texture",
            ],
            "Appearance",
        ),
        text_input("description", "Description", "", false),
    ]
}

fn unwrap_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("faces", "Faces", SelectorKind::Face, 1),
        choice(
            "alignment",
            "Result Alignment",
            &["Origin", "Plane"],
            "Origin",
        ),
        selector("rigid_edges", "Rigid Edges", SelectorKind::Edge, 0),
    ]
}

fn ucs_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("origin", "Origin", SelectorKind::Vertex, 1),
        selector("x_dir", "X Direction", SelectorKind::Edge, 0),
        selector("y_dir", "Y Direction", SelectorKind::Edge, 0),
        toggle("show_triad", "Show Triad", true),
    ]
}

fn panel_section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn selector(id: &str, label: &str, kind: SelectorKind, min_count: usize) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count: None,
        selected_count: 0,
    }
}

fn qty(id: &str, label: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: true,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_input(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PartPanelInteraction;

    #[test]
    fn all_twelve_sliceless_part_panels_have_controls() {
        let twelve = [
            PartPanelKind::Coil,
            PartPanelKind::Slot,
            PartPanelKind::SketchDrivenPattern,
            PartPanelKind::Rib,
            PartPanelKind::Emboss,
            PartPanelKind::Decal,
            PartPanelKind::Thread,
            PartPanelKind::BendPart,
            PartPanelKind::Mark,
            PartPanelKind::Finish,
            PartPanelKind::Unwrap,
            PartPanelKind::Ucs,
        ];
        for kind in twelve {
            assert!(kind.slice_command_id().is_none());
            let spec = kind.declarative_panel_spec(kind.title().to_owned());
            let total_controls: usize = spec.sections.iter().map(|s| s.controls.len()).sum();
            assert!(
                total_controls >= 3,
                "{kind:?} must expose real controls, got {total_controls}"
            );
        }
    }

    #[test]
    fn part_panel_interaction_tracks_picks_and_preview() {
        let mut state = PartPanelInteraction::default();
        assert!(!state.record_pick("body/0/face/0"));
        state.activate(PartPanelKind::Thread);
        assert!(state.record_pick("body/0/face/0"));
        assert!(!state.record_pick("body/0/face/0"));
        assert_eq!(state.picked_refs(), &["body/0/face/0"]);
        assert!(state.preview_dirty());
        state.clear_preview_dirty();
        assert!(!state.preview_dirty());
        state.cancel();
        assert!(state.picked_refs().is_empty());
        assert!(!state.preview_dirty());
    }
}
