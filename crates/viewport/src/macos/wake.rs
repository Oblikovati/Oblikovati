// SPDX-License-Identifier: GPL-2.0-only
//! Worker wakeup signal integrated with the macOS AppKit main run loop.
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// Sentinel subtype distinguishing our synthetic wakeup `NSEvent` from real AppKit events.
const WAKE_EVENT_SUBTYPE: i16 = 0x4F42;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportReady {
    pub native_events: bool,
    pub worker_wake: bool,
}

/// A coalesced, nonblocking signal owned independently of the macOS window.
#[derive(Clone)]
pub struct ViewportWake(Arc<AtomicBool>);

impl ViewportWake {
    /// Create an initially empty worker signal with `ViewportWake::new()?`.
    pub fn new() -> Result<Self, String> {
        Ok(Self(Arc::new(AtomicBool::new(false))))
    }

    /// Wake the owner main thread with `wake.wake()?`.
    pub fn wake(&self) -> Result<(), String> {
        if self.0.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        DispatchQueue::main().exec_async(|| {
            // SAFETY: Blocks submitted to the main dispatch queue execute on the main thread.
            let mtm = unsafe { MainThreadMarker::new_unchecked() };
            post_wakeup_event(mtm);
        });
        Ok(())
    }

    pub(crate) fn consume(&self) -> Result<bool, String> {
        Ok(self.0.swap(false, Ordering::SeqCst))
    }

    pub(crate) fn wait(&self, timeout: Option<Duration>) -> Result<ViewportReady, String> {
        if self.consume()? {
            return Ok(ViewportReady {
                native_events: false,
                worker_wake: true,
            });
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return Err("viewport event wait: expected main thread on macOS".into());
        };
        wait_appkit_event(mtm, &self.0, timeout)
    }
}

fn post_wakeup_event(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
        NSEventType::ApplicationDefined,
        NSPoint::new(0.0, 0.0),
        NSEventModifierFlags::empty(),
        0.0,
        0,
        None,
        WAKE_EVENT_SUBTYPE,
        0,
        0,
    );
    if let Some(event) = event {
        app.postEvent_atStart(&event, false);
    }
}

fn wait_appkit_event(
    mtm: MainThreadMarker,
    signaled: &AtomicBool,
    timeout: Option<Duration>,
) -> Result<ViewportReady, String> {
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: NSDefaultRunLoopMode is an immutable AppKit constant string.
    let mode = unsafe { NSDefaultRunLoopMode };
    let event = peek_appkit_event(&app, mode, timeout);
    let worker_wake = signaled.swap(false, Ordering::SeqCst);
    let Some(event) = event else {
        return Ok(ViewportReady {
            native_events: false,
            worker_wake,
        });
    };
    let is_wake = consume_wake_sentinel(&app, mode, &event);
    Ok(ViewportReady {
        native_events: !is_wake,
        worker_wake: worker_wake || is_wake,
    })
}

fn peek_appkit_event(
    app: &NSApplication,
    mode: &objc2_foundation::NSRunLoopMode,
    timeout: Option<Duration>,
) -> Option<objc2::rc::Retained<NSEvent>> {
    let until = timeout.map_or_else(NSDate::distantFuture, |d| {
        NSDate::dateWithTimeIntervalSinceNow(d.as_secs_f64())
    });
    app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), mode, false)
}

fn consume_wake_sentinel(
    app: &NSApplication,
    mode: &objc2_foundation::NSRunLoopMode,
    event: &NSEvent,
) -> bool {
    let is_wake = event.r#type() == NSEventType::ApplicationDefined
        && event.subtype().0 == WAKE_EVENT_SUBTYPE;
    if is_wake {
        let _ = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::ApplicationDefined,
            Some(&NSDate::distantPast()),
            mode,
            true,
        );
    }
    is_wake
}
