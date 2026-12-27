// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for add-in client controls.

use super::*;

fn completed(completion: Result<NativeCompletion, Error>) -> Result<String, String> {
    let mut controls = ClientControls {
        running: Some(4),
        ..ClientControls::default()
    };
    assert!(controls.complete(completion).is_none());
    let (number, answer) = controls.take_answers().remove(0);
    assert_eq!(number, 4);
    answer
        .map(|bytes| String::from_utf8(bytes).unwrap())
        .map_err(|cause| cause.to_string())
}

#[test]
fn each_method_decodes_to_its_control() {
    let decode = |method: &str, text: &str| AddInControl::decode(method, text.as_bytes());
    let id = r#"{"id":"cam"}"#;
    let activate = decode(METHOD_ADD_INS_ACTIVATE, id).unwrap().unwrap();
    assert_eq!(activate, AddInControl::Activate("cam".into()));
    let stop = decode(METHOD_ADD_INS_DEACTIVATE, id).unwrap().unwrap();
    assert_eq!(stop, AddInControl::Deactivate("cam".into()));
    let ping = decode(
        METHOD_ADD_INS_CALL_AUTOMATION,
        r#"{"id":"cam","method":"ping","args":{"a":1}}"#,
    );
    let expected = AddInControl::Automation("cam".into(), "ping".into(), br#"{"a":1}"#.into());
    assert_eq!(ping.unwrap().unwrap(), expected);
    assert!(decode(METHOD_ADD_INS_ACTIVATE, "[").unwrap().is_err());
    assert!(decode("documents.list", "{}").is_none());
}

#[test]
fn a_completion_becomes_the_answer_of_the_client() {
    assert_eq!(
        completed(Ok(NativeCompletion::Finished)).unwrap(),
        r#"{"ok":true}"#
    );
    let reply = completed(Ok(NativeCompletion::Automation(b"[1]".to_vec())));
    assert_eq!(reply.unwrap(), r#"{"result":[1]}"#);
    assert_eq!(
        completed(Ok(NativeCompletion::Automation(Vec::new()))).unwrap(),
        "{}"
    );
    let broken = completed(Ok(NativeCompletion::Automation(b"no json".to_vec())));
    assert!(broken.unwrap_err().contains("no json"));
    let refused = completed(Err(Error("add-in stopped".into())));
    assert!(refused.unwrap_err().contains("add-in stopped"));
    assert!(completed(Ok(NativeCompletion::Shutdown)).is_err());
}

#[test]
fn a_completion_of_the_startup_goes_back_to_the_startup() {
    let mut controls = ClientControls::default();
    let loaded = || Ok(NativeCompletion::Loaded("cam".into()));
    assert_eq!(controls.complete(loaded()), Some(loaded()));
    assert!(controls.take_answers().is_empty());
}
