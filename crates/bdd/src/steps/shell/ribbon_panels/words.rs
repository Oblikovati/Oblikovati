// SPDX-License-Identifier: GPL-2.0-only
//! The words of the ribbon steps, and the part of the window that each of them means.

use super::claims::{Claim, Display, Dock, PANELS, TABS};

/// Different words for one thing. A longer phrase stands before its first words.
const SYNONYMS: &[(&str, &str)] = &[
    ("first part is active", "the part is active"),
    ("with 3D Model active", "with the 3D Model ribbon"),
    ("each listed Tools panel", "EACHROW"),
    ("every listed Manage panel", "EACHROW"),
    (
        "lists panels from the active 3D Model ribbon",
        "lists OWNPANELS",
    ),
    ("lists the 3D Model panels", "lists OWNPANELS"),
    ("visible on Tools", "visible on the Tools ribbon"),
    ("marks Team Web as visible", "shows Team Web checked"),
    ("marks Tutorials as visible", "shows Tutorials checked"),
    (" in the MCAD Software", ""),
    ("temporary 3D Model command groups", "TEMPORARY"),
    ("temporary Tools command groups", "TEMPORARY"),
    ("temporary View command groups", "TEMPORARY"),
    ("temporary command groups", "TEMPORARY"),
    ("temporary part-context commands", "TEMPORARY"),
    ("temporary Home-context commands", "TEMPORARY"),
    ("in tabs-only ribbon display", "minimized to tabs"),
    ("in tabs-only display", "minimized to tabs"),
    (
        "shows its tabs without permanent command groups",
        "is minimized to tabs",
    ),
    (
        "shows its tabs without the group strip",
        "is minimized to tabs",
    ),
    ("shows tabs without the group strip", "is minimized to tabs"),
    (
        "displays tabs without a permanent panel-button strip",
        "is minimized to tabs",
    ),
    (
        "tabs remain visible without a permanent group strip",
        "ribbon is minimized to tabs",
    ),
    (
        "shows the group titles in a narrow strip",
        "shows narrow titles",
    ),
    (
        "displays group titles in a narrow strip",
        "shows narrow titles",
    ),
    ("displays its group titles", "shows narrow titles"),
    ("displays compact group buttons", "shows compact groups"),
    ("displays compact panel buttons", "shows compact groups"),
    ("shows compact panel buttons", "shows compact groups"),
    ("part document", "part"),
    ("same part", "part"),
    ("part workspace", "part"),
    ("panel's", "panel"),
    ("temporary 3D Model command area", "TEMPORARY"),
    ("temporary command area", "TEMPORARY"),
    ("temporary ribbon", "TEMPORARY"),
    ("additional-command area", "AREA"),
    ("additional command areas", "AREA"),
    ("additional command area", "AREA"),
    ("expanded command area", "AREA"),
    ("additional commands", "AREA"),
    ("additional area", "AREA"),
    ("expanded panel", "AREA"),
    ("expanded area", "AREA"),
    ("direct panel visibility list", "LIST"),
    ("panel visibility submenu", "LIST"),
    ("panel visibility list", "LIST"),
    ("direct panel selector", "LIST"),
    ("ribbon panel selector", "LIST"),
    ("part panel selector", "LIST"),
    ("panel checklist", "LIST"),
    ("panel selector", "LIST"),
    ("Show Panels submenu", "LIST"),
    ("panel list", "LIST"),
    ("Show Panels", "LIST"),
    ("checklist", "LIST"),
    ("selector", "LIST"),
    ("submenu", "LIST"),
    ("ribbon context menu", "MENU"),
    ("title context menu", "MENU"),
    ("context menu", "MENU"),
    ("both menus", "MENUS"),
    ("menus", "MENUS"),
    ("title strip", "STRIP"),
    ("part and model browser", "part"),
    ("Home workspace", "Home"),
    ("command groups", "groups"),
    ("group buttons", "groups"),
    ("group button", "group"),
    ("only the ribbon tabs remain visible", "minimized to tabs"),
    ("their earlier positions", "their earlier position"),
];

/// Words that change nothing in a claim.
const FILLERS: [&str; 24] = [
    "it",
    "action",
    "the",
    "a",
    "an",
    "its",
    "their",
    "also",
    "again",
    "still",
    "both",
    "small",
    "open",
    "main",
    "active",
    "every",
    "each",
    "own",
    "unpinned",
    "permanent",
    "command",
    "together",
    "currently",
    "automatically",
];

const CONNECTORS: [&str; 5] = ["and", "while", "but", ",", "then"];

const THERE: [&str; 20] = [
    "expanded",
    "are open",
    "remain visible",
    "remains visible",
    "remain available",
    "remains open",
    "remain open",
    "is displayed",
    "are displayed",
    "is visible",
    "are visible",
    "is restored",
    "is open",
    "reappears",
    "appears",
    "appear",
    "returns",
    "return",
    "opens",
    "visible",
];

const GONE: [&str; 17] = [
    "is no longer visible",
    "is not visible",
    "is not open",
    "is not reopened",
    "is not displayed",
    "remains closed",
    "remains hidden",
    "disappears",
    "disappear",
    "is removed",
    "is closed",
    "is absent",
    "is hidden",
    "are hidden",
    "closes",
    "close",
    "hidden",
];

const ADJECTIVES: [(&str, Option<Claim>); 10] = [
    ("full", Some(Claim::Display(Display::Full))),
    ("expanded", Some(Claim::Display(Display::Full))),
    ("compact", Some(Claim::Display(Display::Buttons))),
    ("floating", Some(Claim::Dock(Dock::Floating))),
    ("left-docked", Some(Claim::Dock(Dock::Left))),
    ("right-docked", Some(Claim::Dock(Dock::Right))),
    ("side-docked", Some(Claim::Dock(Dock::Side))),
    ("top-docked", Some(Claim::Dock(Dock::Top))),
    ("top", Some(Claim::Dock(Dock::Top))),
    ("inactive", None),
];

/// A thing that a step talks about.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Subject {
    Panel(&'static str),
    List,
    Menu,
    Menus,
    Area(Option<&'static str>),
    Strip(Option<&'static str>),
    Temporary,
    /// The ribbon with its tab in front, and what the adjectives say.
    Ribbon(Vec<Claim>),
    Others,
    Part,
    Home,
    /// A button that has a different name than its panel.
    Finish,
}

impl Subject {
    pub(super) fn panel(&self) -> Option<&'static str> {
        match self {
            Self::Panel(name) => Some(name),
            _ => None,
        }
    }

    /// The claims of a verb that says that the thing is there, or that it is not.
    pub(super) fn claim(&self, there: bool) -> Vec<Claim> {
        match self {
            Self::Panel(name) => vec![Claim::Panel(name, there)],
            Self::List => vec![Claim::List(there)],
            Self::Menu => vec![Claim::Menu(there)],
            Self::Menus => vec![Claim::List(there), Claim::Menu(there)],
            Self::Area(panel) => vec![Claim::Area(*panel, there)],
            Self::Strip(panel) => vec![Claim::Strip(*panel, there)],
            Self::Temporary => vec![Claim::Temporary(there)],
            Self::Ribbon(claims) => claims.clone(),
            Self::Others => vec![Claim::OthersStay],
            Self::Part => vec![Claim::Part],
            Self::Home => vec![Claim::Home],
            Self::Finish => vec![Claim::Sketch(there)],
        }
    }
}

/// Reads the words of a step from the left to the right.
pub(super) struct Reader {
    words: Vec<String>,
    at: usize,
}

impl Reader {
    pub(super) fn new(text: &str) -> Self {
        let mut plain = text.replace(',', " , ").replace(['"', '.'], "");
        for &(phrase, name) in SYNONYMS {
            plain = plain.replace(phrase, name);
        }
        let words = plain.split_whitespace();
        let kept = words.filter(|word| !FILLERS.contains(word));
        Self {
            words: kept.map(str::to_owned).collect(),
            at: 0,
        }
    }

    pub(super) fn is_done(&self) -> bool {
        self.at >= self.words.len()
    }

    pub(super) fn rest(&self) -> String {
        self.words[self.at..].join(" ")
    }

    fn starts(&self, phrase: &str) -> bool {
        let plain = phrase.split_whitespace().filter(|it| !FILLERS.contains(it));
        let wanted: Vec<&str> = plain.collect();
        let rest = self.words[self.at..].iter().map(String::as_str);
        !wanted.is_empty() && rest.take(wanted.len()).eq(wanted.iter().copied())
    }

    /// Go behind the first phrase that the text has here.
    fn eat_one<'a>(&mut self, phrases: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
        let found = phrases.into_iter().find(|it| self.starts(it))?;
        let words = found.split_whitespace();
        self.at += words.filter(|it| !FILLERS.contains(it)).count();
        Some(found)
    }

    pub(super) fn eat(&mut self, phrases: &[&str]) -> bool {
        self.eat_one(phrases.iter().copied()).is_some()
    }

    pub(super) fn connector(&mut self) -> bool {
        self.eat(&CONNECTORS)
    }

    pub(super) fn panel(&mut self) -> Option<&'static str> {
        let found = self.eat_one(PANELS)?;
        self.eat(&["panels", "panel", "groups", "group", "row", "title"]);
        Some(found)
    }

    pub(super) fn checked(&mut self) -> Option<bool> {
        const ON: [&str; 4] = ["is checked", "are checked", "remains checked", "checked"];
        const OFF: [&str; 4] = [
            "is unchecked",
            "are unchecked",
            "remains unchecked",
            "unchecked",
        ];
        let found = self.eat(&ON).then_some(true);
        found.or_else(|| self.eat(&OFF).then_some(false))
    }

    pub(super) fn presence(&mut self) -> Option<bool> {
        let gone = self.eat(&GONE).then_some(false);
        gone.or_else(|| self.eat(&THERE).then_some(true))
    }

    /// "remains active" says no more than the tab in front; "is expanded" also says its form.
    pub(super) fn ribbon_state(&mut self) -> Option<Option<Claim>> {
        let start = self.at;
        let verb = self.eat(&["remains", "is", "are"]);
        if self.eat(&["expanded"]) {
            return Some(Some(Claim::Display(Display::Full)));
        }
        let state = self.eat(&["displayed", "restored", "visible", "open"]);
        if state || (verb && (self.is_done() || self.sentence_goes_on())) {
            return Some(None);
        }
        self.at = start;
        None
    }

    fn sentence_goes_on(&self) -> bool {
        CONNECTORS.iter().any(|it| self.starts(it)) || self.starts("with")
    }

    pub(super) fn own_panel(&mut self) -> bool {
        self.eat(&["panels", "panel"])
    }

    pub(super) fn verb_follows(&self) -> bool {
        let verbs = THERE.iter().chain(&GONE).chain(&["checked", "unchecked"]);
        let mut rest = verbs.map(|it| self.starts(it));
        rest.any(|starts| starts)
    }

    /// 0 for the earlier place, else the side to which the thing goes.
    pub(super) fn motion(&mut self) -> Option<i16> {
        const BACK: [&str; 3] = [
            "return to earlier position",
            "returns to earlier position",
            "remain in place",
        ];
        if self.eat(&BACK) {
            return Some(0);
        }
        if self.eat(&["shifts left", "shift left", "shift to left"]) {
            return Some(-1);
        }
        let right = ["shifts right", "shift right", "shift to right"];
        self.eat(&right).then_some(1)
    }

    pub(super) fn fact(&mut self) -> Option<Claim> {
        const DOCKED: [(&str, Dock); 7] = [
            ("at top", Dock::Top),
            ("docked on left", Dock::Left),
            ("docked at left side", Dock::Left),
            ("docked at left", Dock::Left),
            ("docked on right", Dock::Right),
            ("docked at right", Dock::Right),
            ("docked at top", Dock::Top),
        ];
        const PLAIN: [(&str, Claim); 12] = [
            ("EACHROW is checked", Claim::EachRowChecked),
            ("lists OWNPANELS", Claim::OwnPanelsListed),
            ("with pin", Claim::PinThere),
            ("minimized to tabs", Claim::Display(Display::Tabs)),
            ("shows compact groups", Claim::Display(Display::Buttons)),
            ("shows narrow titles", Claim::Display(Display::Titles)),
            ("close gap", Claim::Reflow),
            ("reflow vertically", Claim::Reflow),
            ("reflow", Claim::Reflow),
            ("is pinned", Claim::Pinned(true)),
            ("pinned", Claim::Pinned(true)),
            ("sketch remains in edit mode", Claim::Sketch(true)),
        ];
        let start = self.at;
        self.eat(&["ribbon remains", "ribbon is", "remains", "is"]);
        if let Some(phrase) = self.eat_one(DOCKED.map(|it| it.0)) {
            let dock = DOCKED.into_iter().find(|it| it.0 == phrase)?.1;
            return Some(Claim::Dock(dock));
        }
        if self.starts("minimized to tabs") {
            self.eat(&["minimized to tabs"]);
            return Some(Claim::Display(Display::Tabs));
        }
        self.at = start;
        let phrase = self.eat_one(PLAIN.iter().map(|it| it.0).collect::<Vec<_>>())?;
        PLAIN.into_iter().find(|it| it.0 == phrase).map(|it| it.1)
    }

    /// The ribbon in the words "3D Model ribbon", "full Tools ribbon tab", or "3D Model tab".
    fn ribbon(&mut self) -> Option<Vec<Claim>> {
        let start = self.at;
        let mut claims = Vec::new();
        while let Some(word) = self.eat_one(ADJECTIVES.iter().map(|it| it.0).collect::<Vec<_>>()) {
            let claim = ADJECTIVES.iter().find(|it| it.0 == word);
            claims.extend(claim.and_then(|it| it.1.clone()));
        }
        let tab = self.eat_one(TABS);
        let named = self.eat(&["ribbon tab", "ribbon", "tab"]);
        // "3D Model Modify panel" names the tab before the panel.
        let of_model = tab == Some("3D Model") && PANELS.iter().any(|it| self.starts(it));
        let before_panel = of_model || (tab.is_some() && self.starts("LIST"));
        if !named && !before_panel {
            self.at = start;
            return None;
        }
        self.tab_state(tab, &mut claims);
        Some(claims)
    }

    fn tab_state(&mut self, tab: Option<&'static str>, claims: &mut Vec<Claim>) {
        let Some(tab) = tab else { return };
        let hidden = self.eat(&["remains inactive", "is inactive"]);
        claims.push(Claim::Tab(tab, !hidden));
    }

    pub(super) fn place(&mut self) -> Option<Vec<Claim>> {
        const LISTS: [&str; 5] = ["in LIST", "in list", "in checklist", "for", "on ribbon"];
        if self.eat(&LISTS) {
            return Some(Vec::new());
        }
        let start = self.at;
        if self.eat(&["from", "in", "on", "to", "of", "beneath"])
            && let Some(claims) = self.ribbon()
        {
            return Some(claims);
        }
        self.at = start;
        None
    }

    pub(super) fn subject(&mut self) -> Option<Subject> {
        if let Some(found) = self.named_subject() {
            return Some(found);
        }
        if let Some(found) = self.temporary_panel() {
            return Some(found);
        }
        if let Some(claims) = self.ribbon() {
            return Some(Subject::Ribbon(claims));
        }
        let panel = self.panel();
        if self.eat(&["AREA"]) {
            return Some(Subject::Area(panel));
        }
        if self.eat(&["STRIP"]) {
            return Some(Subject::Strip(panel));
        }
        panel.map(Subject::Panel)
    }

    /// "the temporary Options panel" is the window with the commands of one panel.
    fn temporary_panel(&mut self) -> Option<Subject> {
        let start = self.at;
        if self.eat(&["temporary"]) && self.panel().is_some() {
            return Some(Subject::Temporary);
        }
        self.at = start;
        None
    }

    fn named_subject(&mut self) -> Option<Subject> {
        const OTHERS: [&str; 10] = [
            "other compact groups",
            "remaining ribbon groups",
            "remaining ribbon panels",
            "other visible Sketch panels",
            "other visible Tools panels",
            "other ribbon panels",
            "other visible panels",
            "remaining groups",
            "other groups",
            "other panels",
        ];
        const NAMED: [(&str, Subject); 8] = [
            ("Finish", Subject::Finish),
            ("menu", Subject::Menu),
            ("LIST", Subject::List),
            ("MENUS", Subject::Menus),
            ("MENU", Subject::Menu),
            ("TEMPORARY", Subject::Temporary),
            ("part", Subject::Part),
            ("Home", Subject::Home),
        ];
        if self.eat(&OTHERS) {
            return Some(Subject::Others);
        }
        let word = self.eat_one(NAMED.iter().map(|it| it.0).collect::<Vec<_>>())?;
        NAMED.into_iter().find(|it| it.0 == word).map(|it| it.1)
    }
}
