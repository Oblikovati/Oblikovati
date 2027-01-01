// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn row([diameter, pitch, height]: [&str; 3], revolution: f64) -> HelixShapeRow {
    HelixShapeRow {
        diameter: diameter.into(),
        pitch: pitch.into(),
        height: height.into(),
        revolution,
    }
}

fn read(mode: &str, rows: &[HelixShapeRow]) -> Result<Vec<HelixRow>, Error> {
    read_rows(
        &ParameterSheet::new(Default::default()),
        mode,
        rows,
        ([&String::new(); 3], 0.0),
    )
}

#[test]
fn an_empty_size_is_between_its_neighbours() {
    let rows = [
        row(["20 mm", "", ""], 0.0),
        row(["", "10 mm", ""], 1.0),
        row(["", "", ""], 2.0),
        row(["50 mm", "30 mm", ""], 3.0),
    ];
    let found = read("", &rows).unwrap();
    let sizes: Vec<_> = found.iter().map(|it| (it.diameter, it.pitch)).collect();
    assert_eq!(sizes, [(2.0, 1.0), (3.0, 1.0), (4.0, 2.0), (5.0, 3.0)]);
}

/// The mean pitch between the rows gives the turns of a height.
#[test]
fn a_height_gives_the_turns_and_the_turns_give_the_height() {
    let rows = [
        row(["20 mm", "10 mm", "10 mm"], 0.0),
        row(["20 mm", "30 mm", "50 mm"], 0.0),
    ];
    let found = read("pitchHeight", &rows).unwrap();
    assert_eq!((found[0].revolution, found[1].revolution), (1.0, 3.0));
    assert_eq!(height_of_last(&found), 5.0);
}

#[test]
fn a_row_that_has_no_place_or_two_places_is_refused() {
    let first = || row(["20 mm", "10 mm", ""], 0.0);
    let refused = [
        ("", row(["", "", "10 mm"], 1.0), "a height and a revolution"),
        (
            "pitchRevolution",
            row(["", "", "10 mm"], 0.0),
            "got a height",
        ),
        ("pitchHeight", row(["", "", ""], 1.0), "got a revolution"),
        ("", row(["", "0 mm", ""], 1.0), "pitch \"0 mm\""),
        ("", row(["", "", "-5 mm"], 0.0), "height -0.5 cm"),
    ];
    for (mode, second, reason) in refused {
        let cause = read(mode, &[first(), second]).unwrap_err().to_string();
        assert!(cause.contains(reason), "{cause}");
    }
    let none = read("", &[row(["20 mm", "", ""], 0.0), row(["", "", ""], 1.0)]);
    assert!(none.unwrap_err().to_string().contains("no pitch"));
}

#[test]
fn only_a_flat_end_has_angles() {
    let sheet = ParameterSheet::new(Default::default());
    let end = |kind: &str, angle: &str| {
        let end = HelixEndCondition {
            kind: kind.into(),
            transition_angle: angle.into(),
            flat_angle: angle.into(),
        };
        read_end(&sheet, "start", &end)
    };
    assert_eq!(end("natural", "").unwrap(), None);
    let flat = end("flat", "90 deg").unwrap().unwrap();
    assert!((flat.flat_radians - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!(
        end("", "90 deg")
            .unwrap_err()
            .to_string()
            .contains("natural end")
    );
    assert!(
        end("round", "")
            .unwrap_err()
            .to_string()
            .contains("\"round\"")
    );
}
