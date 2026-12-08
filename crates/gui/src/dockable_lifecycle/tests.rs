// SPDX-License-Identifier: GPL-2.0-only
use super::*;
struct ExampleOwner;
impl crate::dockable_window::DockableWindow for ExampleOwner {}

#[derive(Default)]
struct ClosedWindows(Vec<String>);
impl ClosedWindows {
    fn reconcile(&mut self, registry: &mut DockRegistry) -> bool {
        registry
            .reconcile(|title| self.0.push(title.to_string_lossy().into_owned()))
            .unwrap()
    }
}

#[test]
fn explicit_close_is_reported_once_after_a_suspension() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Example", &state)
        .unwrap();
    state.set_open(true);
    assert!(!closed.reconcile(&mut registry));
    state.set_visibility(DockVisibility::Suspended);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Example"]);
    state.set_open(false);
    assert!(!closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Example"]);
    assert!(!closed.reconcile(&mut registry));
}

#[test]
fn reopening_before_reconciliation_preserves_the_tab() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Example", &state)
        .unwrap();
    state.set_open(true);
    closed.reconcile(&mut registry);
    state.set_open(false);
    state.set_open(true);
    assert!(!closed.reconcile(&mut registry));
    assert!(state.is_open());
}

#[test]
fn dropping_an_open_owner_closes_its_tab() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Example", &state)
        .unwrap();
    state.set_open(true);
    closed.reconcile(&mut registry);
    drop(state);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Example"]);
    assert!(!closed.reconcile(&mut registry));
}

#[test]
fn registration_refuses_a_title_with_a_nul() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let error = registry
        .register::<ExampleOwner>("bad\0title", &state)
        .unwrap_err();
    assert!(error.contains("bad\\0title"));
    assert!(error.contains("NUL-free"));
}

#[test]
fn duplicate_owner_registration_is_rejected() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    registry
        .register::<ExampleOwner>("Example", &state)
        .unwrap();
    let error = registry
        .register::<ExampleOwner>("Again", &state)
        .unwrap_err();
    assert!(error.contains("one registration"));
}

#[test]
fn duplicate_active_imgui_identities_are_rejected() {
    let first = DockableState::default();
    let second = DockableState::default();
    let mut registry = DockRegistry::default();
    registry
        .register::<ExampleOwner>("First###shared", &first)
        .unwrap();
    registry
        .register::<ExampleOwner>("Second###shared", &second)
        .unwrap();
    first.set_open(true);
    second.set_open(true);
    let error = registry
        .reconcile(|_| panic!("duplicate should not close a window"))
        .unwrap_err();
    assert!(error.contains("###shared"));
}

#[test]
fn dynamic_title_keeps_its_stable_identity() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("First###shared", &state)
        .unwrap();
    state.set_open(true);
    assert!(!closed.reconcile(&mut registry));
    state.set_title("Second###shared").unwrap();
    assert!(!closed.reconcile(&mut registry));
    state.set_open(false);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Second###shared"]);
}

#[test]
fn dropped_owner_does_not_close_a_new_owner_with_the_same_identity() {
    let first = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("First###shared", &first)
        .unwrap();
    first.set_open(true);
    closed.reconcile(&mut registry);
    drop(first);
    let second = DockableState::default();
    registry
        .register::<ExampleOwner>("Second###shared", &second)
        .unwrap();
    second.set_open(true);
    assert!(!closed.reconcile(&mut registry));
    assert!(closed.0.is_empty());
}

#[test]
fn closing_a_window_does_not_close_a_different_instance() {
    let first = DockableState::default();
    let second = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Window###one", &first)
        .unwrap();
    registry
        .register::<ExampleOwner>("Window###two", &second)
        .unwrap();
    first.set_open(true);
    second.set_open(true);
    closed.reconcile(&mut registry);
    first.set_open(false);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Window###one"]);
    assert!(second.is_open());
}

#[derive(Default)]
struct DockableTypeInventory(std::collections::BTreeSet<String>);
impl<'ast> syn::visit::Visit<'ast> for DockableTypeInventory {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let dockable = item.trait_.as_ref().is_some_and(|(_, path, _)| {
            path.segments
                .last()
                .is_some_and(|part| part.ident == "DockableWindow")
        });
        if dockable
            && let syn::Type::Path(path) = item.self_ty.as_ref()
            && let Some(name) = path.path.segments.last()
        {
            self.0.insert(name.ident.to_string());
        }
        syn::visit::visit_item_impl(self, item);
    }
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !item.attrs.iter().any(|attr| attr.path().is_ident("cfg") && matches!(&attr.meta, syn::Meta::List(list) if list.tokens.to_string().contains("test"))) {
            syn::visit::visit_item_mod(self, item);
        }
    }
}

fn production_sources(root: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(name, "tests" | "unit_tests" | "tests.rs")
            || name.ends_with("_tests.rs")
            || name.starts_with("test_")
        {
            continue;
        }
        if path.is_dir() {
            production_sources(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

#[test]
fn engine_registers_every_dockable_owner() {
    use syn::visit::Visit;
    let mut paths = Vec::new();
    production_sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut paths,
    );
    let mut inventory = DockableTypeInventory::default();
    for path in paths {
        let source = std::fs::read_to_string(path).unwrap();
        inventory.visit_file(&syn::parse_file(&source).unwrap());
    }
    let engine = crate::GuiFrameEngine::new().unwrap();
    let registered: std::collections::BTreeSet<String> =
        crate::engine::dock_registration::owner_types(&engine)
            .into_iter()
            .map(str::to_owned)
            .collect();
    assert_eq!(
        inventory.0, registered,
        "every DockableWindow owner must be registered by the engine"
    );
}

#[test]
fn dockable_owners_use_the_window_dockable_tabbed_inheritance_chain() {
    fn assert_tabbed<T: crate::dockable_window::TabbedDockableWindow>() {}
    assert_tabbed::<ExampleOwner>();
    assert_tabbed::<crate::material_browser::MaterialBrowser>();
    assert_tabbed::<crate::application::workspace_layout::panel_tabs::ModelBrowserWindow>();
    assert_tabbed::<crate::application::workspace_layout::panel_tabs::LogPanelWindow>();
    assert_tabbed::<crate::application::workspace_layout::panel_tabs::FavoritesPanelWindow>();
}

#[test]
fn engine_registers_each_multi_instance_and_multi_title_owner() {
    let engine = crate::GuiFrameEngine::new().unwrap();
    let counts = crate::engine::dock_registration::owner_instance_counts(&engine);
    assert_eq!(counts.get("MaterialBrowser"), Some(&2));
    assert_eq!(counts.get("AppearanceEditor"), Some(&1));
    assert_eq!(counts.get("TextureWindow"), Some(&1));
    assert_eq!(counts.get("ProjectsDialog"), Some(&2));
    assert_eq!(counts.get("BlendDialog"), Some(&2));
    assert_eq!(counts.get("GuiDimensionValueEditor"), Some(&2));
    assert_eq!(counts.get("ExternalDockWindow"), Some(&15));
}

#[test]
fn dropping_a_newly_opened_owner_before_reconciliation_closes_its_tab() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Example", &state)
        .unwrap();
    state.set_open(true);
    drop(state);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Example"]);
}

#[test]
fn changing_identity_and_closing_in_the_same_frame_closes_both_tabs() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry.register::<ExampleOwner>("Old", &state).unwrap();
    state.set_open(true);
    closed.reconcile(&mut registry);
    state.set_title("New").unwrap();
    state.set_open(false);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Old", "New"]);
}

#[test]
fn closing_a_new_dynamic_window_uses_its_current_title() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Placeholder", &state)
        .unwrap();
    state.set_open(true);
    state.set_title("Actual").unwrap();
    state.set_open(false);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Actual"]);
}

#[test]
fn suspension_detaches_the_tab_once_and_resume_keeps_its_identity() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Tool###stable", &state)
        .unwrap();
    state.set_open(true);
    assert!(!closed.reconcile(&mut registry));
    state.set_suspended(true);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Tool###stable"]);
    assert!(!closed.reconcile(&mut registry));
    state.set_suspended(false);
    assert!(!closed.reconcile(&mut registry));
    state.set_open(false);
    assert!(closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Tool###stable", "Tool###stable"]);
}

#[test]
fn dropping_a_suspended_owner_does_not_detach_its_tab_twice() {
    let state = DockableState::default();
    let mut registry = DockRegistry::default();
    let mut closed = ClosedWindows::default();
    registry
        .register::<ExampleOwner>("Suspended", &state)
        .unwrap();
    state.set_open(true);
    closed.reconcile(&mut registry);
    state.set_suspended(true);
    assert!(closed.reconcile(&mut registry));
    drop(state);
    assert!(!closed.reconcile(&mut registry));
    assert_eq!(closed.0, ["Suspended"]);
}

fn dock_probe_context() -> crate::test_context::TestContext {
    let mut context = crate::test_context::create();
    context.set_ini_filename(None);
    context.set_log_filename(None);
    context.io_mut().config_flags |= imgui::ConfigFlags::DOCKING_ENABLE;
    context.io_mut().display_size = [1200., 800.];
    context.io_mut().delta_time = 1. / 60.;
    context.fonts().build_rgba32_texture();
    context
}

fn step_dock_probe_frame(
    context: &mut imgui::Context,
    anchor_id: &mut u32,
    tabs: &[(&str, bool)],
    seed_model: bool,
    mut after_draw: impl FnMut(&imgui::Ui),
) {
    let ui = context.frame();
    ui.window("##probe-outer-host")
        .position([0., 0.], imgui::Condition::Always)
        .size([1200., 800.], imgui::Condition::Always)
        .title_bar(false)
        .resizable(false)
        .movable(false)
        .build(|| {
            let _ = crate::widget_abi::outer_dockspace(ui, [1200., 800.], false, anchor_id);
        });
    if seed_model {
        ui.window("Model").build(|| ui.text("seed"));
    }
    for (title, _open) in tabs.iter().filter(|(_, open)| *open) {
        if *title != "Model" {
            crate::widget_abi::ensure_tabbed_window(ui, title, "Model");
        }
        let mut keep = true;
        <ExampleOwner as crate::dockable_window::DockableWindow>::dockable_window(
            ui, title, &mut keep,
        )
        .build(|| ui.text(*title));
    }
    after_draw(ui);
    context.render();
}

fn verify_native_tab_close_restores_sibling(owner: &str, target_title: &str) {
    let mut ctx = dock_probe_context();
    let (anchor_a, anchor_b) = ("D4AnchorA###d4-anchor-a", "D4AnchorB###d4-anchor-b");
    let (a_state, b_state, t_state) = (
        DockableState::default(),
        DockableState::default(),
        DockableState::default(),
    );
    let mut registry = DockRegistry::default();
    registry
        .register::<ExampleOwner>(anchor_a, &a_state)
        .unwrap();
    registry
        .register::<ExampleOwner>(anchor_b, &b_state)
        .unwrap();
    registry
        .register::<ExampleOwner>(target_title, &t_state)
        .unwrap();
    a_state.set_open(true);
    b_state.set_open(true);
    t_state.set_open(true);

    let seed_model = target_title != "Model";
    let target_c = std::ffi::CString::new(target_title).unwrap();
    let anchor_a_c = std::ffi::CString::new(anchor_a).unwrap();
    let anchor_b_c = std::ffi::CString::new(anchor_b).unwrap();
    let target_id = crate::widget_abi::dock_window_identity(&target_c);
    let anchor_b_id = crate::widget_abi::dock_window_identity(&anchor_b_c);
    let mut dock_anchor = 0u32;
    let open_tabs = if seed_model {
        [(anchor_a, true), (anchor_b, true), (target_title, true)]
    } else {
        [(target_title, true), (anchor_a, true), (anchor_b, true)]
    };
    for frame in 0..3 {
        step_dock_probe_frame(&mut ctx, &mut dock_anchor, &open_tabs, seed_model, |ui| {
            if frame == 2 {
                crate::widget_abi::select_dock_tab(ui, &target_c);
            }
            registry.reconcile_native_tabs(ui).unwrap();
        });
    }
    step_dock_probe_frame(&mut ctx, &mut dock_anchor, &open_tabs, seed_model, |ui| {
        assert!(
            crate::widget_abi::dock_tab_is_selected(ui, &target_c),
            "expected ImGui dock node to select {owner} ({target_title:?}) before close"
        );
        registry.reconcile_native_tabs(ui).unwrap();
    });

    t_state.set_open(false);
    let closed_tabs = [(anchor_a, true), (anchor_b, true), (target_title, false)];
    let mut restored_tab_id = 0u32;
    step_dock_probe_frame(&mut ctx, &mut dock_anchor, &closed_tabs, seed_model, |ui| {
        assert!(
            registry.reconcile_native_tabs(ui).unwrap(),
            "closing registered DockableWindow {owner} ({target_title:?}) must reconcile centrally"
        );
        restored_tab_id = crate::widget_abi::dock_selected_tab_id(ui, &anchor_b_c);
    });
    assert_ne!(
        restored_tab_id, 0,
        "{owner}: dock node must select a remaining tab"
    );
    assert_ne!(
        restored_tab_id, target_id,
        "{owner}: closed tab must no longer be selected"
    );
    if !matches!(target_title, "Model" | "Log" | "Favorites") {
        assert_eq!(
            restored_tab_id, anchor_b_id,
            "{owner} ({target_title:?}): closing last tab must restore adjacent sibling AnchorB"
        );
    }

    step_dock_probe_frame(&mut ctx, &mut dock_anchor, &closed_tabs, seed_model, |ui| {
        registry.reconcile_native_tabs(ui).unwrap();
        let expected = if crate::widget_abi::dock_tab_is_selected(ui, &anchor_b_c) {
            Some(anchor_b)
        } else if crate::widget_abi::dock_tab_is_selected(ui, &anchor_a_c) {
            Some(anchor_a)
        } else {
            None
        };
        if let Some(expected) = expected {
            assert_eq!(
                registry.active_tab_title().as_deref(),
                Some(expected),
                "{owner}: DockRegistry active tab must mirror ImGui's actual selected tab"
            );
        }
    });
}

#[test]
fn every_registered_dockable_window_restores_active_tab_on_close() {
    let (entries, expected_owners) = {
        let engine = crate::GuiFrameEngine::new().unwrap();
        let entries: Vec<(String, &'static str)> =
            crate::engine::dock_registration::registered_windows(&engine)
                .into_iter()
                .map(|(title, owner, _)| (title, owner))
                .collect();
        let owners = crate::engine::dock_registration::owner_types(&engine);
        (entries, owners)
    };
    assert!(!entries.is_empty());
    let mut covered_owners = std::collections::BTreeSet::new();
    for (title, owner) in &entries {
        covered_owners.insert(*owner);
        verify_native_tab_close_restores_sibling(owner, title);
    }
    assert_eq!(covered_owners, expected_owners);
}
