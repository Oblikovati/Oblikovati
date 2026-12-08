// SPDX-License-Identifier: GPL-2.0-only
//! Feature-gated (`test-support`) bridge for `crates/bdd-legacy` (#4298).
//!
//! Never compiled into default production builds of `oblikovati-head` or the `oblikovati` binary.
//! Deleted together with `crates/bdd-legacy` and `DesktopOwner` in #4298.

#![allow(unused_imports, dead_code)]

pub use crate::capture_png::{NativeWindowCaptureFiles, WindowCaptureFiles};

pub mod capture_png {
    pub use crate::capture_png::{NativeWindowCaptureFiles, WindowCaptureFiles};
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod drawing_fixture_replay {
    pub fn evaluate(
        history: &oblikovati_model::history::DocumentEditHistory,
        document: oblikovati_model::identity::DocumentGuid,
    ) -> Result<
        oblikovati_model::feature::part::PartFeatureEvaluation<
            oblikovati_martensite::NamedSolid,
            oblikovati_martensite::EvaluationFailure,
        >,
        String,
    > {
        crate::drawing_fixture_replay::evaluate(history, document)
    }
}

pub mod frames {
    use crate::{HeadGuiUpdate, HeadOptions, HeadSummary, HeadWindow, HeadWork};
    use oblikovati_viewport::ViewportEvent;

    pub fn run_frames(
        window: &mut dyn HeadWindow,
        options: HeadOptions,
        work: &mut dyn HeadWork,
    ) -> Result<HeadSummary, String> {
        crate::frames::run_frames(window, options, work)
    }

    pub fn retire_head_run(
        outcome: Result<HeadSummary, String>,
        owner: &mut dyn HeadWork,
        window: &mut dyn HeadWindow,
    ) -> Result<HeadSummary, String> {
        crate::frames::retire_head_run(outcome, owner, window)
    }

    #[cfg(target_os = "linux")]
    pub fn advance_gui_for_native_test(
        window: &mut dyn HeadWindow,
        owner: &mut dyn HeadWork,
        event: Option<&ViewportEvent>,
    ) -> Result<HeadGuiUpdate, String> {
        crate::frames::advance_gui_for_native_test(window, owner, event)
    }
}

pub mod owner {
    pub mod owner_extrusion {
        pub mod owner_extrusion_profile_hover {
            pub const PROFILE_HOVER_PREHIGHLIGHT: [f32; 4] =
                crate::owner::owner_extrusion::owner_extrusion_profile_hover::PROFILE_HOVER_PREHIGHLIGHT;
        }
    }

    pub mod sketch_tools_gui {
        pub mod sketch_image {
            pub mod props {
                pub fn resolve_image_decoded(
                    image: &oblikovati_model::document_sketch::SketchImage,
                ) -> Option<crate::sketch_image_decode::DecodedSketchImage> {
                    crate::owner::sketch_tools_gui::sketch_image::props::resolve_image_decoded(
                        image,
                    )
                }
            }
        }
    }
}

pub mod part_scene {
    pub const NEW_SOLID_PREVIEW: [f32; 4] = crate::part_scene::NEW_SOLID_PREVIEW;
    pub const DISPLAY_MESH: oblikovati_martensite::PrismMeshOptions =
        crate::part_scene::DISPLAY_MESH;
    #[cfg(target_os = "linux")]
    pub const THREAD_OVERLAY_COLOR: [f32; 4] = crate::part_scene::THREAD_OVERLAY_COLOR;

    pub mod resolution_policy {
        pub fn desktop_policy() -> oblikovati_martensite::PrismResolutionPolicy {
            crate::part_scene::resolution_policy::desktop_policy()
        }
    }
}

pub mod part_view_display {
    pub use crate::part_view_display::WindowPartViewDisplay;
}

pub mod scene_fixture {
    pub use oblikovati_model::test_sketch_prism::*;
}

pub mod sketch_geometric {
    pub fn wire_sketch_index(
        sketches: &oblikovati_model::document_sketch::DocumentSketches,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Result<i64, String> {
        crate::sketch_geometric::wire_sketch_index(sketches, sketch)
    }
}

pub mod sketch_image_decode {
    pub use crate::sketch_image_decode::DecodedSketchImage;

    #[cfg(target_os = "linux")]
    pub fn render_oriented_rgba(
        img: &DecodedSketchImage,
        orientation: oblikovati_model::document_sketch::SketchImageOrientation,
        use_mask: bool,
        chroma_key: Option<[u8; 3]>,
    ) -> (u32, u32, Vec<u8>) {
        crate::sketch_image_decode::render_oriented_rgba(img, orientation, use_mask, chroma_key)
    }
}

pub mod startup {
    pub fn open_startup_documents<D: crate::ScriptDocumentOwner>(
        owner: &mut D,
        documents: &[std::path::PathBuf],
    ) -> Result<(), String> {
        crate::startup::open_startup_documents(owner, documents)
    }
}

pub mod test_context {
    pub use oblikovati_gui::test_context::{TestContext, TestContextLease, acquire, create};
}

pub mod view_orientation {
    use oblikovati_gui::{GuiOrientCommand, GuiViewAxes};
    use oblikovati_viewport::ViewportCamera;

    pub fn view_axes(camera: &ViewportCamera) -> GuiViewAxes {
        crate::view_orientation::view_axes(camera)
    }

    pub fn oriented(camera: &ViewportCamera, command: GuiOrientCommand) -> ViewportCamera {
        crate::view_orientation::oriented(camera, command)
    }
}

pub mod work {
    pub use crate::HeadWork;
}

pub mod work_sketch {
    pub use crate::HeadSketchWork;
}

pub mod native {
    pub use crate::native::NativeHeadWindow;
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub use crate::native::owner::{
        NativeDesktopOwner, NativeOwnerWake, NativeScriptDesktop, native_owner, native_owner_at,
        native_script_engine, native_script_owner,
    };
    pub use crate::{HeadOptions, HeadPresentation, HeadSummary, HeadWindow};
    pub use oblikovati_gui::test_drawn_windows as drawn_windows;
    pub use oblikovati_gui::test_quick_access_icons as quick_access_icons;
    pub use oblikovati_viewport::{
        Viewport, ViewportEvent, ViewportPresentation, ViewportRuntime, ViewportScene, ViewportWake,
    };

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub mod preferences {
        pub use crate::native::preferences::{
            NativeWorkspaceLayout, load_native_application_options,
        };
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub mod scene_tests {
        use super::{NativeDesktopOwner, NativeHeadWindow};
        use oblikovati_viewport::ViewportCapture;

        pub fn open_native_part(owner: &mut NativeDesktopOwner, path: &std::path::Path) -> u64 {
            crate::native::scene_tests::open_native_part(owner, path)
        }

        pub fn native_set(owner: &mut NativeDesktopOwner, name: &str, expression: &str) {
            crate::native::scene_tests::native_set(owner, name, expression);
        }

        pub fn submit_native_scene(owner: &mut NativeDesktopOwner, window: &mut NativeHeadWindow) {
            crate::native::scene_tests::submit_native_scene(owner, window);
        }

        #[cfg(target_os = "linux")]
        pub fn capture_framebuffer(window: &mut NativeHeadWindow) -> ViewportCapture {
            crate::native::scene_tests::capture_framebuffer(window)
        }

        pub fn solid_pixels(capture: &ViewportCapture) -> usize {
            crate::native::scene_tests::solid_pixels(capture)
        }

        pub fn apply_application_appearance(
            owner: &mut dyn crate::HeadWork,
            window: &mut NativeHeadWindow,
        ) {
            crate::native::scene_tests::apply_application_appearance(owner, window);
        }

        pub fn assert_same_native_pixels(actual: &ViewportCapture, expected: &ViewportCapture) {
            crate::native::scene_tests::assert_same_native_pixels(actual, expected);
        }
    }
}
