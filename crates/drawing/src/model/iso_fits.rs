// SPDX-License-Identifier: GPL-2.0-only
//! The limits of the hole classes of ISO 286-2 for sizes to 500 mm (#4399).

/// The upper end of each range of sizes, in millimetres.
const RANGES_MM: [f64; 13] = [
    3.0, 6.0, 10.0, 18.0, 30.0, 50.0, 80.0, 120.0, 180.0, 250.0, 315.0, 400.0, 500.0,
];
/// ISO 286-1, table 1: the width of the tolerance grades 6 to 11 in micrometres.
const GRADES_UM: [[u16; 13]; 6] = [
    [6, 8, 9, 11, 13, 16, 19, 22, 25, 29, 32, 36, 40],
    [10, 12, 15, 18, 21, 25, 30, 35, 40, 46, 52, 57, 63],
    [14, 18, 22, 27, 33, 39, 46, 54, 63, 72, 81, 89, 97],
    [25, 30, 36, 43, 52, 62, 74, 87, 100, 115, 130, 140, 155],
    [40, 48, 58, 70, 84, 100, 120, 140, 160, 185, 210, 230, 250],
    [60, 75, 90, 110, 130, 160, 190, 220, 250, 290, 320, 360, 400],
];
/// The smallest distance of the holes F and G from the nominal size, in micrometres.
const F_UM: [u16; 13] = [6, 10, 13, 16, 20, 25, 30, 36, 43, 50, 56, 62, 68];
const G_UM: [u16; 13] = [2, 4, 5, 6, 7, 9, 10, 12, 14, 15, 17, 18, 20];
const MM_PER_UM: f64 = 0.001;

/// The hole classes that the editor of a dimension offers.
pub(crate) const HOLE_FITS: &[&str] = &["H6", "H7", "H8", "H9", "H10", "H11", "G7", "F8", "JS7"];
/// The shaft classes. A dimension shows only their names, thus they need no limits.
pub(crate) const SHAFT_FITS: &[&str] = &["g6", "h6", "h7", "f7", "js6", "k6", "m6", "n6", "p6"];

/// The upper and the lower deviation of a hole in millimetres; `None` for a class that is not in
/// [`HOLE_FITS`], and for a size outside the ranges of the standard.
pub(crate) fn hole_deviations_mm(class: &str, size_mm: f64) -> Option<[f64; 2]> {
    let range = RANGES_MM.iter().position(|end| size_mm <= *end);
    let range = range.filter(|_| size_mm > 0.0)?;
    let split = class.find(|letter: char| letter.is_ascii_digit())?;
    let (zone, grade) = class.split_at(split);
    let grade = grade.parse::<usize>().ok()?.checked_sub(6)?;
    let width = f64::from(GRADES_UM.get(grade)?[range]);
    let lower = match zone {
        "H" => 0.0,
        "G" => f64::from(G_UM[range]),
        "F" => f64::from(F_UM[range]),
        "JS" => -0.5 * width,
        _ => return None,
    };
    Some([lower + width, lower].map(|limit| limit * MM_PER_UM))
}
