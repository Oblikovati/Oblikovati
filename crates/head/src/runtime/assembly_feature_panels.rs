// SPDX-License-Identifier: GPL-2.0-only
//! The panels that machine the components of an assembly, and the edit of such a feature (#4428).

use super::{
    DesktopRuntime,
    assembly_panels_helpers::{geometry_ref, spec_choice, spec_qty_expr, spec_toggle},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::Dimension;
use oblikovati_gui::{AssemblyPanelKind, GuiAssemblyFeature, GuiAssemblyFeatureChoice};
use oblikovati_workspace::DocumentFiles;
use serde::Serialize;

/// A feature that machines nothing stays in the assembly, and its row tells the reason.
fn done_text(feature: &AssemblyFeatureInfo) -> String {
    match feature.health.is_empty() {
        true => format!("Created {}", feature.name),
        false => format!("{}: {}", feature.name, feature.health),
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_assembly_feature_panel(
        &mut self,
        kind: AssemblyPanelKind,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        match kind {
            AssemblyPanelKind::Extrude => self.commit_assembly_extrude(spec),
            AssemblyPanelKind::Revolve => self.commit_assembly_revolve(spec),
            AssemblyPanelKind::Hole => self.commit_assembly_hole(spec),
            AssemblyPanelKind::Fillet => self.commit_assembly_fillet(spec),
            AssemblyPanelKind::Chamfer => self.commit_assembly_chamfer(spec),
            AssemblyPanelKind::EditFeature => self.commit_feature_sizes(spec),
            other => Err(format!(
                "panel {:?}: expected a feature of an assembly",
                other.command_id()
            )),
        }
    }

    fn commit_assembly_fillet(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let args = AddAssemblyFilletArgs {
            edges: Some(self.chosen_edges()?),
            radius: self.panel_value(spec, "size", "mm")?,
            ..AddAssemblyFilletArgs::default()
        };
        self.add_assembly_feature(METHOD_ASSEMBLY_FEATURES_ADD_FILLET, &args)
    }

    fn commit_assembly_chamfer(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let args = AddAssemblyChamferArgs {
            edges: Some(self.chosen_edges()?),
            distance: self.panel_value(spec, "size", "mm")?,
        };
        self.add_assembly_feature(METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, &args)
    }

    fn commit_assembly_extrude(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let (sketch_index, profile_index) = self.chosen_profile()?;
        let args = AddAssemblyExtrudeArgs {
            sketch_index,
            profile_index,
            distance: self.panel_value(spec, "distance", "mm")?,
            operation: operation(spec),
        };
        let reversed = spec_choice(spec, "direction", "Default") == "Flipped";
        let added = self.workspace.add_assembly_extrude(&args, reversed);
        let id = added.map_err(|cause| cause.to_string())?;
        let feature = self.assembly_feature(id)?;
        Ok(done_text(&feature))
    }

    fn commit_assembly_revolve(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let (sketch_index, profile_index) = self.chosen_profile()?;
        let [origin, end] = self.chosen_shape("axis")?;
        let args = AddAssemblyRevolveArgs {
            sketch_index,
            profile_index,
            origin,
            axis: std::array::from_fn(|i| end[i] - origin[i]),
            angle: self.panel_value(spec, "angle", "deg")?,
            operation: operation(spec),
        };
        self.add_assembly_feature(METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, &args)
    }

    /// The drill goes against the outward normal of the face, thus into the material.
    fn commit_assembly_hole(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let [center, _] = self.chosen_shape("center")?;
        let face = self.first_item("face")?;
        let plane = self.workspace.item_plane(&face);
        let [_, normal] = plane.map_err(|cause| cause.to_string())?;
        let sign = if spec_toggle(spec, "flip", false) {
            1.0
        } else {
            -1.0
        };
        let args = AddAssemblyHoleArgs {
            center,
            axis: normal.map(|part| part * sign),
            diameter: self.panel_value(spec, "diameter", "mm")?,
            depth: self.panel_value(spec, "depth", "mm")?,
        };
        self.add_assembly_feature(METHOD_ASSEMBLY_FEATURES_ADD_HOLE, &args)
    }

    fn add_assembly_feature<T: Serialize>(
        &mut self,
        method: &str,
        args: &T,
    ) -> Result<String, String> {
        let reply = self.call_assembly_wire(method, args)?;
        let reply: AssemblyFeatureResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        Ok(done_text(&reply.feature))
    }

    fn first_item(&self, field: &str) -> Result<String, String> {
        let item = self.assembly_viewport.items(field).first().cloned();
        item.ok_or_else(|| format!("{field}: nothing is selected, expected one item"))
    }

    /// The API numbers of the sketch and of the profile, from `sketch:<id>/profile/<index>`.
    fn chosen_profile(&self) -> Result<(i64, i64), String> {
        let item = self.first_item("profile")?;
        let numbers = item.strip_prefix("sketch:");
        let numbers = numbers.and_then(|text| text.split_once("/profile/"));
        let numbers = numbers.and_then(|(id, at)| Some((id.parse().ok()?, at.parse().ok()?)));
        let (sketch, profile): (u64, i64) = numbers.ok_or_else(|| {
            format!("profile {item:?}: expected a closed profile of a sketch of the assembly")
        })?;
        let index = self.workspace.sketch_wire_index(sketch);
        Ok((index.map_err(|cause| cause.to_string())?, profile))
    }

    /// The two ends of a selected line or axis; a point has the same end two times.
    fn chosen_shape(&mut self, field: &str) -> Result<[[f64; 3]; 2], String> {
        let item = self.first_item(field)?;
        let shape = self.outline_of(&item)?;
        let ends = shape.first().copied();
        ends.ok_or_else(|| format!("{field} {item:?}: expected an item with a position"))
    }

    fn chosen_edges(&self) -> Result<Vec<AssemblyEdgeRef>, String> {
        let items = self.assembly_viewport.items("edges");
        if items.is_empty() {
            return Err("edges: nothing is selected, expected an edge of a component".into());
        }
        let edge = |item: &String| {
            let picked = geometry_ref(item)?;
            Ok(AssemblyEdgeRef {
                occurrence: picked.occurrence,
                edge: picked.entity,
            })
        };
        items.iter().map(edge).collect()
    }

    /// The value of a field in centimeters or radians; the text can use the parameters.
    fn panel_value(&self, spec: &PropertyPanelSpec, id: &str, unit: &str) -> Result<f64, String> {
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or_else(|| format!("{id}: expected an open assembly"))?;
        let text = spec_qty_expr(spec, id, "");
        let value = self.workspace.assembly_quantity(assembly, &text, unit);
        value.map_err(|cause| format!("{id}: {cause}"))
    }

    fn assembly_feature_list(&mut self) -> Result<Vec<AssemblyFeatureInfo>, String> {
        let method = METHOD_ASSEMBLY_FEATURES_LIST;
        let reply = self.call_assembly_wire(method, &serde_json::json!({}))?;
        let reply: AssemblyFeaturesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        Ok(reply.features.unwrap_or_default())
    }

    fn assembly_feature(&mut self, id: u64) -> Result<AssemblyFeatureInfo, String> {
        let mut features = self.assembly_feature_list()?.into_iter();
        let found = features.find(|feature| feature.id == id);
        found.ok_or_else(|| format!("feature {id}: expected a feature of the open assembly"))
    }

    pub(super) fn assembly_feature_rows(&mut self) -> Result<Vec<GuiAssemblyFeature>, String> {
        let features = self.assembly_feature_list()?.into_iter();
        let row = |feature: AssemblyFeatureInfo| GuiAssemblyFeature {
            id: feature.id,
            name: feature.name,
            suppressed: feature.suppressed,
            problem: Some(feature.health).filter(|text| !text.is_empty()),
        };
        Ok(features.map(row).collect())
    }

    pub(super) fn assembly_feature_choice(
        &mut self,
        id: u64,
        choice: GuiAssemblyFeatureChoice,
    ) -> Result<(), String> {
        let GuiAssemblyFeatureChoice::Suppress(suppressed) = choice else {
            return self.open_feature_sizes(id);
        };
        let args = SetAssemblyFeaturesSuppressedArgs {
            i_ds: Some(vec![id]),
            suppressed,
        };
        self.call_assembly_wire(METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, &args)?;
        self.sync_display_from_workspace().map(drop)
    }

    /// Open a panel with one field for each size of the feature.
    fn open_feature_sizes(&mut self, id: u64) -> Result<(), String> {
        let feature = self.assembly_feature(id)?;
        let sizes = feature.scalars.unwrap_or_default();
        if sizes.is_empty() {
            return Err(format!(
                "{}: the feature has no size to change",
                feature.name
            ));
        }
        self.open_assembly_panel(AssemblyPanelKind::EditFeature, ToolLaunchMode::Create);
        self.populate_feature_size_panel(&feature.name, &sizes)?;
        self.frame.edited_assembly_feature = Some(id);
        Ok(())
    }

    fn populate_feature_size_panel(
        &mut self,
        name: &str,
        sizes: &[FeatureScalar],
    ) -> Result<(), String> {
        let mut spec = self
            .shell
            .property_panel()
            .active_spec()
            .cloned()
            .ok_or("expected an open panel")?;
        spec.title = format!("Edit {name}");
        for section in &mut spec.sections {
            section.controls = sizes.iter().map(size_field).collect();
        }
        self.shell.update_property_panel(spec);
        Ok(())
    }

    fn commit_feature_sizes(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let id = self.frame.edited_assembly_feature;
        let id = id.ok_or("Edit Feature: expected a feature chosen in the Model Browser")?;
        let fields = spec.sections.iter().flat_map(|section| &section.controls);
        let edit = |control: &PanelControlSpec| {
            let index = control.id().strip_prefix(SIZE_FIELD)?.parse().ok()?;
            let value = spec_qty_expr(spec, control.id(), "");
            Some(ScalarEdit { index, value })
        };
        let args = EditAssemblyFeatureArgs {
            id,
            scalars: Some(fields.filter_map(edit).collect()),
        };
        self.call_assembly_wire(METHOD_ASSEMBLY_FEATURES_EDIT, &args)?;
        let feature = self.assembly_feature(id)?;
        Ok(match feature.health.is_empty() {
            true => format!("Changed {}", feature.name),
            false => done_text(&feature),
        })
    }
}

const SIZE_FIELD: &str = "size/";

fn operation(spec: &PropertyPanelSpec) -> String {
    match spec_choice(spec, "operation", "Cut").as_str() {
        "Join" => "join".into(),
        _ => "cut".into(),
    }
}

/// The panel shows millimeters; the scalar is in the unit that it names.
fn size_field(size: &FeatureScalar) -> PanelControlSpec {
    let is_angle = size.unit == "deg";
    let expression = match (size.expression.is_empty(), is_angle) {
        (false, _) => size.expression.clone(),
        (true, true) => format!("{} deg", size.value),
        (true, false) => format!("{} mm", size.value * 10.0),
    };
    PanelControlSpec::QuantityInput {
        id: format!("{SIZE_FIELD}{}", size.index),
        label: size.label.clone(),
        dimension: if is_angle {
            Dimension::Angle
        } else {
            Dimension::Length
        },
        expression,
        parameter_menu: true,
    }
}
