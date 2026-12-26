// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for model pick cue positioning.

use super::cue_position;

#[test]
fn cue_stays_on_screen_and_hides_when_pointer_leaves() {
    assert_eq!(
        cue_position([98., 98.], [98., 98.], [20., 10.], [100., 100.], [1., 1.]),
        Some([68., 82.])
    );
    assert_eq!(
        cue_position([50., 50.], [70., 50.], [20., 10.], [100., 100.], [1., 1.]),
        None
    );
    assert_eq!(
        cue_position([50., 50.], [50., 50.], [100., 10.], [100., 100.], [1., 1.]),
        None
    );
    assert_eq!(
        cue_position(
            [f32::NAN, 50.],
            [50., 50.],
            [20., 10.],
            [100., 100.],
            [1., 1.]
        ),
        None
    );
    assert_eq!(
        cue_position([50., 50.], [57., 50.], [20., 10.], [100., 100.], [2., 2.]),
        None
    );
}
