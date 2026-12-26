// SPDX-License-Identifier: GPL-2.0-only
//! The words that describe a kind of appearance or a kind of texture as data.

/// The header of some fields.
pub(super) struct Section {
    pub(super) id: &'static str,
    pub(super) title: &'static str,
    pub(super) switch: Switch,
    pub(super) is_open: bool,
    pub(super) fields: &'static [Field],
}

/// The check box of an optional effect, with its first state.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Switch {
    Absent,
    Off,
    On,
}

/// One value of an appearance.
pub(super) struct Field {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) kind: Kind,
    pub(super) rule: Rule,
}

/// What a field needs from another field of the same description.
#[derive(Clone, Copy)]
pub(super) enum Rule {
    Always,
    /// The field is in the form only while `.0` has one of the values `.1`.
    ShownFor(&'static str, &'static [&'static str]),
    /// The field is in the form only while this flag is on.
    ShownWhen(&'static str),
    /// The field is gray while `.0` has the value `.1`.
    GrayFor(&'static str, &'static str),
    /// The field is gray while this image slot is empty.
    NeedsImage(&'static str),
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    /// The options; the second value is the first choice.
    Choice(&'static [&'static str], &'static str),
    Color([u8; 3]),
    Number(Range),
    /// Names with their numbers, the first name, and the range. `Custom` is any other number.
    Preset(&'static [(&'static str, f64)], &'static str, Range),
    Flag(bool),
    /// The colors of the gradient from its start to its end.
    Ramp,
    /// The picture that a new appearance has in this slot.
    Image(Option<&'static str>),
}

/// The first value of a number and its limits.
#[derive(Clone, Copy)]
pub(super) struct Range {
    pub(super) first: f64,
    pub(super) least: f64,
    pub(super) most: f64,
    pub(super) decimals: usize,
    pub(super) unit: &'static str,
}

pub(super) const CUSTOM: &str = "Custom";
/// A length of the texture on the model, in millimeters.
const LONGEST: f64 = 1.0e6;

pub(super) const fn field(id: &'static str, label: &'static str, kind: Kind) -> Field {
    Field {
        id,
        label,
        kind,
        rule: Rule::Always,
    }
}

impl Field {
    pub(super) const fn with(mut self, rule: Rule) -> Self {
        self.rule = rule;
        self
    }
}

pub(super) const fn section(
    id: &'static str,
    title: &'static str,
    switch: Switch,
    fields: &'static [Field],
) -> Section {
    Section {
        id,
        title,
        switch,
        is_open: false,
        fields,
    }
}

/// The first section of a kind is open in a new window.
pub(super) const fn main_section(
    id: &'static str,
    title: &'static str,
    fields: &'static [Field],
) -> Section {
    Section {
        id,
        title,
        switch: Switch::Absent,
        is_open: true,
        fields,
    }
}

const fn range(first: f64, least: f64, most: f64, decimals: usize) -> Range {
    Range {
        first,
        least,
        most,
        decimals,
        unit: "",
    }
}

pub(super) const fn percent(first: f64) -> Kind {
    Kind::Number(range(first, 0.0, 100.0, 0))
}

/// A share from 0 to 1.
pub(super) const fn share(first: f64) -> Kind {
    Kind::Number(range(first, 0.0, 1.0, 2))
}

pub(super) const fn number(first: f64, least: f64, most: f64, decimals: usize) -> Kind {
    Kind::Number(range(first, least, most, decimals))
}

pub(super) const fn preset(
    names: &'static [(&'static str, f64)],
    first: &'static str,
    value: f64,
    [least, most]: [f64; 2],
) -> Kind {
    Kind::Preset(names, first, range(value, least, most, 2))
}

pub(super) const fn length(first: f64) -> Kind {
    Kind::Number(Range {
        first,
        least: 0.001,
        most: LONGEST,
        decimals: 3,
        unit: "mm",
    })
}

pub(super) const fn offset(first: f64) -> Kind {
    Kind::Number(Range {
        first,
        least: -LONGEST,
        most: LONGEST,
        decimals: 3,
        unit: "mm",
    })
}

pub(super) const fn angle() -> Kind {
    Kind::Number(Range {
        first: 0.0,
        least: -360.0,
        most: 360.0,
        decimals: 2,
        unit: "°",
    })
}
