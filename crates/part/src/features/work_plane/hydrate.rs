// SPDX-License-Identifier: GPL-2.0-only
//! The values that the panels of the work planes show for an existing plane.
use super::linked;
use crate::{
    document::PartDocument,
    feature::part::PartFeatureDefinition,
    features::{
        datum_refs::selector_values,
        panel_values::{angle_value, length_value},
        spec::{InitialPanelValues, panel_map, sel_val},
        wire_helpers::dto::{format_axis_ref, format_plane_ref, format_point_ref},
    },
};
use oblikovati_command_core::PanelValue;

/// A plane that follows vertices or edges of a body shows them in the same selectors.
fn shown(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let mut values = selector_values(linked::described(def).1);
    if let Some(angle) = linked::angle(def) {
        values.insert("angle".to_owned(), angle_value(&angle, doc));
        let direction = PanelValue::Choice("CounterClockwise".into());
        values.insert("direction".to_owned(), direction);
    }
    values
}

pub(super) fn hydrate_offset(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let PartFeatureDefinition::Offset { base, distance } = def else {
        return shown(def, doc);
    };
    panel_map([
        ("base_plane", sel_val(vec![format_plane_ref(base)])),
        ("distance", length_value(distance, doc)),
        ("direction", PanelValue::Choice("Positive".into())),
    ])
}

pub(super) fn hydrate_parallel(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let PartFeatureDefinition::ParallelThroughPoint(d) = def else {
        return shown(def, doc);
    };
    panel_map([
        ("base_plane", sel_val(vec![format_plane_ref(&d.base)])),
        ("point", sel_val(vec![format_point_ref(d.point)])),
    ])
}

pub(super) fn hydrate_three_points(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let PartFeatureDefinition::ThroughThreePoints(pts) = def else {
        return shown(def, doc);
    };
    let tokens = pts.iter().copied().map(format_point_ref).collect();
    panel_map([
        ("points", sel_val(tokens)),
        ("normal", PanelValue::Choice("RightHanded".into())),
    ])
}

pub(super) fn hydrate_line_point(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let (PartFeatureDefinition::LineThroughPoint(d) | PartFeatureDefinition::NormalToAxis(d)) = def
    else {
        return shown(def, doc);
    };
    panel_map([
        ("axis", sel_val(vec![format_axis_ref(d.line)])),
        ("point", sel_val(vec![format_point_ref(d.point)])),
    ])
}

pub(super) fn hydrate_angle_axis(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let PartFeatureDefinition::AtAngleAboutAxis(d) = def else {
        return shown(def, doc);
    };
    panel_map([
        ("axis", sel_val(vec![format_axis_ref(d.line)])),
        ("base_plane", sel_val(vec![format_plane_ref(&d.base)])),
        ("angle", angle_value(&d.angle, doc)),
        ("direction", PanelValue::Choice("CounterClockwise".into())),
    ])
}

pub(super) fn hydrate_two_axes(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let PartFeatureDefinition::ThroughTwoAxes(axes) = def else {
        return shown(def, doc);
    };
    let tokens = axes.iter().copied().map(format_axis_ref).collect();
    panel_map([
        ("axes", sel_val(tokens)),
        ("normal", PanelValue::Choice("RightHanded".into())),
    ])
}
