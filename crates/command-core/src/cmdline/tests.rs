// SPDX-License-Identifier: GPL-2.0-only
use super::{state::CommandSubmission, *};
use std::collections::BTreeMap;

#[test]
fn parser_handles_absolute_relative_cartesian_polar_and_3d_coords() {
    assert_eq!(
        parse_coord("10,5"),
        Some(CommandCoord {
            x: 10.0,
            y: 5.0,
            z: 0.0,
            relative: false,
            has_z: false,
        })
    );
    assert_eq!(
        parse_coord("10,5,2.5"),
        Some(CommandCoord {
            x: 10.0,
            y: 5.0,
            z: 2.5,
            relative: false,
            has_z: true,
        })
    );
    assert_eq!(
        parse_coord("@-3,4"),
        Some(CommandCoord {
            x: -3.0,
            y: 4.0,
            z: 0.0,
            relative: true,
            has_z: false,
        })
    );
    let polar = parse_coord("@10<90").unwrap();
    assert!(polar.relative);
    assert!(polar.x.abs() < 1e-9);
    assert!((polar.y - 10.0).abs() < 1e-9);

    let abs_polar = parse_coord("10<0").unwrap();
    assert!(!abs_polar.relative);
    assert!((abs_polar.x - 10.0).abs() < 1e-9);
    assert!(abs_polar.y.abs() < 1e-9);

    assert_eq!(parse_coord(""), None);
    assert_eq!(parse_coord("@"), None);
    assert_eq!(parse_coord("1,2,3,4"), None);
    assert_eq!(parse_coord("NaN,0"), None);
    assert_eq!(parse_distance("25.5"), Some(25.5));
    assert_eq!(parse_distance("inf"), None);
    assert_eq!(parse_distance("abc"), None);
}

#[test]
fn keyword_matching_prefers_exact_then_unambiguous_prefix() {
    let opts = &["Close", "Center", "Undo"];
    assert_eq!(match_keyword("close", opts), Some("Close"));
    assert_eq!(match_keyword("u", opts), Some("Undo"));
    assert_eq!(match_keyword("cl", opts), Some("Close"));
    assert_eq!(match_keyword("c", opts), None); // ambiguous between Close and Center
    assert_eq!(match_keyword("", opts), None);
}

#[test]
fn scrollback_caps_ring_and_deduplicates_consecutive_history() {
    let mut sb = CommandScrollback::new(3);
    sb.append("a", CommandSeverity::Info);
    sb.append("b", CommandSeverity::Echo);
    sb.append("c", CommandSeverity::Warning);
    sb.append("d", CommandSeverity::Error);
    assert_eq!(sb.len(), 3);
    assert_eq!(sb.lines()[0].text, "b");
    assert_eq!(sb.lines()[2].text, "d");

    sb.record_command("LINE");
    sb.record_command("LINE");
    sb.record_command("CIRCLE");
    assert_eq!(sb.history(), &["LINE", "CIRCLE"]);
    assert_eq!(sb.last_command(), Some("CIRCLE"));

    sb.clear();
    assert!(sb.is_empty());
    assert_eq!(sb.last_command(), Some("CIRCLE"));
}

#[test]
fn vocabulary_invariants_hold_with_zero_duplicates_and_complete_coverage() {
    let vocab = CommandVocabulary::default_vocabulary();
    let mut seen_words: BTreeMap<String, &'static str> = BTreeMap::new();
    for spec in vocab.entries() {
        assert!(!spec.action_id.is_empty());
        assert!(
            !spec.summary.is_empty(),
            "missing summary on {}",
            spec.canonical
        );
        assert!(
            !spec.example.is_empty(),
            "missing example on {}",
            spec.canonical
        );
        for &word in std::iter::once(&spec.canonical).chain(spec.aliases.iter()) {
            assert!(
                word.chars().count() >= 2,
                "single-letter word {word:?} forbidden by ADR-0037"
            );
            let upper = word.to_ascii_uppercase();
            if let Some(prev) = seen_words.insert(upper.clone(), spec.action_id) {
                panic!(
                    "duplicate vocabulary word {upper} for {prev} and {}",
                    spec.action_id
                );
            }
        }
    }
    // Spot-check Go Command Manual categories + Unified Surfacing commands
    for (word, expected_action) in [
        ("LINE", "Sketch.Line"),
        ("REC", "Sketch.Rectangle"),
        ("CO", "Sketch.Copy"),
        ("TR", "Sketch.Trim"),
        ("EX", "Sketch.Extend"),
        ("EXT", "Create.Extrude"),
        ("FILLETEDGE", "Modify.Fillet"),
        ("PRESSPULL", "Modify.DirectEdit"),
        ("SURFPATCH", "Surface.Patch"),
        ("SURFSKIN", "Create.Loft"),
        ("SKIN", "Create.Loft"),
        ("SURFRAIL", "Surface.Rail"),
        ("SURFSQUARE", "Surface.Square"),
        ("CVCURVE", "Surface.CvCurve"),
        ("FITNURBS", "Surface.FitNurbsFromMesh"),
        ("SYMMETRY", "Surface.Symmetry"),
        ("WORKPLANE", "WorkPlane.Offset"),
        ("MATE", "Assembly.Mate"),
        ("FLANGE", "SheetMetal.Flange"),
        ("VIEWBASE", "Drawing.BaseView"),
        ("LINE3D", "Sketch3D.Line"),
        ("ZE", "View.ZoomAll"),
        ("View.Front", "View.Orient.Front"),
        ("View.Right", "View.Orient.Right"),
        ("UNDO", "edit.undo"),
        ("QSAVE", "file.save"),
    ] {
        let resolved = vocab
            .resolve(word)
            .unwrap_or_else(|| panic!("expected {word} in vocabulary"));
        assert_eq!(resolved.action_id, expected_action);
    }
    assert!(vocab.entries().len() >= 200);
    let manual = vocab.render_manual();
    assert!(manual.contains("`SURFSKIN`"));
    assert!(manual.contains("`EXTRUDE`"));
}

#[test]
fn completions_rank_exact_and_context_matches_first() {
    let vocab = CommandVocabulary::default_vocabulary();
    let sketch_hits = vocab.completions("RE", Some(CommandContext::Sketch2D));
    assert!(!sketch_hits.is_empty());
    assert_eq!(sketch_hits[0].canonical, "RECTANG");

    let exact_alias = vocab.completions("REC", Some(CommandContext::Sketch2D));
    assert_eq!(exact_alias[0].canonical, "RECTANG");
}

#[test]
fn command_window_state_handles_relative_coords_repeat_and_builtins() {
    let mut state = CommandWindowState::default();
    assert_eq!(
        state.classify_submission("", false, &[]),
        CommandSubmission::Empty
    );
    assert_eq!(
        state.classify_submission("LINE 0,0 @10,0", false, &[]),
        CommandSubmission::StartCommand {
            word: "LINE".into(),
            inline: vec!["0,0".into(), "@10,0".into()],
        }
    );
    assert_eq!(
        state.classify_submission("", false, &[]),
        CommandSubmission::StartCommand {
            word: "LINE".into(),
            inline: Vec::new(),
        }
    );
    let first = state.parse_step_token("5,5", &["Close", "Undo"]).unwrap();
    assert_eq!(
        first,
        CommandToken::Coord(CommandCoord {
            x: 5.0,
            y: 5.0,
            z: 0.0,
            relative: false,
            has_z: false,
        })
    );
    let second = state.parse_step_token("@10<0", &["Close", "Undo"]).unwrap();
    let CommandToken::Coord(c) = second else {
        panic!("expected coord");
    };
    assert!((c.x - 15.0).abs() < 1e-9);
    assert!((c.y - 5.0).abs() < 1e-9);

    assert_eq!(
        state.classify_submission("c", true, &["Close", "Undo"]),
        CommandSubmission::ActiveToolToken(CommandToken::Keyword("Close".into()))
    );
    assert_eq!(
        state.classify_submission("HELP EXTRUDE", false, &[]),
        CommandSubmission::HandledLocally
    );
    assert!(
        state
            .scrollback()
            .lines()
            .iter()
            .any(|l| l.text.contains("EXTRUDE"))
    );
    assert_eq!(
        state.classify_submission("CLEAR", false, &[]),
        CommandSubmission::HandledLocally
    );
    assert!(state.scrollback().is_empty());
}
