// SPDX-License-Identifier: GPL-2.0-only
//! What a step says about the ribbon: its panels, their lists, and its place in the window.
//!
//! The features tell the same facts with many different words. This module reads a sentence as a
//! list of claims, and refuses a sentence with a word that it does not know. Thus no part of a
//! step can stay without a check.

use super::words::{Reader, Subject};

/// The titles of the ribbon panels. A longer title stands before its first word.
pub(super) const PANELS: [&str; 43] = [
    "Material and Appearance",
    "Styles and Standards",
    "Create Freeform",
    "Shape Generator",
    "iPart/Assembly",
    "Simplification",
    "Content Center",
    "User Commands",
    "Work Features",
    "Plastic Part",
    "Point Cloud",
    "Parameters",
    "Primitives",
    "Simulation",
    "Visibility",
    "Appearance",
    "Tutorials",
    "Constrain",
    "Clipboard",
    "Clean Up",
    "Navigate",
    "Team Web",
    "3D Print",
    "Explore",
    "Harness",
    "Options",
    "Pattern",
    "Measure",
    "Surface",
    "Windows",
    "Convert",
    "Author",
    "iLogic",
    "Create",
    "Format",
    "Insert",
    "Layout",
    "Manage",
    "Modify",
    "Sketch",
    "Update",
    "Find",
    "Exit",
];

pub(super) const TABS: [&str; 9] = [
    "Place Views",
    "3D Model",
    "Annotate",
    "Inspect",
    "Surface",
    "Manage",
    "Sketch",
    "Tools",
    "View",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dock {
    Top,
    Left,
    Right,
    /// Left or right.
    Side,
    Floating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Display {
    Full,
    Buttons,
    Titles,
    Tabs,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Claim {
    /// A row of the open panel list has a mark, or not.
    Checked(&'static str, bool),
    /// A panel is on the ribbon, or not.
    Panel(&'static str, bool),
    /// The first panel stands before the second one.
    Before(&'static str, &'static str),
    /// The panel in the middle has one of the others at each side, near or far.
    Between(&'static str, &'static str, &'static str),
    /// The list of the panels, from the selector or from Show Panels.
    List(bool),
    Listed(&'static str, bool),
    EachRowChecked,
    /// The list has a row for each panel of the ribbon in front.
    OwnPanelsListed,
    PinThere,
    /// The context menu of the ribbon.
    Menu(bool),
    /// The additional commands below a panel; without a name, below any panel.
    Area(Option<&'static str>, bool),
    Pinned(bool),
    /// What stays of an open area when the user hides its panel.
    Strip(Option<&'static str>, bool),
    /// The commands that a minimized ribbon shows for a short time.
    Temporary(bool),
    Tab(&'static str, bool),
    /// The menu that chooses what stays of the ribbon.
    DisplayMenu(bool),
    Display(Display),
    Dock(Dock),
    /// No panel leaves a gap.
    Reflow,
    /// The panel is where it was before the first change.
    InPlace(&'static str),
    /// Each panel is where it was before the first change.
    AllInPlace,
    /// The panel is farther to the right, or to the left, than before the first change.
    Moved(&'static str, i16),
    /// The panels that the scenario does not change are on the ribbon.
    OthersStay,
    Part,
    Sketch(bool),
    Home,
}

/// Read a complete sentence.
///
/// # Example
/// `read("Modify is checked and its panel is visible")` gives `Checked("Modify", true)` and
/// `Panel("Modify", true)`.
pub(super) fn read(text: &str) -> Result<Vec<Claim>, String> {
    let mut sentence = Sentence::new(text);
    while !sentence.reader.is_done() {
        if !sentence.step() {
            return Err(format!(
                "step {text:?}: expected a known word at {:?}",
                sentence.reader.rest()
            ));
        }
    }
    sentence.finish(text)
}

struct Sentence {
    reader: Reader,
    subjects: Vec<Subject>,
    /// The subjects have their verb; the next subject starts a new list.
    said: bool,
    /// "with Modify" says that Modify is there, "without Modify" that it is not.
    implied: Option<bool>,
    listing: Option<bool>,
    claims: Vec<Claim>,
}

impl Sentence {
    fn new(text: &str) -> Self {
        Self {
            reader: Reader::new(text),
            subjects: Vec::new(),
            said: false,
            implied: None,
            listing: None,
            claims: Vec::new(),
        }
    }

    fn step(&mut self) -> bool {
        self.fact()
            || self.implication()
            || self.place()
            || self.order()
            || self.subject()
            || self.verb()
            || self.reader.connector()
    }

    fn implication(&mut self) -> bool {
        const NOT: [&str; 3] = ["without", "does not show", "no longer shows"];
        const YES: [&str; 5] = ["with", "shows", "show", "displays", "display"];
        let start = if self.reader.eat(&["does not list"]) {
            self.listing = Some(false);
            None
        } else if self.reader.eat(&["lists", "contains", "list"]) {
            self.listing = Some(true);
            None
        } else if self.reader.eat(&NOT) {
            Some(false)
        } else if self.reader.eat(&YES) {
            Some(true)
        } else {
            return false;
        };
        self.whole_subject_is_there();
        self.implied = start;
        self.said = true;
        true
    }

    /// "the panel list shows Modify checked" also says that the list is open.
    fn whole_subject_is_there(&mut self) {
        if !self.said {
            self.say(true);
        }
    }

    /// Words that are a claim without a subject.
    fn fact(&mut self) -> bool {
        let Some(claim) = self.reader.fact() else {
            return false;
        };
        self.whole_subject_is_there();
        self.claims.push(claim);
        self.said = true;
        true
    }

    /// "from the left-docked Tools ribbon"
    fn place(&mut self) -> bool {
        let Some(claims) = self.reader.place() else {
            return false;
        };
        self.claims.extend(claims);
        true
    }

    fn order(&mut self) -> bool {
        let own = self.subjects.iter().find_map(Subject::panel);
        let Some(own) = own else { return false };
        if self.reader.eat(&["between"]) {
            let (Some(left), true, Some(right)) = (
                self.reader.panel(),
                self.reader.connector(),
                self.reader.panel(),
            ) else {
                return false;
            };
            self.claims.push(Claim::Between(left, own, right));
            return true;
        }
        let before = self.reader.eat(&["before"]);
        if !before && !self.reader.eat(&["after"]) {
            return false;
        }
        let other = self.reader.panel();
        self.claims.extend(other.map(|other| {
            if before {
                Claim::Before(own, other)
            } else {
                Claim::Before(other, own)
            }
        }));
        other.is_some()
    }

    /// "its panel" is the panel of the row in the words before.
    fn same_subject(&mut self) -> bool {
        let known = self.subjects.iter().any(|it| it.panel().is_some());
        let same = known && self.said && self.reader.own_panel();
        self.said &= !same;
        same
    }

    fn subject(&mut self) -> bool {
        if self.same_subject() {
            return true;
        }
        let Some(found) = self.reader.subject() else {
            return false;
        };
        if let (Some(listed), Subject::Panel(name)) = (self.listing, &found) {
            self.claims.push(Claim::Listed(name, listed));
            return true;
        }
        if let (Some(there), true) = (self.implied, self.said) {
            // "with Modify checked" has its own verb; "with Modify" has none.
            if !self.reader.verb_follows() {
                self.claims.extend(found.claim(there));
                self.subjects.push(found);
                return true;
            }
        }
        if self.said {
            self.subjects.clear();
            self.said = false;
        }
        let is_ribbon = matches!(found, Subject::Ribbon(_));
        let is_behind = found
            .claim(true)
            .iter()
            .any(|it| matches!(it, Claim::Tab(_, false)));
        self.subjects.push(found);
        if let Some(state) = is_ribbon.then(|| self.reader.ribbon_state()).flatten() {
            self.say(true);
            self.claims.extend(state);
        } else if is_behind {
            self.say(true);
        }
        true
    }

    fn verb(&mut self) -> bool {
        let others = self.subjects.contains(&Subject::Others);
        if others && self.reader.motion() == Some(0) {
            self.claims.extend([Claim::OthersStay, Claim::AllInPlace]);
            self.said = true;
            return true;
        }
        if let Some(on) = self.reader.checked() {
            let panels = self.subjects.iter().filter_map(Subject::panel);
            self.claims
                .extend(panels.map(|name| Claim::Checked(name, on)));
            self.said = true;
            return self.subjects.iter().any(|it| it.panel().is_some());
        }
        if let Some(moved) = self.reader.motion() {
            let panels = self.subjects.iter().filter_map(Subject::panel);
            self.claims.extend(panels.map(|name| match moved {
                0 => Claim::InPlace(name),
                side => Claim::Moved(name, side),
            }));
            self.said = true;
            return true;
        }
        let Some(there) = self.reader.presence() else {
            return false;
        };
        if self.subjects.is_empty() {
            return false;
        }
        self.say(there);
        true
    }

    fn say(&mut self, there: bool) {
        let claims = self.subjects.iter().flat_map(|it| it.claim(there));
        self.claims.extend(claims);
        self.said = true;
    }

    fn finish(mut self, text: &str) -> Result<Vec<Claim>, String> {
        if self.claims.is_empty() || (!self.said && !self.subjects.is_empty()) {
            return Err(format!("step {text:?}: expected a verb for its last words"));
        }
        let is_open = |it: &Claim| matches!(it, Claim::Area(_, true));
        if text.contains("unpinned") && self.claims.iter().any(is_open) {
            self.claims.push(Claim::Pinned(false));
        }
        Ok(self.claims)
    }
}
