// SPDX-License-Identifier: GPL-2.0-only
//! Wire-backed commit execution for all 14 declarative [`AssemblyPanelKind`] panels on
//! [`DesktopRuntime`] (#4302).

use super::{
    DesktopRuntime,
    assembly_constraint_requests::constraint_request,
    assembly_panels_helpers::{
        build_pattern_args, component_number, geometry_ref, identity_matrix,
        joint_method_for_choice, remove_style_for_min_volume, shrinkwrap_envelope_style,
        simplify_envelope_style, spec_choice, spec_scalar_cm, spec_scalar_deg, spec_scalar_raw,
        spec_text, spec_toggle, turned_about_z,
    },
};
use oblikovati_api::{
    types::{BOM_NORMAL, BOM_PARTS_ONLY, BOM_STRUCTURED, Matrix, REMOVE_INTERNAL_PARTS},
    wire::{
        AddJointArgs, AddVirtualArgs, AssemblyOptionsResult, BOMViewArgs, ConstraintGeomRef,
        METHOD_ASSEMBLY_ADD_VIRTUAL, METHOD_ASSEMBLY_BOM_VIEW, METHOD_ASSEMBLY_MIRROR,
        METHOD_ASSEMBLY_MIRROR_INTO_PART, METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_OPTIONS_GET,
        METHOD_ASSEMBLY_OPTIONS_SET, METHOD_ASSEMBLY_PATTERN_CREATE,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE, METHOD_ASSEMBLY_TRANSFORM, MirrorComponentsArgs,
        MirrorIntoPartArgs, OccurrencesResult, SetAssemblyOptionsArgs, ShrinkwrapCreateArgs,
        TransformOccurrenceArgs,
    },
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_gui::AssemblyPanelKind;
use oblikovati_workspace::DocumentFiles;
use serde::Serialize;
use std::collections::BTreeMap;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_assembly_panel_via_wire(
        &mut self,
        kind: AssemblyPanelKind,
    ) -> Result<String, String> {
        let spec = self
            .shell
            .property_panel()
            .active_spec()
            .cloned()
            .unwrap_or_else(|| {
                kind.default_panel_spec(oblikovati_command_core::ToolLaunchMode::Create)
            });
        self.dispatch_assembly_panel_kind(kind, &spec)
    }

    fn dispatch_assembly_panel_kind(
        &mut self,
        kind: AssemblyPanelKind,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        match kind {
            AssemblyPanelKind::Place => self.commit_panel_place(spec),
            AssemblyPanelKind::Constraint => self.commit_panel_constraint(spec),
            AssemblyPanelKind::Joint => self.commit_panel_joint(spec),
            AssemblyPanelKind::Pattern => self.commit_panel_pattern(spec),
            AssemblyPanelKind::Mirror => self.commit_panel_mirror(spec),
            AssemblyPanelKind::Copy => self.commit_panel_copy(spec),
            AssemblyPanelKind::Bom => self.commit_panel_bom(spec),
            _ => self.dispatch_secondary_assembly_panel(kind, spec),
        }
    }

    fn dispatch_secondary_assembly_panel(
        &mut self,
        kind: AssemblyPanelKind,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        match kind {
            AssemblyPanelKind::FreeMove => self.commit_panel_free_move(spec),
            AssemblyPanelKind::FreeRotate => self.commit_panel_free_rotate(spec),
            AssemblyPanelKind::Replace => self.commit_panel_replace(spec),
            AssemblyPanelKind::Shrinkwrap => self.commit_panel_shrinkwrap(spec),
            AssemblyPanelKind::InPlaceEdit => self.commit_panel_in_place(spec),
            AssemblyPanelKind::Simplify => self.commit_panel_simplify(spec),
            AssemblyPanelKind::ExpressMode => self.commit_panel_express(spec),
            _ => Err(format!(
                "unexpected assembly panel kind: {:?}",
                kind.command_id()
            )),
        }
    }

    fn commit_panel_place(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let mut values = BTreeMap::new();
        values.insert(
            "component_path".into(),
            PanelValue::Text(spec_text(spec, "component_path")),
        );
        values.insert(
            "grounded".into(),
            PanelValue::Toggle(spec_toggle(spec, "grounded", false)),
        );
        self.workspace
            .commit_assembly_panel_values("Assembly.Place", &values)
            .map_err(|e| e.to_string())
    }

    fn commit_panel_constraint(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let [a, b] = self.two_geometry_refs(["first_ref", "second_ref"])?;
        let (method, payload, msg) = constraint_request(spec, a, b)?;
        self.send_ok(method, &payload, msg)
    }

    fn commit_panel_joint(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let [a, b] = self.two_geometry_refs(["origin_one", "origin_two"])?;
        let gap = spec_scalar_cm(spec, "gap")?;
        let method = joint_method_for_choice(&spec_choice(spec, "type", "Rigid"));
        let args = AddJointArgs {
            a,
            b,
            flip: false,
            gap,
        };
        self.send_ok(method, &args, "Placed assembly joint")
    }

    fn commit_panel_pattern(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let seed = self.first_component("components")?;
        let mode = spec_choice(spec, "mode", "Rectangular");
        let count = (spec_scalar_raw(spec, "count")? as i64).max(1);
        let spacing = spec_scalar_cm(spec, "spacing")?.max(0.1);
        let is_circ = mode.eq_ignore_ascii_case("circular");
        let args = build_pattern_args(seed, is_circ, count, spacing);
        self.send_ok(
            METHOD_ASSEMBLY_PATTERN_CREATE,
            &args,
            "Created component pattern",
        )
    }

    fn commit_panel_mirror(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let plane = self
            .assembly_viewport
            .items("mirror_plane")
            .first()
            .cloned();
        let plane = plane.ok_or("Mirror Components: no mirror plane, expected a selected plane")?;
        let plane = self.workspace.item_plane(&plane);
        let [origin, normal] = plane.map_err(|cause| cause.to_string())?;
        let args = MirrorComponentsArgs {
            sources: Some(self.chosen_components("components")?),
            origin,
            normal,
        };
        if !spec_toggle(spec, "opposite_hand", false) {
            return self.send_ok(METHOD_ASSEMBLY_MIRROR, &args, "Mirrored components");
        }
        let args = MirrorIntoPartArgs {
            sources: args.sources,
            origin,
            normal,
        };
        let done = "Mirrored components into new parts";
        self.send_ok(METHOD_ASSEMBLY_MIRROR_INTO_PART, &args, done)
    }

    /// The request of the API has only the components. The suffix and the relationships are choices
    /// of this panel, thus the panel asks the workspace.
    fn commit_panel_copy(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let sources = self.chosen_components("components")?;
        let suffix = spec_text(spec, "suffix");
        let with_relationships = spec_toggle(spec, "copy_relationships", true);
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Copy Components: no document, expected an open assembly")?;
        let suffix = suffix.trim();
        let copies = self
            .workspace
            .copy_components(assembly, &sources, suffix, with_relationships);
        let copies = copies.map_err(|cause| cause.to_string())?;
        Ok(format!("Copied {} components", copies.len()))
    }

    fn commit_panel_bom(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let view = if spec_choice(spec, "view", "Structured") == "Parts Only" {
            BOM_PARTS_ONLY
        } else {
            BOM_STRUCTURED
        };
        self.send_ok(
            METHOD_ASSEMBLY_BOM_VIEW,
            &BOMViewArgs { view },
            "Updated Bill of Materials view",
        )
    }

    fn commit_panel_free_move(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let id = self.first_component("occurrence")?;
        let mut transform = self.present_placement(id)?;
        transform.cells[3] += spec_scalar_cm(spec, "dx")?;
        transform.cells[7] += spec_scalar_cm(spec, "dy")?;
        transform.cells[11] += spec_scalar_cm(spec, "dz")?;
        self.send_ok(
            METHOD_ASSEMBLY_TRANSFORM,
            &TransformOccurrenceArgs { id, transform },
            "Moved component",
        )
    }

    fn commit_panel_free_rotate(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let id = self.first_component("occurrence")?;
        let angle = spec_scalar_deg(spec, "angle")?.to_radians();
        let transform = turned_about_z(&self.present_placement(id)?, angle);
        self.send_ok(
            METHOD_ASSEMBLY_TRANSFORM,
            &TransformOccurrenceArgs { id, transform },
            "Rotated component",
        )
    }

    fn commit_panel_replace(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let id = self.first_component("occurrence")?;
        let mut values = BTreeMap::new();
        values.insert(
            "occurrence".into(),
            PanelValue::Selection(vec![id.to_string()]),
        );
        values.insert(
            "replacement".into(),
            PanelValue::Text(spec_text(spec, "replacement")),
        );
        self.workspace
            .commit_assembly_panel_values("Assembly.Replace", &values)
            .map_err(|e| e.to_string())
    }

    fn commit_panel_shrinkwrap(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let source = self.active_assembly_source("Shrinkwrap")?;
        let min_vol = spec_scalar_cm(spec, "min_volume")?.max(0.0);
        let args = ShrinkwrapCreateArgs {
            source,
            remove_style: remove_style_for_min_volume(min_vol),
            min_part_volume: min_vol,
            envelope_style: shrinkwrap_envelope_style(&spec_choice(
                spec,
                "style",
                "Single Solid Body",
            )),
            patch_holes: spec_toggle(spec, "fill_voids", true),
            max_hole_diameter: 0.0,
        };
        self.send_ok(
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            &args,
            "Created shrinkwrap",
        )
    }

    fn commit_panel_in_place(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let name = spec_text(spec, "component_name");
        if name.trim().is_empty() {
            return Err("In-Place Edit: non-empty component_name required, got \"\"".into());
        }
        let bom = spec_choice(spec, "bom_structure", &BOM_NORMAL.0).to_ascii_lowercase();
        let args = AddVirtualArgs {
            name: name.trim().to_owned(),
            part_number: name.trim().to_owned(),
            structure: bom,
            transform: identity_matrix(),
        };
        self.send_ok(
            METHOD_ASSEMBLY_ADD_VIRTUAL,
            &args,
            "Created in-place component",
        )
    }

    fn commit_panel_simplify(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let args = ShrinkwrapCreateArgs {
            source: self.active_assembly_source("Simplify Assembly")?,
            remove_style: REMOVE_INTERNAL_PARTS,
            min_part_volume: 0.0,
            envelope_style: simplify_envelope_style(&spec_choice(spec, "envelopes", "None")),
            patch_holes: spec_toggle(spec, "remove_holes", false),
            max_hole_diameter: 0.0,
        };
        self.send_ok(
            METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
            &args,
            "Simplified assembly",
        )
    }

    fn commit_panel_express(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let reply = self.call_assembly_wire(METHOD_ASSEMBLY_OPTIONS_GET, &serde_json::json!({}))?;
        let mut cur: AssemblyOptionsResult =
            serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
        let enabled = spec_toggle(spec, "enable_express", true);
        cur.options.default_level_of_detail = if enabled {
            "Express".into()
        } else {
            "Master".into()
        };
        self.send_ok(
            METHOD_ASSEMBLY_OPTIONS_SET,
            &SetAssemblyOptionsArgs {
                options: cur.options,
            },
            "Updated Express Mode settings",
        )
    }

    /// The components in a selection field; an empty field is refused.
    fn chosen_components(&self, field: &str) -> Result<Vec<u64>, String> {
        let items = self.assembly_viewport.items(field);
        if items.is_empty() {
            return Err(format!(
                "{field}: nothing is selected, expected a component"
            ));
        }
        items.iter().map(|item| component_number(item)).collect()
    }

    fn first_component(&self, field: &str) -> Result<u64, String> {
        Ok(self.chosen_components(field)?[0])
    }

    fn two_geometry_refs(&self, fields: [&str; 2]) -> Result<[ConstraintGeomRef; 2], String> {
        let geometry = |field: &str| {
            let item = self.assembly_viewport.items(field).first();
            let missing = || format!("{field}: nothing is selected, expected a face");
            geometry_ref(item.ok_or_else(missing)?)
        };
        Ok([geometry(fields[0])?, geometry(fields[1])?])
    }

    fn present_placement(&mut self, id: u64) -> Result<Matrix, String> {
        let none = serde_json::json!({});
        let reply = self.call_assembly_wire(METHOD_ASSEMBLY_OCCURRENCES, &none)?;
        let placed: OccurrencesResult =
            serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
        let mut rows = placed.occurrences.unwrap_or_default().into_iter();
        let row = rows.find(|row| row.id == id);
        row.map(|row| row.transform)
            .ok_or_else(|| format!("component {id}: expected a component of this assembly"))
    }

    /// Raw id of the active document that Shrinkwrap and Simplify read as their source.
    fn active_assembly_source(&self, context: &str) -> Result<u64, String> {
        self.workspace
            .active_document_id()
            .map(|id| id.raw())
            .ok_or_else(|| format!("{context}: active assembly document required, got none"))
    }

    fn send_ok<T: Serialize>(
        &mut self,
        method: &str,
        req: &T,
        ok_msg: &str,
    ) -> Result<String, String> {
        let _ = self.call_assembly_wire(method, req)?;
        Ok(ok_msg.to_owned())
    }

    fn call_assembly_wire<T: Serialize>(
        &mut self,
        method: &str,
        req: &T,
    ) -> Result<Vec<u8>, String> {
        let payload = serde_json::to_vec(req).map_err(|e| e.to_string())?;
        let mut no_cap = || Err("viewport capture unavailable".to_owned());
        self.dispatch_wire(method, &payload, &mut no_cap)
            .map_err(|e| e.0)
    }
}
