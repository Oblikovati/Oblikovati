// SPDX-License-Identifier: GPL-2.0-only
//! The add-in controls of clients: activate, deactivate, load behaviour, and automation calls.
//!
//! The add-in runs on its own thread and can call the desktop during a control. The answer thus
//! comes in a later frame, and the client waits for it while the window continues.

use oblikovati_addin_host::{NativeAddInRuntime, NativeCompletion};
use oblikovati_api::{
    Error,
    json::JsonValue,
    types::AddInLoadBehavior,
    wire::{
        AddInRefArgs, CallAddInAutomationArgs, CallAddInAutomationResult, METHOD_ADD_INS_ACTIVATE,
        METHOD_ADD_INS_CALL_AUTOMATION, METHOD_ADD_INS_DEACTIVATE,
        METHOD_ADD_INS_SET_LOAD_BEHAVIOR, OKResult, SetAddInLoadBehaviorArgs,
    },
};
use oblikovati_workspace::{DispatchWakeup, decode_wire_arguments, encode_wire_reply};
use std::collections::VecDeque;

/// One request of a client for one add-in.
#[derive(Debug, PartialEq)]
pub(super) enum AddInControl {
    Activate(String),
    Deactivate(String),
    LoadBehavior(String, AddInLoadBehavior),
    Automation(String, String, Vec<u8>),
}

impl AddInControl {
    /// The control of `method`, or `None` when the method does not control an add-in.
    pub(super) fn decode(method: &str, request: &[u8]) -> Option<Result<Self, Error>> {
        let id = || decode_wire_arguments(method, request).map(|args: AddInRefArgs| args.id);
        Some(match method {
            METHOD_ADD_INS_ACTIVATE => id().map(Self::Activate),
            METHOD_ADD_INS_DEACTIVATE => id().map(Self::Deactivate),
            METHOD_ADD_INS_SET_LOAD_BEHAVIOR => {
                decode_wire_arguments(method, request).map(|args: SetAddInLoadBehaviorArgs| {
                    Self::LoadBehavior(args.id, args.load_behavior)
                })
            }
            METHOD_ADD_INS_CALL_AUTOMATION => {
                decode_wire_arguments(method, request).map(Self::automation)
            }
            _ => return None,
        })
    }

    fn automation(args: CallAddInAutomationArgs) -> Self {
        let payload = args.args.0.map(|value| value.to_string());
        Self::Automation(
            args.id,
            args.method,
            payload.unwrap_or_default().into_bytes(),
        )
    }

    fn start<W: DispatchWakeup + 'static>(
        &self,
        runtime: &mut NativeAddInRuntime<W>,
    ) -> Result<(), Error> {
        // SAFETY: the load admitted this library, and the window loop polls until the completion.
        unsafe {
            match self {
                Self::Activate(id) => runtime.start_activate(id),
                Self::Deactivate(id) => runtime.start_deactivate(id),
                Self::LoadBehavior(id, behavior) => runtime.start_policy(id, *behavior),
                Self::Automation(id, method, payload) => {
                    runtime.start_automation(id, method, payload)
                }
            }
        }
    }
}

/// The answer for the request with this number.
pub(in crate::runtime) type ControlAnswer = (u64, Result<Vec<u8>, Error>);

/// The controls that wait for the add-in thread, in the order of the requests.
#[derive(Default)]
pub(super) struct ClientControls {
    last: u64,
    waiting: VecDeque<(u64, AddInControl)>,
    running: Option<u64>,
    answers: Vec<ControlAnswer>,
}

impl ClientControls {
    /// Queue `control` and return the number of its answer.
    pub(super) fn queue(&mut self, control: AddInControl) -> u64 {
        self.last += 1;
        self.waiting.push_back((self.last, control));
        self.last
    }

    /// Start the next control, if there is one. A refused start is an answer too.
    pub(super) fn start_next<W: DispatchWakeup + 'static>(
        &mut self,
        runtime: &mut NativeAddInRuntime<W>,
    ) {
        let Some((number, control)) = self.waiting.pop_front() else {
            return;
        };
        match control.start(runtime) {
            Ok(()) => self.running = Some(number),
            Err(cause) => self.answers.push((number, Err(cause))),
        }
    }

    /// Answer the running control, or give `completed` back when it is not from a client.
    pub(super) fn complete(
        &mut self,
        completed: Result<NativeCompletion, Error>,
    ) -> Option<Result<NativeCompletion, Error>> {
        let Some(number) = self.running.take() else {
            return Some(completed);
        };
        self.answers.push((number, completed.and_then(encode)));
        None
    }

    pub(super) fn take_answers(&mut self) -> Vec<ControlAnswer> {
        std::mem::take(&mut self.answers)
    }
}

fn encode(completion: NativeCompletion) -> Result<Vec<u8>, Error> {
    match completion {
        NativeCompletion::Finished => encode_wire_reply(&OKResult { ok: true }),
        NativeCompletion::Automation(reply) => encode_wire_reply(&CallAddInAutomationResult {
            result: automation_value(&reply)?,
        }),
        other => Err(Error(format!(
            "add-in control {other:?}: expected a finished control or an automation reply"
        ))),
    }
}

/// An add-in can answer without a value.
fn automation_value(reply: &[u8]) -> Result<JsonValue, Error> {
    if reply.is_empty() {
        return Ok(JsonValue::default());
    }
    serde_json::from_slice(reply).map_err(|cause| {
        let text = String::from_utf8_lossy(reply);
        Error(format!(
            "{METHOD_ADD_INS_CALL_AUTOMATION} reply {text:?}: expected JSON: {cause}"
        ))
    })
}

/// Refuse a control from code that the control itself would wait for.
pub(super) fn refuse_nested(method: &str) -> Error {
    Error(format!(
        "{method}: an add-in or a program cannot wait for an add-in control; expected a call of an automation client"
    ))
}

#[cfg(test)]
mod tests {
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
}
