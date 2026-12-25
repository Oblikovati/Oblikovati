// SPDX-License-Identifier: GPL-2.0-only
//! The new part: a derived body for each kept part, and then the envelopes.

use super::{SimplifyWindow, SourcePart, preview::by_component, preview::shape_word};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiDetailRule, GuiEnvelopeScope, SIMPLIFY_DETAILS};
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn accept_simplify(&mut self) -> Result<(), String> {
        let window = self.frame.simplify.take();
        let window = window.ok_or("Simplify: expected an open window")?;
        let made = self.make_simplified(&window);
        if made.is_err() {
            // The user can correct the inputs, thus the window stays open.
            self.frame.simplify = Some(window);
            let _ = self.sync_display_from_workspace()?;
            return made;
        }
        self.frame.simplify = Some(window);
        self.end_simplify()?;
        self.status_message = "Ready".into();
        Ok(())
    }

    fn make_simplified(&mut self, window: &SimplifyWindow) -> Result<(), String> {
        window.find_refusal()?;
        let file = self.free_simplify_file(window)?;
        let args = CreateDocumentArgs {
            type_: "part".into(),
            name: window.draft.name.trim().to_owned(),
            sub_type: String::new(),
        };
        let made: DocumentInfo = self.assembly_reply(METHOD_DOCUMENTS_CREATE, &args)?;
        let made = DocumentId::new(made.id).map_err(|cause| cause.to_string())?;
        let filled = self.as_one_step("Simplify", |runtime| runtime.fill_simplified(window));
        if filled.is_err() {
            let closed = self.workspace.close_document(made, true);
            let _ = closed.map_err(|cause| cause.to_string())?;
            let shown = self.workspace.set_active_document(window.assembly);
            shown.map_err(|cause| cause.to_string())?;
            return filled;
        }
        let _ = self.frame.simplify_memory.files.insert(made, file);
        Ok(())
    }

    /// The first save of a new part writes the file from the window; false for other documents.
    pub(in crate::runtime) fn save_simplified(&mut self, id: DocumentId) -> Result<bool, String> {
        let Some(file) = self.frame.simplify_memory.files.get(&id).cloned() else {
            return Ok(false);
        };
        let saved = self
            .workspace
            .save_document_as(id, &file, &self.version, &mut self.guids);
        let _ = saved.map_err(|cause| cause.to_string())?;
        let _ = self.frame.simplify_memory.files.remove(&id);
        self.status_message = "Saved document".into();
        Ok(true)
    }

    /// The first save writes this file. A file that is there already is not replaced.
    fn free_simplify_file(&mut self, window: &SimplifyWindow) -> Result<PathBuf, String> {
        let draft = &window.draft;
        let name = draft.name.trim().trim_end_matches(".opd");
        let file = Path::new(draft.location.trim()).join(format!("{name}.opd"));
        let exists = self.workspace.has_file(&file);
        match exists.map_err(|cause| cause.to_string())? {
            true => Err(format!(
                "Simplify: {}: expected a new file name, but this file exists",
                file.display()
            )),
            false => Ok(file),
        }
    }

    fn fill_simplified(&mut self, window: &SimplifyWindow) -> Result<(), String> {
        let kept = window.kept_parts();
        let removed = removed_details(window);
        for part in &kept {
            let args = derive_args(window, part, &removed)?;
            let _ = self.add_simplified_feature("derive", args)?;
        }
        if window.draft.color_override {
            self.color_simplified(&kept)?;
        }
        self.add_envelopes(window, &kept)
    }

    fn add_simplified_feature(&mut self, kind: &str, args: Value) -> Result<Value, String> {
        let request = json!({ "kind": kind, "args": args });
        let reply: Value = self.assembly_reply(METHOD_FEATURES_ADD, &request)?;
        match reply["healthy"] == true {
            true => Ok(reply),
            false => Err(format!("Simplify: {kind} {args}: {}", reply["reason"])),
        }
    }

    /// The keys of the bodies in the new part, in the sequence of the derived parts.
    fn simplified_bodies(&mut self) -> Result<Vec<String>, String> {
        let listed: Value = self.assembly_reply(METHOD_BODY_LIST, &json!({}))?;
        let rows = listed["bodies"].as_array().cloned().unwrap_or_default();
        let key = |row: &Value| {
            let key = row["key"].as_str().map(str::to_owned);
            key.ok_or_else(|| format!("Simplify: body {row}: expected a key"))
        };
        rows.iter().map(key).collect()
    }

    fn color_simplified(&mut self, kept: &[&SourcePart]) -> Result<(), String> {
        if kept.iter().all(|part| part.appearance.is_none()) {
            return Ok(());
        }
        let keys = self.simplified_bodies()?;
        for (key, part) in keys.into_iter().zip(kept) {
            if let Some(appearance) = &part.appearance {
                let args = json!({ "scope": "body", "key": key, "appearanceId": appearance });
                let _: Value = self.assembly_reply(METHOD_MODEL_ASSIGN_APPEARANCE, &args)?;
            }
        }
        Ok(())
    }

    fn add_envelopes(
        &mut self,
        window: &SimplifyWindow,
        kept: &[&SourcePart],
    ) -> Result<(), String> {
        // One body has no other one that can hide it.
        let removes_internal = window.draft.remove_internal && kept.len() > 1;
        let scope = window.draft.envelope;
        let shape = shape_word(window.draft.shape);
        if removes_internal && scope != GuiEnvelopeScope::Top {
            let args = json!({ "removeInternal": true });
            let _ = self.add_simplified_feature("simplify", args)?;
        }
        let envelope = match scope {
            GuiEnvelopeScope::None => return Ok(()),
            GuiEnvelopeScope::Top => return self.add_top_envelopes(kept, shape),
            GuiEnvelopeScope::All => "allInOne",
            GuiEnvelopeScope::Parts => "each",
        };
        let args = json!({ "envelope": envelope, "envelopeType": shape });
        self.add_simplified_feature("simplify", args).map(drop)
    }

    /// The bodies of one component become one envelope.
    fn add_top_envelopes(&mut self, kept: &[&SourcePart], shape: &str) -> Result<(), String> {
        let mut keys = self.simplified_bodies()?.into_iter();
        for group in by_component(kept) {
            let bodies: Vec<_> = keys.by_ref().take(group.len()).collect();
            let args = json!({
                "envelope": "allInOne",
                "envelopeBodyKeys": bodies,
                "envelopeType": shape,
            });
            let _ = self.add_simplified_feature("simplify", args)?;
        }
        Ok(())
    }
}

fn removed_details(window: &SimplifyWindow) -> Vec<Value> {
    let kinds = SIMPLIFY_DETAILS.iter().zip(window.limits.details);
    let filters = window.draft.details.iter().zip(kinds);
    let used = filters.filter(|(filter, _)| filter.rule != GuiDetailRule::None);
    let removed = used.map(|(_, ((kind, _), max))| match max {
        Some(max) => json!({ "kind": kind.to_ascii_lowercase(), "max_cm": max }),
        None => json!({ "kind": kind.to_ascii_lowercase() }),
    });
    removed.collect()
}

fn derive_args(
    window: &SimplifyWindow,
    part: &SourcePart,
    removed: &[Value],
) -> Result<Value, String> {
    let file = part.file.as_ref();
    let file = file.ok_or_else(|| format!("{}: expected a saved part", part.name))?;
    let assembly = window
        .file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    Ok(json!({
        "sourcePath": file,
        // The browser shows from which assembly and component the body comes.
        "name": format!("{assembly}: {}", part.name),
        "component": {
            "assembly": window.file,
            "occurrence": part.name,
            "placement": part.placement,
            "removed": removed,
            "fill_voids": window.draft.fill_voids,
        },
    }))
}
