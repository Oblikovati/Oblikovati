// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_persistence::package::{SavedDrawingLine, SavedDrawingView, SavedDrawingViews};

#[test]
fn deferred_projection_uses_only_the_active_sheet_and_preserves_line_style() {
    let line = SavedDrawingLine {
        points: vec![[1., 2.], [3., 4.]],
        hidden: true,
    };
    let views = SavedDrawingViews {
        version: SavedDrawingViews::VERSION,
        drawing_recipe: DrawingDocument::new().recipe().clone(),
        views: vec![
            SavedDrawingView {
                sheet: "Other".into(),
                view: "Side".into(),
                lines: vec![line.clone()],
            },
            SavedDrawingView {
                sheet: "Sheet".into(),
                view: "Front".into(),
                lines: vec![line],
            },
        ],
    };
    let output = saved_sheet_projection(&views, "Sheet");
    assert_eq!(output.lines.len(), 1);
    assert_eq!(output.lines[0].points, vec![[1., 2.], [3., 4.]]);
    assert!(output.lines[0].hidden);
    assert!(!output.lines[0].preview);
    assert_eq!(output.error, None);
    assert!(saved_sheet_projection(&views, "Missing").lines.is_empty());
}
