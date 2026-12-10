// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{platform::platform, process::tests::FakeRunner, tree::tests::FixtureTree};

#[test]
fn non_system_dlls_are_bundled_recursively_and_missing_ones_fail() {
    let tree = FixtureTree::new();
    tree.put("stage/bin/app.exe", "executable");
    let platform = platform("x86_64-pc-windows-msvc").unwrap();
    tree.put("target/x86_64-pc-windows-msvc/release/gui.dll", "DLL");
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("sysroot".into()),
        Ok("Name: KERNEL32.dll\nName: combase.dll\nName: WINTRUST.dll\nName: gui.dll\n".into()),
        Ok("Name: PROPSYS.dll\nName: UIAutomationCore.dll\nName: gui.dll".into()),
    ]);
    bundle(tree.root(), &runner, platform, &tree.root().join("stage")).unwrap();
    assert!(tree.root().join("stage/bin/gui.dll").is_file());
    assert!(!system_dll("vcruntime140.dll"));
    assert!(!system_dll("VCRUNTIME140_1.dll"));
    assert!(!system_dll("msvcp140.dll"));
    assert!(system_dll("api-ms-win-core.dll"));
    assert!(system_dll("ext-ms-win-ntuser-uicontext-ext-l1-1-0.dll"));
    assert!(system_dll("vulkan-1.dll"));
    assert!(system_dll("combase.dll"));
    assert!(system_dll("wintrust.dll"));
    assert!(system_dll("propsys.dll"));
    assert!(system_dll("uiautomationcore.dll"));
    runner
        .replies
        .borrow_mut()
        .extend([Ok("sysroot".into()), Ok("Name: missing.dll".into())]);
    assert!(bundle(tree.root(), &runner, platform, &tree.root().join("stage")).is_err());
}

#[test]
fn msvc_redist_dlls_resolve_from_vs_redist_and_system32_never_hides_vcruntime() {
    for pair in KNOWN_SYSTEM_DLLS.windows(2) {
        assert!(
            pair[0] < pair[1],
            "KNOWN_SYSTEM_DLLS must stay sorted for binary_search: {:?} >= {:?}",
            pair[0],
            pair[1]
        );
    }

    let tree = FixtureTree::new();
    tree.put("stage/bin/oblikovati_thumbnailer.dll", "thumb");
    tree.put(
        "vs/2022/Enterprise/VC/Redist/MSVC/14.42.34433/arm64/Microsoft.VC143.CRT/vcruntime140.dll",
        "CRT140",
    );
    tree.put(
        "vs/2022/Enterprise/VC/Redist/MSVC/14.42.34433/arm64/Microsoft.VC143.CRT/vcruntime140_1.dll",
        "CRT140_1",
    );
    tree.put("sys32/obscure_os_component.dll", "OS_DLL");
    tree.put("sys32/vcruntime140.dll", "SYS_CRT");

    let redist_dirs = collect_vs_install_crt_dirs(&tree.root().join("vs"), "arm64");
    assert_eq!(redist_dirs.len(), 1);
    let sys32 = tree.root().join("sys32");
    assert!(is_system_dll("obscure_os_component.dll", Some(&sys32)));
    assert!(!is_system_dll("VCRUNTIME140.dll", Some(&sys32)));
    assert!(!is_msvc_redist_dll("not_a_dll.txt"));

    let env = WindowsDllEnv {
        system32: Some(sys32),
        redist_dirs,
    };
    let plat = platform("aarch64-pc-windows-msvc").unwrap();
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([
        Ok("sysroot".into()),
        Ok(
            "Name: combase.dll\nName: obscure_os_component.dll\nName: VCRUNTIME140.dll\nName: VCRUNTIME140_1.dll\n"
                .into(),
        ),
        Ok("Name: KERNEL32.dll\nName: api-ms-win-crt-runtime-l1-1-0.dll\n".into()),
        Ok("Name: KERNEL32.dll\n".into()),
    ]);
    bundle_with_env(tree.root(), &runner, plat, &tree.root().join("stage"), &env).unwrap();
    assert_eq!(
        std::fs::read_to_string(tree.root().join("stage/bin/VCRUNTIME140.dll")).unwrap(),
        "CRT140"
    );
    assert_eq!(
        std::fs::read_to_string(tree.root().join("stage/bin/VCRUNTIME140_1.dll")).unwrap(),
        "CRT140_1"
    );
    assert!(
        !tree
            .root()
            .join("stage/bin/obscure_os_component.dll")
            .exists()
    );
}
