// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the tier-aware GPU/display broker.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};

fn linux_caps(is_ci: bool, cpu_cores: usize, ram_mb: u64) -> HostCapabilities {
    HostCapabilities {
        is_linux: true,
        is_ci,
        cpu_cores,
        total_ram_mb: Some(ram_mb),
        has_display: false,
        active_xvfb_slots: None,
        has_xvfb_stack: true,
        has_hardware_gpu: !is_ci,
        lavapipe_icds: vec![PathBuf::from("/usr/share/vulkan/icd.d/lvp_icd.json")],
        explicit_vk_icd: None,
    }
}

#[test]
fn scales_display_slots_for_local_hosts_and_caps_ci_at_two() {
    assert_eq!(compute_display_slots(32, Some(65_536), false), 8);
    assert_eq!(compute_display_slots(16, Some(32_768), false), 4);
    assert_eq!(compute_display_slots(16, Some(8_192), false), 2);
    assert_eq!(compute_display_slots(4, Some(32_768), false), 1);
    assert_eq!(compute_display_slots(32, Some(65_536), true), 2);
    assert_eq!(
        parse_meminfo_total_mb("MemTotal:       16777216 kB\nMemFree: 1000 kB\n"),
        Some(16_384)
    );
    assert_eq!(parse_meminfo_total_mb("empty"), None);
}

#[test]
fn prefers_hardware_gpu_locally_and_pins_lavapipe_in_ci_or_software_mode() {
    let local = linux_caps(false, 32, 65_536);
    let local_plan = plan_for_host(&local, false).unwrap();
    assert_eq!(local_plan.renderer_mode, "hardware");
    assert_eq!(local_plan.display_mode, "managed-xvfb");
    assert_eq!(local_plan.slots, 8);
    assert!(local_plan.use_xvfb_wrapper);
    assert_eq!(
        local_plan.nextest_profile.as_deref(),
        Some("parallel-display-local")
    );
    assert!(!local_plan.env.iter().any(|(k, _)| k == "VK_ICD_FILENAMES"));
    assert!(
        local_plan
            .env
            .contains(&("XMODIFIERS".into(), "@im=none".into()))
    );

    let mut with_explicit = local.clone();
    with_explicit.explicit_vk_icd = Some("/usr/share/vulkan/icd.d/nvidia_icd.json".into());
    let sw_plan = plan_for_host(&with_explicit, true).unwrap();
    assert_eq!(sw_plan.renderer_mode, "lavapipe");
    assert!(
        sw_plan
            .env
            .iter()
            .any(|(k, v)| k == "VK_DRIVER_FILES" && v.contains("lvp_icd.json"))
    );
    assert!(
        sw_plan
            .env
            .iter()
            .any(|(k, v)| k == "VK_ICD_FILENAMES" && v.contains("lvp_icd.json"))
    );

    let mut no_lavapipe = local.clone();
    no_lavapipe.lavapipe_icds.clear();
    let sw_err = plan_for_host(&no_lavapipe, true).unwrap_err();
    assert!(
        sw_err.contains("--software-vulkan") && sw_err.contains("Lavapipe"),
        "{sw_err}"
    );

    let ci_plan = plan_for_host(&linux_caps(true, 4, 16_384), false).unwrap();
    assert_eq!(ci_plan.renderer_mode, "lavapipe");
    assert_eq!(ci_plan.slots, 2);
    assert_eq!(ci_plan.nextest_profile.as_deref(), Some("parallel-display"));
}

#[test]
fn avoids_double_wrapping_active_xvfb_and_handles_missing_display() {
    let mut active = linux_caps(false, 16, 32_768);
    active.active_xvfb_slots = Some(4);
    let active_plan = plan_for_host(&active, false).unwrap();
    assert!(!active_plan.use_xvfb_wrapper);
    assert_eq!(active_plan.slots, 4);
    assert_eq!(active_plan.display_mode, "managed-xvfb");

    let mut no_display = linux_caps(false, 8, 16_384);
    no_display.has_xvfb_stack = false;
    no_display.has_display = false;
    assert!(plan_for_host(&no_display, false).is_err());

    no_display.has_display = true;
    let desktop = plan_for_host(&no_display, false).unwrap();
    assert_eq!(desktop.display_mode, "native-desktop");
    assert_eq!(desktop.slots, 1);
    assert!(!desktop.use_xvfb_wrapper);

    let mut mac = no_display;
    mac.is_linux = false;
    mac.has_display = false;
    let mac_plan = plan_for_host(&mac, false).unwrap();
    assert_eq!(mac_plan.display_mode, "native-desktop");
    assert_eq!(mac_plan.renderer_mode, "hardware");

    let mut linux_desktop = linux_caps(false, 16, 32_768);
    linux_desktop.has_display = true;
    let fg = plan_single_for_host(&linux_desktop, false, false).unwrap();
    assert_eq!(fg.display_mode, "native-desktop");
    assert!(!fg.use_xvfb_wrapper);
    assert_eq!(fg.renderer_mode, "hardware");
    let hl = plan_single_for_host(&linux_desktop, true, false).unwrap();
    assert_eq!(hl.display_mode, "managed-xvfb");
    assert!(hl.use_xvfb_wrapper && hl.slots == 1);
    assert_eq!(hl.renderer_mode, "lavapipe");
    // A run inside tools/with-xvfb.sh already has its private display.
    linux_desktop.active_xvfb_slots = Some(1);
    let nested = plan_single_for_host(&linux_desktop, true, false).unwrap();
    assert_eq!(nested.display_mode, "managed-xvfb");
    assert!(!nested.use_xvfb_wrapper);
}

#[test]
fn streams_commands_through_with_xvfb_wrapper_when_needed() {
    let tree = FixtureTree::new();
    tree.put("dri/renderD128", "");
    assert!(has_dri_render_node(&tree.root().join("dri")));
    assert!(!has_dri_render_node(&tree.root().join("missing")));

    let runner = FakeRunner::default();
    let wrapped_plan = plan_for_host(&linux_caps(false, 16, 32_768), false).unwrap();
    let args = vec!["test".into()];
    let cmd = DisplayCommand {
        root: tree.root(),
        workspace: tree.root(),
        program: "cargo",
        args: &args,
        extra_env: &[("OBK_BDD_REQUIRE_PINNED", "1")],
    };
    stream_with_display(&runner, &wrapped_plan, &cmd).unwrap();
    let calls = runner.calls.borrow();
    assert!(calls[0][0].ends_with("tools/with-xvfb.sh"));
    assert_eq!(
        &calls[0][1..5],
        &["--window-manager", "--slots", "4", "cargo"]
    );
}
