// SPDX-License-Identifier: GPL-2.0-only
//! Each method of the API contract has an owner: the live desktop serves it, or refuses it with the
//! reason (#4391). A new version of the contract makes this test fail until each method has one.

use super::*;
use oblikovati_api::wire::*;
use std::{collections::BTreeSet, path::PathBuf, process::Command};

/// The bridge of the native add-ins and the script engine answer these methods, not the hosts.
const ANSWERED_ELSEWHERE: [&str; 7] = [
    METHOD_ADD_INS_ACTIVATE,
    METHOD_ADD_INS_CALL_AUTOMATION,
    METHOD_ADD_INS_DEACTIVATE,
    METHOD_ADD_INS_GET,
    METHOD_ADD_INS_LIST,
    METHOD_ADD_INS_SET_LOAD_BEHAVIOR,
    METHOD_SCRIPT_RUN,
];

/// The platform of this machine. A clean machine has the packages of no other platform, and an
/// offline question about all platforms fails there.
fn host_platform() -> String {
    let reply = Command::new("rustc").arg("-vV").output().unwrap();
    let told = String::from_utf8(reply.stdout).unwrap();
    let host = told.lines().find_map(|line| line.strip_prefix("host: "));
    host.unwrap_or_else(|| panic!("rustc -vV: expected a line \"host: …\", got {told:?}"))
        .to_owned()
}

/// The folder of the contract crate that this build uses.
fn contract_sources() -> PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut ask = Command::new(cargo);
    ask.args(["metadata", "--format-version", "1", "--locked", "--offline"]);
    let reply = ask
        .args(["--filter-platform", &host_platform()])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let problem = String::from_utf8_lossy(&reply.stderr);
    let graph: Value = serde_json::from_slice(&reply.stdout)
        .unwrap_or_else(|cause| panic!("cargo metadata: {cause}: {problem}"));
    let packages = graph["packages"].as_array().unwrap();
    let api = packages.iter().find(|one| one["name"] == "oblikovati-api");
    let manifest = PathBuf::from(api.unwrap()["manifest_path"].as_str().unwrap());
    manifest.parent().unwrap().join("src/wire")
}

fn contract_methods() -> BTreeSet<String> {
    let mut methods = BTreeSet::new();
    for entry in std::fs::read_dir(contract_sources()).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        for constant in text.split("pub const METHOD_").skip(1) {
            methods.insert(constant.split('"').nth(1).unwrap().to_owned());
        }
    }
    methods
}

#[test]
fn each_method_of_the_contract_is_served_or_refused_with_a_reason() {
    let _gui = lock_gui_runtime();
    let methods = contract_methods();
    assert!(methods.len() > 700, "{} methods", methods.len());
    let served = DisplayHost::<MemoryDocumentFiles, DummySurface>::supported_methods();
    let served: BTreeSet<String> = served.into_iter().collect();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let mut without_owner = Vec::new();
    for method in methods.difference(&served) {
        let reply = rt.dispatch_wire(method, b"{}", &mut || Err("no picture".into()));
        let refused = reply.is_err_and(|cause| cause.0.contains("not supported yet"));
        if !refused && !ANSWERED_ELSEWHERE.contains(&method.as_str()) {
            without_owner.push(method);
        }
    }
    assert!(without_owner.is_empty(), "no owner: {without_owner:?}");
}
