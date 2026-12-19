// SPDX-License-Identifier: GPL-2.0-only
//! Wire-backed commit execution for all 14 declarative [`AssemblyPanelKind`] panels on
//! [`DesktopRuntime`] (#4302).

use super::{
    DesktopRuntime,
    assembly_constraint_requests::constraint_request,
    assembly_panels_helpers::{
        build_pattern_args, first_pick_occurrence, identity_matrix, joint_method_for_choice,
        parse_numeric_id, picked_occurrence_ids, remove_style_for_min_volume,
        shrinkwrap_envelope_style, simplify_envelope_style, spec_choice, spec_scalar_cm,
        spec_scalar_deg, spec_scalar_raw, spec_text, spec_toggle, two_geom_refs,
    },
};
use oblikovati_api::{
    types::{BOM_NORMAL, BOM_PARTS_ONLY, BOM_STRUCTURED, Matrix, REMOVE_INTERNAL_PARTS},
    wire::{
        AddJointArgs, AddVirtualArgs, AssemblyOptionsResult, BOMViewArgs, CopyComponentsArgs,
        GroundOccurrenceArgs, METHOD_ASSEMBLY_ADD_VIRTUAL, METHOD_ASSEMBLY_BOM_VIEW,
        METHOD_ASSEMBLY_COPY, METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_MIRROR,
        METHOD_ASSEMBLY_OPTIONS_GET, METHOD_ASSEMBLY_OPTIONS_SET, METHOD_ASSEMBLY_PATTERN_CREATE,
        METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_REPLACE, METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        METHOD_ASSEMBLY_TRANSFORM, METHOD_TRANSACTION_ABORT, METHOD_TRANSACTION_BEGIN,
        METHOD_TRANSACTION_END, MirrorComponentsArgs, OccurrenceResult, PlaceOccurrenceArgs,
        ReplaceOccurrenceArgs, SetAssemblyOptionsArgs, ShrinkwrapCreateArgs, TransactionBeginArgs,
        TransformOccurrenceArgs,
    },
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::AssemblyPanelKind;
use oblikovati_workspace::DocumentFiles;
use serde::Serialize;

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
        let picks = self.assembly_viewport.picks().to_vec();
        self.dispatch_assembly_panel_kind(kind, &spec, &picks)
    }

    fn dispatch_assembly_panel_kind(
        &mut self,
        kind: AssemblyPanelKind,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        match kind {
            AssemblyPanelKind::Place => self.commit_panel_place(spec),
            AssemblyPanelKind::Constraint => self.commit_panel_constraint(spec, picks),
            AssemblyPanelKind::Joint => self.commit_panel_joint(spec, picks),
            AssemblyPanelKind::Pattern => self.commit_panel_pattern(spec, picks),
            AssemblyPanelKind::Mirror => self.commit_panel_mirror(spec, picks),
            AssemblyPanelKind::Copy => self.commit_panel_copy(picks),
            AssemblyPanelKind::Bom => self.commit_panel_bom(spec),
            _ => self.dispatch_secondary_assembly_panel(kind, spec, picks),
        }
    }

    fn dispatch_secondary_assembly_panel(
        &mut self,
        kind: AssemblyPanelKind,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        match kind {
            AssemblyPanelKind::FreeMove => self.commit_panel_free_move(spec, picks),
            AssemblyPanelKind::FreeRotate => self.commit_panel_free_rotate(spec, picks),
            AssemblyPanelKind::Replace => self.commit_panel_replace(spec, picks),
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
        let document = parse_numeric_id(&spec_text(spec, "component_path"), "Place Component")?;
        let req = PlaceOccurrenceArgs {
            document,
            name: format!("Component:{document}"),
            transform: identity_matrix(),
        };
        if !spec_toggle(spec, "grounded", false) {
            return self.send_ok(METHOD_ASSEMBLY_PLACE, &req, "Placed component");
        }
        self.place_and_ground_atomic(&req)?;
        Ok("Placed component".into())
    }

    fn place_and_ground_atomic(&mut self, req: &PlaceOccurrenceArgs) -> Result<(), String> {
        let begin = TransactionBeginArgs {
            label: "Place Component".into(),
        };
        self.call_assembly_wire(METHOD_TRANSACTION_BEGIN, &begin)?;
        let res = self.place_and_ground_steps(req);
        let finish_method = if res.is_ok() {
            METHOD_TRANSACTION_END
        } else {
            METHOD_TRANSACTION_ABORT
        };
        let finish = self.call_assembly_wire(finish_method, &serde_json::json!({}));
        res.and(finish.map(|_| ()))
    }

    fn place_and_ground_steps(&mut self, req: &PlaceOccurrenceArgs) -> Result<(), String> {
        let reply = self.call_assembly_wire(METHOD_ASSEMBLY_PLACE, req)?;
        let placed: OccurrenceResult = serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
        let ground = GroundOccurrenceArgs {
            id: placed.occurrence.id,
            grounded: true,
        };
        self.call_assembly_wire(METHOD_ASSEMBLY_GROUND, &ground)?;
        Ok(())
    }

    fn commit_panel_constraint(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let (a, b) = two_geom_refs(picks, "Place Constraint")?;
        let (method, payload, msg) = constraint_request(spec, a, b)?;
        self.send_ok(method, &payload, msg)
    }

    fn commit_panel_joint(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let (a, b) = two_geom_refs(picks, "Place Joint")?;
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

    fn commit_panel_pattern(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let seed = first_pick_occurrence(picks, "Pattern Component")?;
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

    fn commit_panel_mirror(
        &mut self,
        _spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let args = MirrorComponentsArgs {
            sources: picked_occurrence_ids(picks),
            origin: [0.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        };
        self.send_ok(METHOD_ASSEMBLY_MIRROR, &args, "Mirrored components")
    }

    fn commit_panel_copy(&mut self, picks: &[(u64, String)]) -> Result<String, String> {
        let args = CopyComponentsArgs {
            sources: picked_occurrence_ids(picks),
        };
        self.send_ok(METHOD_ASSEMBLY_COPY, &args, "Copied components")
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

    fn commit_panel_free_move(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let id = first_pick_occurrence(picks, "Free Move")?;
        let mut transform = identity_matrix();
        transform.cells[3] = spec_scalar_cm(spec, "dx")?;
        transform.cells[7] = spec_scalar_cm(spec, "dy")?;
        transform.cells[11] = spec_scalar_cm(spec, "dz")?;
        self.send_ok(
            METHOD_ASSEMBLY_TRANSFORM,
            &TransformOccurrenceArgs { id, transform },
            "Moved component",
        )
    }

    fn commit_panel_free_rotate(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let id = first_pick_occurrence(picks, "Free Rotate")?;
        let rad = spec_scalar_deg(spec, "angle")?.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        let transform = Matrix {
            cells: [
                c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        };
        self.send_ok(
            METHOD_ASSEMBLY_TRANSFORM,
            &TransformOccurrenceArgs { id, transform },
            "Rotated component",
        )
    }

    fn commit_panel_replace(
        &mut self,
        spec: &PropertyPanelSpec,
        picks: &[(u64, String)],
    ) -> Result<String, String> {
        let id = first_pick_occurrence(picks, "Replace Component")?;
        let document = parse_numeric_id(&spec_text(spec, "replacement"), "Replace Component")?;
        self.send_ok(
            METHOD_ASSEMBLY_REPLACE,
            &ReplaceOccurrenceArgs { id, document },
            "Replaced component",
        )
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

    pub(super) fn apply_sliceless_assembly_field_change(
        &mut self,
        field_id: &str,
        value: &oblikovati_command_core::PanelValue,
    ) -> bool {
        if self.assembly_viewport.active_panel().is_none()
            || self.workspace.repl().active_tool().is_some()
        {
            return false;
        }
        if self
            .shell
            .property_panel_mut()
            .edit_field(field_id, value.clone())
            .is_none()
        {
            self.status_message = format!("unknown assembly panel field {field_id:?}");
        }
        true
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
