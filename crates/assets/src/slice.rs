// SPDX-License-Identifier: GPL-2.0-only
//! Material & Appearance command slices and `materials.*` / `appearances.*` / `colorSchemes.*` wire dispatch.

use crate::catalog::{AssetCatalog, AssignmentTarget, DocumentAssets};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, CustomViewId, InteractiveTool, PanelMode, PropertyPanelSpec, ShortcutChord,
    Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::{BodyKey, DomainError, FaceKey, OccurrenceId};
use serde_json::{Value, json};

struct AssetTool {
    command_id: &'static str,
    title: &'static str,
    custom_view: Option<CustomViewId>,
}

impl InteractiveTool for AssetTool {
    fn command_id(&self) -> &str {
        self.command_id
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new(self.command_id, self.title, PanelMode::Create);
        if let Some(view) = &self.custom_view {
            spec = spec.with_custom_view(view.clone());
        }
        spec
    }

    fn prompt(&self) -> &str {
        "Select asset or target geometry"
    }

    fn is_dimension_input_focused(&self) -> bool {
        false
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        match input {
            ToolInput::Confirm => Ok(ToolStepOutcome::Commit {
                summary: format!("Completed {}", self.title),
            }),
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
            _ => Ok(ToolStepOutcome::Continue {
                prompt: self.prompt().to_owned(),
                dimension_box_focused: false,
            }),
        }
    }
}

struct AssetCommandSlice {
    id: &'static str,
    display_name: &'static str,
    alias: &'static str,
    chord: &'static str,
    wire_method: &'static str,
    custom_view: Option<CustomViewId>,
}

impl CommandSlice for AssetCommandSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let mut desc = CommandDescriptor::new(self.id, self.display_name);
        desc.tab = "Tools".into();
        desc.panel = "Material and Appearance".into();
        desc.alias = self.alias.into();
        desc.environment = Environment(0);
        desc.keywords = vec!["material".into(), "appearance".into(), "pbr".into()];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            id: self.id.to_ascii_lowercase(),
            command_id: self.id.into(),
            label: self.display_name.into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: ShortcutChord::parse(self.chord).ok(),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        Surface::Provided(CommandGrammar::new(
            self.alias,
            &[self.alias],
            self.alias,
            &["Select material or appearance"],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let mut spec = PropertyPanelSpec::new(self.id, self.display_name, PanelMode::Create);
        if let Some(view) = &self.custom_view {
            spec = spec.with_custom_view(view.clone());
        }
        Surface::Provided(spec)
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(AssetTool {
            command_id: self.id,
            title: self.display_name,
            custom_view: self.custom_view.clone(),
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        Surface::Provided(WireMethodSpec {
            method: self.wire_method.into(),
            summary: self.display_name.into(),
            args_schema_json: "{}".into(),
        })
    }
}

/// Register Material Browser, Appearance Browser, Clear Appearance, and Adjust Appearance slices.
pub fn register_assets_slices(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    let slices = [
        AssetCommandSlice {
            id: "Tools.MaterialBrowser",
            display_name: "Material Browser",
            alias: "MAT",
            chord: "Ctrl+Shift+M",
            wire_method: "materials.list",
            custom_view: None,
        },
        AssetCommandSlice {
            id: "Tools.AppearanceBrowser",
            display_name: "Appearance Browser",
            alias: "APP",
            chord: "Ctrl+Shift+A",
            wire_method: "appearances.list",
            custom_view: Some(CustomViewId::AppearanceEditor),
        },
        AssetCommandSlice {
            id: "Tools.ClearAppearance",
            display_name: "Clear Appearance",
            alias: "CLEARAPP",
            chord: "Ctrl+Alt+C",
            wire_method: "model.assignAppearance",
            custom_view: None,
        },
        AssetCommandSlice {
            id: "Tools.AdjustAppearance",
            display_name: "Adjust Appearance",
            alias: "ADJAPP",
            chord: "Ctrl+Alt+A",
            wire_method: "appearances.update",
            custom_view: Some(CustomViewId::AppearanceEditor),
        },
    ];
    for slice in &slices {
        catalog.register_slice(slice)?;
    }
    Ok(())
}

/// Dispatch `materials.*`, `appearances.*`, `model.assign*`, and `colorSchemes.*` wire calls.
pub fn handle_assets_wire(
    assets: &mut DocumentAssets,
    catalog: &AssetCatalog,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "materials.list" => Ok(json!({
            "materials": assets.materials().map(|m| json!({"id": m.id, "displayName": m.display_name, "density": m.density_g_cm3})).collect::<Vec<_>>()
        })),
        "appearances.list" => Ok(json!({
            "appearances": assets.appearances().map(|a| json!({"id": a.id, "displayName": a.display_name, "family": format!("{:?}", a.family)})).collect::<Vec<_>>()
        })),
        "appearances.create" => {
            let base = req_str(params, "baseId")?;
            let id = req_str(params, "id")?;
            let name = params.get("name").and_then(Value::as_str).unwrap_or(id);
            let generic = params
                .get("asGeneric")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let created = assets.create_appearance(base, id, name, generic)?;
            Ok(json!({"id": created.id, "displayName": created.display_name}))
        }
        "model.assignMaterial" => {
            let id = req_str(params, "id")?;
            assets.assign_material(id)?;
            Ok(json!({"ok": true, "materialId": id}))
        }
        "model.assignAppearance" => {
            let target = parse_target(params)?;
            if let Some(id) = params.get("id").and_then(Value::as_str)
                && !id.is_empty()
            {
                assets.assign_appearance(target, id)?;
            } else {
                assets.clear_appearance(&target);
            }
            Ok(json!({"ok": true}))
        }
        "colorSchemes.list" => Ok(json!({
            "active": assets.active_color_scheme_id(),
            "schemes": catalog.color_schemes().map(|s| json!({"id": s.id, "displayName": s.display_name})).collect::<Vec<_>>()
        })),
        "colorSchemes.set" => {
            let id = req_str(params, "id")?;
            if catalog.color_scheme(id).is_none() {
                return Err(DomainError::NotFound {
                    kind: "ColorScheme",
                    key: id.to_owned(),
                });
            }
            assets.set_active_color_scheme(id);
            Ok(json!({"ok": true, "active": id}))
        }
        _ => Err(DomainError::NotFound {
            kind: "AssetsWireMethod",
            key: method.to_owned(),
        }),
    }
}

fn req_str<'a>(params: &'a Value, field: &'static str) -> Result<&'a str, DomainError> {
    params
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| DomainError::invalid_id(field, params.to_string(), "a JSON string field"))
}

fn parse_target(params: &Value) -> Result<AssignmentTarget, DomainError> {
    if let Some(occ) = params.get("occurrenceId").and_then(Value::as_u64) {
        return Ok(AssignmentTarget::Occurrence(OccurrenceId::try_new(occ)?));
    }
    if let Some(face) = params.get("faceKey").and_then(Value::as_str) {
        return Ok(AssignmentTarget::Face(FaceKey::parse(face)?));
    }
    if let Some(body) = params.get("bodyKey").and_then(Value::as_str) {
        return Ok(AssignmentTarget::Body(BodyKey::parse(body)?));
    }
    Ok(AssignmentTarget::Document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_command_core::CommandToken;

    #[test]
    fn asset_tool_and_target_parsing_cover_all_paths() {
        let slice = AssetCommandSlice {
            id: "Tools.AppearanceBrowser",
            display_name: "Appearance Browser",
            alias: "APP",
            chord: "Ctrl+Shift+A",
            wire_method: "appearances.list",
            custom_view: Some(CustomViewId::AppearanceEditor),
        };
        assert!(slice.ui_panel_spec().is_provided());
        let mut tool = slice.start_tool().provided().unwrap();
        assert_eq!(tool.command_id(), "Tools.AppearanceBrowser");
        assert!(!tool.is_dimension_input_focused());
        assert_eq!(
            tool.panel_spec().custom_view,
            Some(CustomViewId::AppearanceEditor)
        );
        assert!(matches!(
            tool.apply_input(ToolInput::CommandToken(CommandToken::Word("steel".into())))
                .unwrap(),
            ToolStepOutcome::Continue { .. }
        ));
        assert!(matches!(
            tool.apply_input(ToolInput::Confirm).unwrap(),
            ToolStepOutcome::Commit { .. }
        ));
        assert!(matches!(
            tool.apply_input(ToolInput::Cancel).unwrap(),
            ToolStepOutcome::Cancelled
        ));
        assert!(matches!(
            parse_target(&json!({"occurrenceId": 2})).unwrap(),
            AssignmentTarget::Occurrence(_)
        ));
        assert!(matches!(
            parse_target(&json!({"faceKey": "f1"})).unwrap(),
            AssignmentTarget::Face(_)
        ));
        assert_eq!(
            parse_target(&json!({})).unwrap(),
            AssignmentTarget::Document
        );
    }
}
