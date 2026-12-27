// SPDX-License-Identifier: GPL-2.0-only
//! The folders of a test process go away with the process (#4432).

use crate::run_folder::RunFolder;

#[test]
fn the_folder_goes_away_when_its_process_ends() {
    let folder = RunFolder::new("oblikovati-bdd-test-").unwrap();
    let path = folder.path().to_owned();
    std::fs::create_dir(path.join("checkout")).unwrap();
    std::fs::write(path.join("checkout/part.opd"), b"part").unwrap();
    assert!(path.join("checkout/part.opd").exists());
    folder.close().unwrap();
    assert!(!path.exists(), "{} is still there", path.display());
}
