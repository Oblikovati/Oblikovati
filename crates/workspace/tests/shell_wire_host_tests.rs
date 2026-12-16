// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for application shell, preferences, ribbon, UI chrome,
//! windows/tabs, views, and document settings wire methods on [`WorkspaceHost`].
#![allow(unused_crate_dependencies)]

use oblikovati_api::{
    client::Client,
    types::{
        BASE_ENVIRONMENT, LAYOUT_TWO_H, SKETCH_ENVIRONMENT, STARTUP_EMPTY_WORKSPACE,
        SketchSettings, Variant, VariantValue,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};

struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("4f424c4b-5348-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}

#[test]
fn supported_methods_advertise_shell_wire_endpoints() {
    let methods = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for expected in [
        METHOD_APPLICATION_GET_HUD_OPTIONS,
        METHOD_APPLICATION_SET_HUD_OPTIONS,
        METHOD_DISPLAY_GET_OPTIONS,
        METHOD_DISPLAY_SET_OPTIONS,
        METHOD_THEME_LIST,
        METHOD_THEME_ACTIVE,
        METHOD_OPTIONS_LIST_GROUPS,
        METHOD_OPTIONS_GET_GROUP,
        METHOD_OPTIONS_SET_GROUP,
        METHOD_KEYMAP_LIST,
        METHOD_KEYMAP_SET_CHORD,
        METHOD_KEYMAP_SET_ALIAS,
        METHOD_KEYMAP_RESET,
        METHOD_KEYMAP_RESET_ALL,
        METHOD_KEYMAP_EXPORT,
        METHOD_KEYMAP_IMPORT,
        METHOD_LANGUAGE_INFO,
        METHOD_FONTS_LIST,
        METHOD_RIBBON_LIST,
        METHOD_STATUS_GET_TEXT,
        METHOD_STATUS_SET_TEXT,
        METHOD_UI_LIST_ENVIRONMENTS,
        METHOD_UI_ACTIVATE_ENVIRONMENT,
        METHOD_UI_REGISTER_ENVIRONMENT,
        METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
        METHOD_UI_EXIT_PARALLEL_ENVIRONMENT,
        METHOD_UI_GET_MARKING_MENU,
        METHOD_UI_SET_MARKING_MENU,
        METHOD_UI_GET_OBJECT_VISIBILITY,
        METHOD_UI_SET_OBJECT_VISIBILITY,
        METHOD_UI_GET_WORKSPACE_LAYOUT,
        METHOD_UI_SET_WORKSPACE_LAYOUT,
        METHOD_UI_SET_CONTEXT_MENU,
        METHOD_WINDOWS_LIST_FRAMES,
        METHOD_WINDOWS_LIST_TABS,
        METHOD_WINDOWS_ACTIVATE_TAB,
        METHOD_WINDOWS_CLOSE_TAB,
        METHOD_VIEWS_LIST,
        METHOD_VIEWS_ADD,
        METHOD_VIEWS_ACTIVATE,
        METHOD_VIEWS_CLOSE,
        METHOD_VIEWS_RENAME,
        METHOD_VIEWS_GET_LAYOUT,
        METHOD_VIEWS_SET_LAYOUT,
        METHOD_VIEWS_LIST_NAMED,
        METHOD_VIEWS_CAPTURE_NAMED,
        METHOD_VIEWS_RESTORE_NAMED,
        METHOD_VIEWS_DELETE_NAMED,
        METHOD_DOCUMENTS_CLOSE_ALL,
        METHOD_DOCUMENTS_BATCH_SAVE,
        METHOD_DOCUMENTS_SAVE_COPY_AS,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        METHOD_DOCUMENTS_GET_PROPERTY,
        METHOD_DOCUMENTS_SET_PROPERTY,
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
    ] {
        assert!(
            methods.iter().any(|m| m == expected),
            "missing method {expected}"
        );
    }
}

#[test]
fn shell_prefs_hud_options_themes_keymap_language_and_fonts_round_trip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let client = Client::new(&host);

    let mut hud = client.application().hud_options().unwrap();
    assert!(hud.enabled);
    hud.enabled = false;
    assert!(!client.application().set_hud_options(&hud).unwrap().enabled);

    let mut disp = client.display().options().unwrap();
    disp.use_ray_tracing = true;
    assert!(client.display().set_options(&disp).unwrap().use_ray_tracing);

    let themes = client.theme().list().unwrap().themes.unwrap();
    assert!(themes.len() >= 2);
    let active = client.theme().active().unwrap();
    assert!(!active.name.is_empty());

    let groups = client.options().groups().unwrap().groups.unwrap();
    assert_eq!(groups.len(), 5);
    let mut general = client
        .options()
        .get_group(&GetOptionGroupArgs {
            group: OPTION_GROUP_GENERAL.into(),
        })
        .unwrap();
    general.general.as_mut().unwrap().startup_action = STARTUP_EMPTY_WORKSPACE;
    client.options().set_general(&general).unwrap();
    assert_eq!(
        client
            .options()
            .get_group(&GetOptionGroupArgs {
                group: OPTION_GROUP_GENERAL.into(),
            })
            .unwrap()
            .general
            .unwrap()
            .startup_action,
        STARTUP_EMPTY_WORKSPACE
    );

    let bindings = client.keymap().list().unwrap().bindings.unwrap();
    assert!(!bindings.is_empty());
    let exported = client.keymap().export().unwrap();
    client.keymap().reset_all().unwrap();
    client.keymap().import(&exported).unwrap();

    assert_eq!(client.help().language_info().unwrap().locale, "en-US");
    assert!(!client.fonts().list().unwrap().faces.unwrap().is_empty());
}

#[test]
fn shell_ui_ribbon_status_envs_marking_menu_visibility_and_layout() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let client = Client::new(&host);

    let ribbon = client.ribbon().list().unwrap();
    assert!(!ribbon.tabs.unwrap_or_default().is_empty());

    client
        .status()
        .set_text(&SetStatusTextArgs {
            text: "Sketching".into(),
        })
        .unwrap();
    assert_eq!(client.status().text().unwrap().text, "Sketching");

    client
        .ui()
        .register_parallel_environment(&RegisterParallelEnvironmentArgs {
            environment: EnvironmentSpec {
                id: "com.test.fea".into(),
                display_name: "Stress Analysis".into(),
                exit_label: "Finish Stress".into(),
                ..Default::default()
            },
        })
        .unwrap();
    client
        .ui()
        .activate_parallel_environment(&ActivateParallelEnvironmentArgs {
            id: "com.test.fea".into(),
        })
        .unwrap();
    let envs = client
        .ribbon()
        .environments()
        .unwrap()
        .environments
        .unwrap();
    assert!(envs.iter().any(|e| e.id == "com.test.fea" && e.active));
    client.ui().exit_parallel_environment().unwrap();

    let mut menu = client
        .ui()
        .marking_menu(&GetMarkingMenuArgs {
            environment: SKETCH_ENVIRONMENT,
        })
        .unwrap();
    menu.quadrants = None;
    client
        .ui()
        .set_marking_menu(&SetMarkingMenuArgs { menu: menu.clone() })
        .unwrap();
    assert_eq!(
        client
            .ui()
            .marking_menu(&GetMarkingMenuArgs {
                environment: SKETCH_ENVIRONMENT,
            })
            .unwrap(),
        menu
    );

    let mut vis = client.ui().object_visibility().unwrap();
    vis.work_planes = false;
    client
        .ui()
        .set_object_visibility(&SetObjectVisibilityArgs {
            visibility: vis.clone(),
        })
        .unwrap();
    assert!(!client.ui().object_visibility().unwrap().work_planes);

    let layout = WorkspaceLayoutSpec {
        environment_id: "part".into(),
        left_width_px: 280,
        ..Default::default()
    };
    client
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs {
            layout: layout.clone(),
        })
        .unwrap();
    assert_eq!(client.ui().workspace_layout().unwrap().left_width_px, 280);

    client
        .ui()
        .activate_environment(&ActivateEnvironmentArgs {
            environment: BASE_ENVIRONMENT,
        })
        .unwrap();
}

#[test]
fn shell_windows_views_named_views_and_document_extensions() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let client = Client::new(&host);

    let d1 = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "Bracket".into(),
            sub_type: String::new(),
        })
        .unwrap();
    let d2 = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "Plate".into(),
            sub_type: String::new(),
        })
        .unwrap();

    assert_eq!(client.windows().frames().unwrap().frames.unwrap().len(), 1);
    let tabs = client.windows().tabs().unwrap().tabs.unwrap();
    assert_eq!(tabs.len(), 2);
    client
        .windows()
        .activate_tab(&ActivateViewTabArgs { document: d1.id })
        .unwrap();
    let added = client
        .views()
        .add(&AddViewArgs {
            document: d1.id,
            name: "Iso Copy".into(),
            copy_active_camera: true,
        })
        .unwrap();
    assert_eq!(added.name, "Iso Copy");
    let renamed = client
        .views()
        .rename(&RenameViewArgs {
            document: d1.id,
            index: 1,
            name: "Section Check".into(),
        })
        .unwrap();
    assert_eq!(renamed.name, "Section Check");
    client
        .views()
        .activate(&ActivateViewArgs {
            document: d1.id,
            index: 1,
        })
        .unwrap();
    let layout = client
        .views()
        .set_layout(&SetLayoutArgs {
            document: d1.id,
            layout: LAYOUT_TWO_H,
        })
        .unwrap();
    assert_eq!(layout.layout, LAYOUT_TWO_H);
    client
        .views()
        .capture_named(&CaptureNamedViewArgs {
            document: d1.id,
            name: "HomeSnap".into(),
        })
        .unwrap();
    assert_eq!(
        client
            .views()
            .list_named(&ListViewsArgs { document: d1.id })
            .unwrap()
            .views
            .unwrap()
            .len(),
        1
    );
    client
        .views()
        .restore_named(&NamedViewRefArgs {
            document: d1.id,
            name: "HomeSnap".into(),
        })
        .unwrap();
    client
        .views()
        .delete_named(&NamedViewRefArgs {
            document: d1.id,
            name: "HomeSnap".into(),
        })
        .unwrap();
    client
        .views()
        .close(&CloseViewArgs {
            document: d1.id,
            index: 1,
        })
        .unwrap();

    let author_val = Variant {
        value: VariantValue::String("Ada".into()),
        unit: String::new(),
    };
    client
        .documents()
        .set_property(&SetPropertyArgs {
            document: d1.id,
            set: "Summary".into(),
            name: "Author".into(),
            value: author_val.clone(),
        })
        .unwrap();
    let prop = client
        .documents()
        .get_property(&GetPropertyArgs {
            document: d1.id,
            set: "Summary".into(),
            name: "Author".into(),
        })
        .unwrap();
    assert_eq!(prop.property.value, author_val);
    assert_eq!(
        client
            .documents()
            .list_properties(&ListPropertiesArgs { document: d1.id })
            .unwrap()
            .properties
            .unwrap()
            .len(),
        1
    );

    let sketch_settings = SketchSettings {
        infer_constraints: true,
        ..Default::default()
    };
    let updated_sketch = client
        .documents()
        .set_sketch_settings(&SetSketchSettingsArgs {
            document: d1.id,
            settings: sketch_settings,
        })
        .unwrap();
    assert!(updated_sketch.settings.infer_constraints);

    let mut disp_settings = client
        .display()
        .settings(&GetDisplaySettingsArgs {
            document: d1.id.to_string(),
        })
        .unwrap();
    disp_settings.display_silhouettes = true;
    assert!(
        client
            .display()
            .set_settings(&SetDisplaySettingsArgs {
                document: d1.id.to_string(),
                settings: disp_settings,
            })
            .unwrap()
            .display_silhouettes
    );

    let copy_res = client
        .documents()
        .save_copy_as(&SaveCopyAsArgs {
            document: d1.id,
            target_file_name: "/mem/copy-part.opd".into(),
            metadata: None,
        })
        .unwrap();
    assert!(copy_res.full_document_name.ends_with("copy-part.opd"));

    let batch_res = client
        .documents()
        .batch_save(&BatchSaveArgs {
            operation: "save".into(),
            items: Some(vec![
                BatchSaveItem {
                    document: d1.id,
                    target_file_name: "/mem/batch-d1.opd".into(),
                },
                BatchSaveItem {
                    document: 99999,
                    target_file_name: "/mem/missing.opd".into(),
                },
            ]),
        })
        .unwrap();
    assert_eq!(batch_res.results.as_deref().map(<[_]>::len), Some(2));

    client
        .windows()
        .close_tab(&CloseViewTabArgs {
            document: d2.id,
            force: true,
        })
        .unwrap();
    let closed = client
        .documents()
        .close_all(&CloseAllDocumentsArgs { force: true })
        .unwrap();
    assert_eq!(closed.closed, 1);
}
