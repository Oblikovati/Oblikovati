// SPDX-License-Identifier: GPL-2.0-only
//! Studio keyframe animation, channel parameter control, expression cycle checking,
//! and NURBS motion-path evaluation (Milestone M49; Refs #4260, #4261).

use crate::surfacing::curves::NurbsCurve3D;
use std::collections::{BTreeMap, BTreeSet};

/// Standard 9-DOF transform animation channels for Studio objects.
pub const ALL_TRANSFORM_CHANNELS: &[&str] = &[
    "TranslateX",
    "TranslateY",
    "TranslateZ",
    "RotateX",
    "RotateY",
    "RotateZ",
    "ScaleX",
    "ScaleY",
    "ScaleZ",
];

/// Studio animation playback, keyframe store, expression graph, and motion-path state.
#[derive(Clone, Debug, Default)]
pub struct StudioAnimationState {
    pub auto_keyframe: bool,
    pub current_frame: i32,
    pub playback_start: i32,
    pub playback_end: i32,
    /// `(object_id, channel)` -> set of keyed frame numbers.
    pub keyframes: BTreeMap<(String, String), BTreeSet<i32>>,
    pub editor_open: bool,
    /// `source_channel` -> `referenced_channel` expression dependency links.
    pub expressions: BTreeMap<String, String>,
    pub expression_refused: bool,
    pub cycle_report: Option<String>,
    pub motion_path_curve: Option<NurbsCurve3D>,
    pub motion_path_start_frame: i32,
    pub motion_path_end_frame: i32,
    pub motion_path_attached: bool,
    pub enabled_channels: BTreeSet<String>,
    pub use_parameter_control: bool,
    pub active_object: String,
    pub group_children: Vec<String>,
}

impl StudioAnimationState {
    /// Insert a keyframe for `object_id` on `channel` at `frame`.
    pub fn insert_key(&mut self, object_id: &str, channel: &str, frame: i32) {
        self.keyframes
            .entry((object_id.to_string(), channel.to_string()))
            .or_default()
            .insert(frame);
    }

    /// Return `true` if `object_id` has any keyframe at `frame`.
    pub fn has_key_at(&self, object_id: &str, frame: i32) -> bool {
        self.keyframes
            .iter()
            .any(|((o, _), frames)| o == object_id && frames.contains(&frame))
    }

    /// Return `true` if `object_id` already has at least one keyframe on any channel.
    pub fn is_object_animated(&self, object_id: &str) -> bool {
        self.keyframes.keys().any(|(o, _)| o == object_id)
    }

    /// Move `active_object` at `frame`; creates an auto-keyframe only if `auto_keyframe` is on
    /// and the object is already animated.
    pub fn move_active_object_at(&mut self, frame: i32) -> bool {
        self.current_frame = frame;
        let obj = self.active_object.clone();
        if self.auto_keyframe && self.is_object_animated(&obj) {
            self.insert_key(&obj, "TranslateX", frame);
            true
        } else {
            false
        }
    }

    /// Move `active_object` at `current_frame`.
    pub fn move_active_object(&mut self) -> bool {
        let frame = self.current_frame;
        self.move_active_object_at(frame)
    }

    /// Open the animation editor and return `(channel_count, total_keyframe_count)` for `active_object`.
    pub fn open_editor(&mut self) -> (usize, usize) {
        self.editor_open = true;
        self.active_object_channel_summary()
    }

    /// Return `(channel_count, total_keyframe_count)` for `active_object`.
    pub fn active_object_channel_summary(&self) -> (usize, usize) {
        let obj = &self.active_object;
        let channels = self.keyframes.keys().filter(|(o, _)| o == obj).count();
        let total_keys = self
            .keyframes
            .iter()
            .filter(|((o, _), _)| o == obj)
            .map(|(_, frames)| frames.len())
            .sum();
        (channels, total_keys)
    }

    /// Attempt to add a channel expression `src -> dst`, rejecting cycles with a diagnostic report.
    pub fn set_channel_expression(&mut self, src: &str, dst: &str) -> Result<(), String> {
        if self.would_create_cycle(src, dst) {
            let report = format!("cycle detected: {src} -> {dst} -> {src}");
            self.expression_refused = true;
            self.cycle_report = Some(report.clone());
            return Err(report);
        }
        self.expressions.insert(src.to_string(), dst.to_string());
        self.expression_refused = false;
        self.cycle_report = None;
        Ok(())
    }

    /// Check whether adding `start -> target` would form a cycle in `expressions`.
    pub fn would_create_cycle(&self, start: &str, target: &str) -> bool {
        if start == target {
            return true;
        }
        let mut visited = BTreeSet::new();
        let mut current = target;
        while let Some(next) = self.expressions.get(current) {
            if next == start {
                return true;
            }
            if !visited.insert(next.as_str()) {
                return false;
            }
            current = next.as_str();
        }
        false
    }

    /// Attach `active_object` to the configured `motion_path_curve`.
    pub fn attach_motion_path(&mut self) -> Result<(), String> {
        if self.motion_path_curve.is_none() {
            return Err("motion path requires a path curve".to_string());
        }
        self.motion_path_attached = true;
        Ok(())
    }

    /// Evaluate the attached motion path at `frame` using linear timing over `[start, end]`.
    pub fn eval_motion_path_at_frame(&self, frame: i32) -> Result<[f64; 3], String> {
        if !self.motion_path_attached {
            return Err("object is not attached to a motion path".to_string());
        }
        let curve = self
            .motion_path_curve
            .as_ref()
            .ok_or_else(|| "missing motion path curve".to_string())?;
        let span = self.motion_path_end_frame - self.motion_path_start_frame;
        if span <= 0 {
            return Err("invalid motion path frame range".to_string());
        }
        let t = ((frame - self.motion_path_start_frame) as f64 / span as f64).clamp(0.0, 1.0);
        Ok(curve.eval(t))
    }

    /// Set keyframes on `active_object` at `current_frame` respecting `use_parameter_control`.
    pub fn set_keyframe_current(&mut self) {
        let obj = self.active_object.clone();
        let frame = self.current_frame;
        let channels: Vec<String> = if self.use_parameter_control {
            self.enabled_channels.iter().cloned().collect()
        } else {
            ALL_TRANSFORM_CHANNELS
                .iter()
                .map(|s| (*s).to_string())
                .collect()
        };
        for ch in channels {
            self.insert_key(&obj, &ch, frame);
        }
    }

    /// Set keyframes on `active_object` and all `group_children` at `current_frame`.
    pub fn set_keyframe_hierarchy_below(&mut self) {
        let frame = self.current_frame;
        let group = self.active_object.clone();
        let children = self.group_children.clone();
        for target in std::iter::once(group).chain(children) {
            for ch in ALL_TRANSFORM_CHANNELS {
                self.insert_key(&target, ch, frame);
            }
        }
    }

    /// Set playback start and end frames.
    pub fn set_playback_range(&mut self, start_frame: i32, end_frame: i32) {
        self.playback_start = start_frame;
        self.playback_end = end_frame;
    }

    /// Return the sequence of frames covered by the active playback range.
    pub fn playback_frames(&self) -> Vec<i32> {
        if self.playback_end < self.playback_start {
            return Vec::new();
        }
        (self.playback_start..=self.playback_end).collect()
    }

    /// Key `active_object`'s `TranslateX` across a strided frame range `start..=end` with `stride > 0`.
    pub fn set_keyframe_range(&mut self, start: i32, end: i32, stride: i32) -> Result<(), String> {
        if stride <= 0 {
            return Err(format!("frame range stride must be > 0 (got {stride})"));
        }
        let obj = self.active_object.clone();
        let mut f = start;
        while f <= end {
            self.insert_key(&obj, "TranslateX", f);
            f += stride;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_keyframe_only_keys_already_animated_objects() {
        let mut anim = StudioAnimationState {
            auto_keyframe: true,
            active_object: "surf_1".into(),
            ..Default::default()
        };
        assert!(!anim.move_active_object_at(10));
        assert!(anim.keyframes.is_empty());

        anim.insert_key("surf_1", "TranslateX", 1);
        assert!(anim.move_active_object_at(10));
        assert!(anim.has_key_at("surf_1", 10));
    }

    #[test]
    fn channel_expression_rejects_cycles() {
        let mut anim = StudioAnimationState::default();
        assert!(anim.set_channel_expression("A", "B").is_ok());
        assert!(anim.set_channel_expression("B", "A").is_err());
        assert!(anim.expression_refused);
        assert!(anim.cycle_report.as_deref().unwrap().contains("cycle"));
    }

    #[test]
    fn strided_frame_range_inserts_expected_frames() {
        let mut anim = StudioAnimationState {
            active_object: "obj".into(),
            ..Default::default()
        };
        anim.set_keyframe_range(1, 10, 3).unwrap();
        let frames = anim
            .keyframes
            .get(&("obj".into(), "TranslateX".into()))
            .unwrap();
        let expected: BTreeSet<i32> = [1, 4, 7, 10].into_iter().collect();
        assert_eq!(frames, &expected);
    }
}
