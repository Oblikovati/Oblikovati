// SPDX-License-Identifier: GPL-2.0-only

use std::path::Path;

#[test]
fn archguard_command_passes_on_repository_root() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    oblikovati_build::run(&["archguard".into()], root)
        .expect("archguard must pass on repository root");
}
