// SPDX-License-Identifier: GPL-2.0-only
//! What a step text says about the limit fields of the joint window (#4378).
//!
//! The steps examined only that the Limits tab is open before, thus a wrong value passed.

use crate::a11y::A11yNode;

const MOTIONS: [&str; 2] = ["Angular", "Linear"];
/// The fields show three digits after the point.
const SHOWN_DIGIT: f64 = 5e-4;
/// How far an "approximate" value can be from the number of the step.
const ABOUT: f64 = 0.5;

/// One field with the state and the value that the text gives to it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FieldClaim {
    pub(super) field: String,
    enabled: Option<bool>,
    value: Option<f64>,
}

#[derive(Default)]
struct Reader {
    claims: Vec<FieldClaim>,
    motions: Vec<&'static str>,
    /// The claims of the present group start here.
    group: usize,
    /// The group has a state or a value, thus the next name starts a new group.
    is_done: bool,
    /// The motion has no field yet, thus a second motion joins it.
    is_open: bool,
    has_number: bool,
    sign: f64,
}

/// Read a text such as "Linear End remains checked at 5 mm".
pub(super) fn field_claims(text: &str) -> Vec<FieldClaim> {
    // "enabled endpoint states" tells about the values and not about the fields.
    let text = text.split(" while showing").next().unwrap_or(text);
    let mut reader = Reader {
        motions: vec![MOTIONS[usize::from(!text.contains("degrees"))]],
        sign: 1.0,
        ..Reader::default()
    };
    if text.starts_with("its value field") {
        reader.motions = vec![MOTIONS[1]];
        reader.name("Start");
    }
    for word in text.split_whitespace() {
        reader.read(word.trim_matches([',', '"']));
    }
    let mut claims = reader.claims;
    claims.retain(|claim| claim.enabled.is_some() || claim.value.is_some());
    claims
}

impl Reader {
    fn read(&mut self, word: &str) {
        match word {
            "Angular" | "angular" => self.motion(MOTIONS[0]),
            "Linear" | "linear" => self.motion(MOTIONS[1]),
            "Start" | "End" => self.name(word),
            "Current" => self.name("Current (i)"),
            "limit" | "limits" | "endpoint" | "endpoints" | "fields" => {
                self.name_all(&["Start", "End"]);
            }
            "controls" => self.name_all(&["Start", "Current (i)", "End"]),
            "checked" | "enabled" | "active" => self.state(true),
            "unchecked" | "disabled" | "inactive" => self.state(false),
            "minus" => self.sign = -1.0,
            "zero" => self.number(0.0),
            _ => word
                .parse()
                .into_iter()
                .for_each(|number| self.number(number)),
        }
    }

    fn motion(&mut self, motion: &'static str) {
        if !self.is_open {
            self.motions.clear();
        }
        self.is_open = true;
        self.motions.push(motion);
    }

    fn start_group(&mut self) {
        if self.is_done {
            self.group = self.claims.len();
            (self.is_done, self.has_number) = (false, false);
        }
    }

    fn name(&mut self, target: &str) {
        self.start_group();
        self.is_open = false;
        let named = self.motions.iter().map(|motion| FieldClaim {
            field: format!("{motion} {target}"),
            enabled: None,
            value: None,
        });
        self.claims.extend(named);
    }

    /// A word such as "endpoints" names the fields only when the text did not name them before.
    fn name_all(&mut self, targets: &[&str]) {
        let is_named = self.group < self.claims.len() && !self.is_open;
        if !is_named {
            targets.iter().for_each(|target| self.name(target));
        }
    }

    fn state(&mut self, enabled: bool) {
        for claim in &mut self.claims[self.group..] {
            claim.enabled = Some(enabled);
        }
        self.is_done |= self.group < self.claims.len();
        self.has_number = false;
    }

    /// The first number is for each field of the group; a second one is for the last field.
    fn number(&mut self, number: f64) {
        let own = &mut self.claims[self.group..];
        let skipped = if self.has_number { own.len() - 1 } else { 0 };
        for claim in &mut own[skipped..] {
            claim.value = Some(self.sign * number);
        }
        self.is_done |= !own.is_empty();
        (self.has_number, self.sign) = (!own.is_empty(), 1.0);
    }
}

/// The fields that do not agree with the text.
pub(super) fn wrong_fields(nodes: &[A11yNode], claims: &[FieldClaim], text: &str) -> Vec<String> {
    let tolerance = if text.contains("approximately") {
        ABOUT
    } else {
        SHOWN_DIGIT
    };
    let is_wrong = |claim: &&FieldClaim| {
        let field = nodes.iter().find(|node| node.name == claim.field);
        !field.is_some_and(|field| {
            let shown = field.value.split_whitespace().next();
            let shown = shown.and_then(|shown| shown.parse::<f64>().ok());
            let is_near = |wanted: f64| shown.is_some_and(|it| (it - wanted).abs() < tolerance);
            claim.enabled.is_none_or(|wanted| wanted == field.enabled)
                && claim.value.is_none_or(is_near)
        })
    };
    let shown = |claim: &FieldClaim| {
        let field = nodes.iter().find(|node| node.name == claim.field);
        let field = field.map(|field| (field.enabled, field.value.as_str()));
        format!("expected {claim:?}, got (enabled, value) {field:?}")
    };
    claims.iter().filter(is_wrong).map(shown).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    type Row = (&'static str, Option<bool>, Option<f64>);

    fn assert_claims(text: &str, expected: &[Row]) {
        let found = field_claims(text);
        let found: Vec<_> = found
            .iter()
            .map(|claim| (claim.field.as_str(), claim.enabled, claim.value))
            .collect();
        assert_eq!(found, expected, "{text}");
    }

    #[test]
    fn a_text_gives_a_state_and_a_value_to_each_field() {
        let (on, off) = (Some(true), Some(false));
        assert_claims(
            "Linear Start remains unchecked and Linear End remains checked at 5 mm",
            &[("Linear Start", off, None), ("Linear End", on, Some(5.0))],
        );
        assert_claims(
            "angular Current is 0 degrees with enabled Start 0 degrees and End minus 30 degrees",
            &[
                ("Angular Current (i)", on, Some(0.0)),
                ("Angular Start", None, Some(0.0)),
                ("Angular End", None, Some(-30.0)),
            ],
        );
        assert_claims(
            "Start and End remain enabled at 15 mm and 5 mm respectively",
            &[
                ("Linear Start", on, Some(15.0)),
                ("Linear End", on, Some(5.0)),
            ],
        );
        assert_claims(
            "the disabled fields still display minus 30 degrees and 30 degrees",
            &[
                ("Angular Start", None, Some(-30.0)),
                ("Angular End", None, Some(30.0)),
            ],
        );
    }

    #[test]
    fn two_motions_before_the_fields_are_for_each_field() {
        let off = Some(false);
        assert_claims(
            "the Angular and Linear Start and End limits are unchecked",
            &[
                ("Angular Start", off, None),
                ("Linear Start", off, None),
                ("Angular End", off, None),
                ("Linear End", off, None),
            ],
        );
        assert_claims(
            "both Angular endpoints are unchecked with disabled fields displaying 0 degrees",
            &[
                ("Angular Start", off, Some(0.0)),
                ("Angular End", off, Some(0.0)),
            ],
        );
    }

    #[test]
    fn a_field_with_another_value_is_wrong() {
        let claims = field_claims("Linear End remains enabled at 5 mm");
        assert_eq!(wrong_fields(&[], &claims, "").len(), 1);
    }
}
