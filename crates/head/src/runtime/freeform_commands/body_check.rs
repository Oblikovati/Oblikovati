// SPDX-License-Identifier: GPL-2.0-only
//! A Freeform command that leaves a feature without a body is an error, not a success (#4405).
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;
use serde_json::Value;

/// The commands that change a body or make one. OK is one step, which rolls back after an error.
/// Uncrease is not here: it can find only smooth edges, and then it must not make an empty step.
const MAKES_BODY: [&str; 12] = [
    "Freeform.Subdivide",
    "Freeform.InsertEdge",
    "Freeform.WeldVertices",
    "Freeform.MakeUniform",
    "Freeform.Crease",
    "Freeform.ModifyCrease",
    "Freeform.Flatten",
    "Freeform.Thicken",
    "Freeform.Bridge",
    "Freeform.Mirror",
    "Freeform.MatchEdge",
    "Freeform.ConvertToNurbs",
];

pub(super) fn makes_body(command: &str) -> bool {
    MAKES_BODY.contains(&command)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Send a request that changes a form, and refuse a result without a body.
    pub(super) fn change_form(
        &mut self,
        method: &str,
        args: &impl serde::Serialize,
    ) -> Result<(), String> {
        let reply = self.call_freeform_wire(method, args)?;
        let reply: Value = serde_json::from_slice(&reply).map_err(|cause| cause.to_string())?;
        match cause_of_no_body(&reply) {
            Some(cause) => Err(format!("The result has no body: {cause}")),
            None => Ok(()),
        }
    }
}

/// `features.add` puts the cause into `reason`, and the `freeform` methods into the health.
fn cause_of_no_body(reply: &Value) -> Option<&str> {
    if reply["healthy"] == false {
        return reply["reason"].as_str();
    }
    let health = reply["feature"]["health"].as_str()?;
    (!["", "healthy"].contains(&health)).then_some(health)
}

#[cfg(test)]
#[path = "body_check_tests.rs"]
mod tests;
