// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for application shell, preferences, ribbon, UI chrome,
//! windows/tabs, views, and document settings wire methods on [`WorkspaceHost`].
#![allow(unused_crate_dependencies)]

use oblikovati_api::{
    client::Client,
    types::{
        BASE_ENVIRONMENT, LAYOUT_SINGLE, OVERRIDE_DISPLAY_MODE_SOURCE, SKETCH_ENVIRONMENT,
        STARTUP_EMPTY_WORKSPACE, SketchSettings, Variant, VariantValue, WIREFRAME_RENDERING,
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

/// Every shell, preference, chrome, window, view, and document-settings method of #4307.
const SHELL_WIRE_METHODS: &[&str] = &[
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
    METHOD_INTERACTION_STATE,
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
];

type ShellClient<'h, 'w> = Client<&'h WorkspaceHost<'w, MemoryDocumentFiles>>;

/// Run one wire check against a fresh in-memory workspace host.
fn with_shell_client(check: fn(&ShellClient<'_, '_>)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(0);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    check(&Client::new(&host));
}

fn create_part(client: &ShellClient<'_, '_>, name: &str) -> u64 {
    client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            sub_type: String::new(),
        })
        .unwrap()
        .id
}

#[test]
fn supported_methods_advertise_shell_wire_endpoints() {
    let methods = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for expected in SHELL_WIRE_METHODS {
        assert!(
            methods.iter().any(|m| m == expected),
            "missing method {expected}"
        );
    }
}

#[test]
fn interaction_state_reports_the_active_tool_and_the_open_transaction() {
    with_shell_client(|client| {
        let idle = client.interaction().state().unwrap();
        assert!(!idle.busy && idle.active_tool.is_empty() && !idle.in_transaction);
        let _ = create_part(client, "Busy");
        client
            .transactions()
            .begin(&TransactionBeginArgs {
                label: "Remote gate".into(),
            })
            .unwrap();
        let open = client.interaction().state().unwrap();
        assert!(open.busy && open.in_transaction);
    });
}

#[test]
fn shell_prefs_hud_and_display_options_round_trip() {
    with_shell_client(|client| {
        let mut hud = client.application().hud_options().unwrap();
        hud.create_dimensions_on_value_input = !hud.create_dimensions_on_value_input;
        assert_eq!(client.application().set_hud_options(&hud).unwrap(), hud);
        // The sketch options are the only store of these values.
        assert_eq!(client.application().hud_options().unwrap(), hud);

        let mut disp = client.display().options().unwrap();
        disp.new_window_display_mode = WIREFRAME_RENDERING;
        assert_eq!(client.display().set_options(&disp).unwrap(), disp);
    });
}

#[test]
fn shell_prefs_themes_and_option_groups_round_trip() {
    with_shell_client(|client| {
        let themes = client.theme().list().unwrap().themes.unwrap();
        assert!(themes.len() >= 2);
        assert!(!client.theme().active().unwrap().name.is_empty());

        let groups = client.options().groups().unwrap().groups.unwrap();
        assert_eq!(groups.len(), 5);
        let mut general = general_option_group(client);
        general.general.as_mut().unwrap().startup_action = STARTUP_EMPTY_WORKSPACE;
        client.options().set_general(&general).unwrap();
        let stored = general_option_group(client).general.unwrap();
        assert_eq!(stored.startup_action, STARTUP_EMPTY_WORKSPACE);
    });
}

fn general_option_group(client: &ShellClient<'_, '_>) -> OptionGroupView {
    client
        .options()
        .get_group(&GetOptionGroupArgs {
            group: OPTION_GROUP_GENERAL.into(),
        })
        .unwrap()
}

#[test]
fn shell_prefs_keymap_language_and_fonts_round_trip() {
    with_shell_client(|client| {
        let bindings = client.keymap().list().unwrap().bindings.unwrap();
        assert!(!bindings.is_empty());
        let exported = client.keymap().export().unwrap();
        client.keymap().reset_all().unwrap();
        client.keymap().import(&exported).unwrap();

        let locale = client.help().language_info().unwrap().locale;
        assert!(!locale.is_empty() && !locale.contains('_'));
        assert!(!client.fonts().list().unwrap().faces.unwrap().is_empty());
    });
}

#[test]
fn shell_ui_ribbon_and_status_text_round_trip() {
    with_shell_client(|client| {
        let ribbon = client.ribbon().list().unwrap();
        assert!(!ribbon.tabs.unwrap_or_default().is_empty());
        let text = SetStatusTextArgs {
            text: "Sketching".into(),
        };
        client.status().set_text(&text).unwrap();
        assert_eq!(client.status().text().unwrap().text, "Sketching");
    });
}

#[test]
fn shell_ui_parallel_environment_activates_and_exits() {
    with_shell_client(|client| {
        register_stress_environment(client);
        let id = "com.test.fea".to_owned();
        let activate = ActivateParallelEnvironmentArgs { id };
        client
            .ui()
            .activate_parallel_environment(&activate)
            .unwrap();
        let envs = client.ribbon().environments().unwrap().environments;
        let envs = envs.unwrap();
        assert!(envs.iter().any(|e| e.id == "com.test.fea" && e.active));
        client.ui().exit_parallel_environment().unwrap();
    });
}

fn register_stress_environment(client: &ShellClient<'_, '_>) {
    let environment = EnvironmentSpec {
        id: "com.test.fea".into(),
        display_name: "Stress Analysis".into(),
        exit_label: "Finish Stress".into(),
        ..Default::default()
    };
    let args = RegisterParallelEnvironmentArgs { environment };
    client.ui().register_parallel_environment(&args).unwrap();
}

#[test]
fn shell_ui_marking_menu_round_trips() {
    with_shell_client(|client| {
        let args = GetMarkingMenuArgs {
            environment: SKETCH_ENVIRONMENT,
        };
        let mut menu = client.ui().marking_menu(&args).unwrap();
        menu.quadrants = None;
        let set = SetMarkingMenuArgs { menu: menu.clone() };
        client.ui().set_marking_menu(&set).unwrap();
        assert_eq!(client.ui().marking_menu(&args).unwrap(), menu);
    });
}

#[test]
fn shell_ui_object_visibility_round_trips() {
    with_shell_client(|client| {
        let mut visibility = client.ui().object_visibility().unwrap();
        visibility.work_planes = false;
        let vis_args = SetObjectVisibilityArgs { visibility };
        client.ui().set_object_visibility(&vis_args).unwrap();
        assert!(!client.ui().object_visibility().unwrap().work_planes);
    });
}

#[test]
fn shell_ui_workspace_layout_round_trips_and_base_environment_activates() {
    with_shell_client(|client| {
        let layout = WorkspaceLayoutSpec {
            environment_id: "part".into(),
            left_width_px: 280,
            ..Default::default()
        };
        let layout_args = SetWorkspaceLayoutArgs { layout };
        client.ui().set_workspace_layout(&layout_args).unwrap();
        assert_eq!(client.ui().workspace_layout().unwrap().left_width_px, 280);
        let environment = BASE_ENVIRONMENT;
        let base = ActivateEnvironmentArgs { environment };
        client.ui().activate_environment(&base).unwrap();
    });
}

#[test]
fn shell_windows_list_one_frame_and_a_tab_per_document() {
    with_shell_client(|client| {
        let d1 = create_part(client, "Bracket");
        create_part(client, "Plate");
        assert_eq!(client.windows().frames().unwrap().frames.unwrap().len(), 1);
        assert_eq!(client.windows().tabs().unwrap().tabs.unwrap().len(), 2);
        let tab = ActivateViewTabArgs { document: d1 };
        client.windows().activate_tab(&tab).unwrap();
    });
}

#[test]
fn shell_views_add_and_rename() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket");
        assert_eq!(add_iso_copy_view(client, document), "Iso Copy");
        let name = "Section Check".to_owned();
        let rename = RenameViewArgs {
            document,
            index: 1,
            name,
        };
        let renamed = client.views().rename(&rename).unwrap();
        assert_eq!(renamed.name, "Section Check");
    });
}

#[test]
fn shell_views_activate_set_layout_and_close() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket");
        add_iso_copy_view(client, document);
        let view = ActivateViewArgs { document, index: 1 };
        client.views().activate(&view).unwrap();
        let layout = LAYOUT_SINGLE;
        let set = SetLayoutArgs { document, layout };
        assert_eq!(client.views().set_layout(&set).unwrap().layout, layout);
        let close = CloseViewArgs { document, index: 1 };
        client.views().close(&close).unwrap();
    });
}

fn add_iso_copy_view(client: &ShellClient<'_, '_>, document: u64) -> String {
    let add = AddViewArgs {
        document,
        name: "Iso Copy".into(),
        copy_active_camera: true,
    };
    client.views().add(&add).unwrap().name
}

#[test]
fn shell_named_views_capture_list_restore_and_delete() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket");
        let name = "HomeSnap".to_owned();
        let capture = CaptureNamedViewArgs {
            document,
            name: name.clone(),
        };
        client.views().capture_named(&capture).unwrap();
        let listed = client
            .views()
            .list_named(&ListViewsArgs { document })
            .unwrap();
        assert_eq!(listed.views.unwrap().len(), 1);
        let named = NamedViewRefArgs { document, name };
        client.views().restore_named(&named).unwrap();
        client.views().delete_named(&named).unwrap();
    });
}

#[test]
fn shell_document_properties_set_get_and_list() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket");
        let value = Variant {
            value: VariantValue::String("Ada".into()),
            unit: String::new(),
        };
        set_author_property(client, document, value.clone());
        let (set, name) = ("Summary".to_owned(), "Author".to_owned());
        let get = GetPropertyArgs {
            document,
            set,
            name,
        };
        let prop = client.documents().get_property(&get).unwrap();
        assert_eq!(prop.property.value, value);
        let list = ListPropertiesArgs { document };
        let listed = client.documents().list_properties(&list).unwrap();
        assert_eq!(listed.properties.unwrap().len(), 1);
    });
}

fn set_author_property(client: &ShellClient<'_, '_>, document: u64, value: Variant) {
    let args = SetPropertyArgs {
        document,
        set: "Summary".into(),
        name: "Author".into(),
        value,
    };
    client.documents().set_property(&args).unwrap();
}

#[test]
fn shell_document_sketch_settings_round_trip() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket");
        let settings = SketchSettings {
            infer_constraints: true,
            ..Default::default()
        };
        let sketch = SetSketchSettingsArgs { document, settings };
        let updated = client.documents().set_sketch_settings(&sketch).unwrap();
        assert!(updated.settings.infer_constraints);
    });
}

#[test]
fn shell_document_display_settings_round_trip() {
    with_shell_client(|client| {
        let document = create_part(client, "Bracket").to_string();
        let get = GetDisplaySettingsArgs {
            document: document.clone(),
        };
        let mut settings = client.display().settings(&get).unwrap();
        settings.display_mode_source = OVERRIDE_DISPLAY_MODE_SOURCE;
        settings.new_window_display_mode = WIREFRAME_RENDERING;
        let set = SetDisplaySettingsArgs { document, settings };
        let updated = client.display().set_settings(&set).unwrap();
        assert_eq!(updated.new_window_display_mode, WIREFRAME_RENDERING);
    });
}

#[test]
fn shell_close_tab_and_close_all_documents() {
    with_shell_client(|client| {
        create_part(client, "Bracket");
        let plate = create_part(client, "Plate");
        let tab = CloseViewTabArgs {
            document: plate,
            force: true,
        };
        client.windows().close_tab(&tab).unwrap();
        let closed = client
            .documents()
            .close_all(&CloseAllDocumentsArgs { force: true })
            .unwrap();
        assert_eq!(closed.closed, 1);
    });
}
