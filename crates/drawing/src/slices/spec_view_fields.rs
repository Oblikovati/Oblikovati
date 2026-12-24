// SPDX-License-Identifier: GPL-2.0-only
//! The panel fields of the view commands (#4399).
//!
//! The clicks on the sheet fill the selection fields from the first to the last. The id of a field
//! tells the host what to look for: `parent`, `view`, and `source` need a view, `edge` needs a
//! straight curve, and each other field needs a location.

use super::spec::{FieldBlueprint, SectionBlueprint};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Dimension;

/// The view styles of a panel with their names in the API.
pub(super) const STYLES: [(&str, &str); 6] = [
    ("From Base", "fromBase"),
    ("Hidden Line", "hiddenLine"),
    ("Hidden Line Removed", "hiddenLineRemoved"),
    ("Wireframe", "wireframe"),
    ("Shaded", "shaded"),
    ("Shaded with Hidden Lines", "shadedHiddenLine"),
];
const STYLE_LABELS: &[&str] = &labels();
/// A base view has no parent that gives it a style.
const BASE_STYLE_LABELS: &[&str] = STYLE_LABELS.split_at(1).1;

const fn labels() -> [&'static str; STYLES.len()] {
    let mut labels = [""; STYLES.len()];
    let mut index = 0;
    while index < STYLES.len() {
        labels[index] = STYLES[index].0;
        index += 1;
    }
    labels
}

const fn pick(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::selector(id, label, SelectorKind::AnyEntity, 1, Some(1))
}

pub(super) const fn millimetres(
    id: &'static str,
    label: &'static str,
    default: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::quantity(id, label, Dimension::Unitless, default)
}

const PARENT: FieldBlueprint = pick("parent", "Parent View");
const LOCATION: FieldBlueprint = pick("location", "Placement");
const TARGET: FieldBlueprint = pick("view", "Target View");
const NAME: FieldBlueprint = FieldBlueprint::text("name", "Name");
const STYLE: FieldBlueprint = FieldBlueprint::choice("style", "Style", STYLE_LABELS, "From Base");
/// Empty: the scale of the parent view, or two times that scale for a detail view.
const SCALE: FieldBlueprint = FieldBlueprint::text("scale", "Scale");

pub(super) const BASE_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "base_view",
    title: "Base View",
    fields: &[
        FieldBlueprint::text("model", "Model"),
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Front", "Back", "Top", "Bottom", "Left", "Right", "Iso"],
            "Front",
        ),
        FieldBlueprint::choice("style", "Style", BASE_STYLE_LABELS, "Hidden Line"),
        FieldBlueprint::quantity("scale", "Scale", Dimension::Unitless, "1"),
        NAME,
        pick("placement", "Sheet Location"),
    ],
}];

pub(super) const PROJECTED_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Projected View",
    fields: &[PARENT, LOCATION, STYLE, SCALE, NAME],
}];

pub(super) const SECTION_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Section View",
    fields: &[
        PARENT,
        pick("start", "Start of Cutting Line"),
        pick("end", "End of Cutting Line"),
        LOCATION,
        FieldBlueprint::choice("line", "Section Type", &["Full", "Half", "Stepped"], "Full"),
        FieldBlueprint::toggle("reverse", "Reverse Direction", false),
        FieldBlueprint::choice("depth", "Section Depth", &["Full", "Distance"], "Full"),
        millimetres("depth_mm", "Distance (mm)", "10"),
        FieldBlueprint::toggle("only_cut", "Show Only the Cut", false),
        STYLE,
        SCALE,
        NAME,
    ],
}];

pub(super) const DETAIL_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Detail View",
    fields: &[
        PARENT,
        pick("center", "Fence Center"),
        pick("rim", "Point on the Fence"),
        LOCATION,
        FieldBlueprint::choice(
            "fence",
            "Fence Shape",
            &["Circular", "Rectangular"],
            "Circular",
        ),
        STYLE,
        SCALE,
        NAME,
    ],
}];

pub(super) const AUXILIARY_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Auxiliary View",
    fields: &[PARENT, pick("edge", "Edge"), LOCATION, STYLE, SCALE, NAME],
}];

pub(super) const BREAK_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "view_modifier",
    title: "Break",
    fields: &[
        TARGET,
        pick("start", "Start of Break"),
        pick("end", "End of Break"),
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Horizontal", "Vertical"],
            "Horizontal",
        ),
        FieldBlueprint::choice(
            "break_style",
            "Style",
            &["Structural", "Rectangular"],
            "Structural",
        ),
        millimetres("gap", "Gap (mm)", "5"),
    ],
}];

pub(super) const BREAK_OUT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "view_modifier",
    title: "Break Out",
    fields: &[
        TARGET,
        pick("center", "Boundary Center"),
        pick("rim", "Point on the Boundary"),
        FieldBlueprint::choice(
            "depth",
            "Depth",
            &["Through Part", "From Point"],
            "Through Part",
        ),
        millimetres("depth_mm", "Distance (mm)", "10"),
    ],
}];

pub(super) const SLICE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "view_modifier",
    title: "Slice",
    fields: &[
        TARGET,
        pick("source", "View with the Slice Line"),
        pick("start", "Start of Slice Line"),
        pick("end", "End of Slice Line"),
    ],
}];

pub(super) const CENTERLINE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "annotation",
    title: "Annotation",
    fields: &[TARGET],
}];

pub(super) const OVERLAY_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "view_modifier",
    title: "Overlay",
    fields: &[
        TARGET,
        FieldBlueprint::text("representation", "Positional Representation"),
    ],
}];
