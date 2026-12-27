// SPDX-License-Identifier: GPL-2.0-only
//! `NSApplication` lifecycle, native macOS menu bar, and Finder/Dock/Spotlight AppleEvents.
use crate::macos_input::is_supported_open_document;
use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate,
    NSApplicationTerminateReply, NSEventModifierFlags, NSMenu, NSMenuItem,
};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

static OPEN_DOCUMENTS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static MENU_COMMANDS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static TERMINATE_REQUESTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static APP_DELEGATE: RefCell<Option<Retained<OblikovatiAppDelegate>>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = ()]
    struct OblikovatiAppDelegate;

    unsafe impl NSObjectProtocol for OblikovatiAppDelegate {}

    unsafe impl NSApplicationDelegate for OblikovatiAppDelegate {
        #[unsafe(method(application:openURLs:))]
        fn application_open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            for url in urls {
                if let Some(path) = url.path().map(|p| PathBuf::from(p.to_string())) {
                    enqueue_open_document(path);
                }
            }
        }

        #[unsafe(method(application:openFiles:))]
        fn application_open_files(&self, _app: &NSApplication, filenames: &NSArray<NSString>) {
            for name in filenames {
                enqueue_open_document(PathBuf::from(name.to_string()));
            }
        }

        #[unsafe(method(applicationShouldTerminate:))]
        fn application_should_terminate(
            &self,
            _app: &NSApplication,
        ) -> NSApplicationTerminateReply {
            TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
            NSApplicationTerminateReply::TerminateCancel
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn application_should_terminate_after_last_window_closed(
            &self,
            _app: &NSApplication,
        ) -> bool {
            false
        }
    }

    impl OblikovatiAppDelegate {
        #[unsafe(method(oblikovatiCheckForUpdates:))]
        fn check_for_updates(&self, _sender: Option<&AnyObject>) {
            enqueue_menu_command("Help.CheckForUpdates");
        }

        #[unsafe(method(oblikovatiSaveDocument:))]
        fn save_document(&self, _sender: Option<&AnyObject>) {
            enqueue_menu_command("File.Save");
        }

        #[unsafe(method(oblikovatiUndo:))]
        fn undo_action(&self, _sender: Option<&AnyObject>) {
            enqueue_menu_command("Edit.Undo");
        }

        #[unsafe(method(oblikovatiRedo:))]
        fn redo_action(&self, _sender: Option<&AnyObject>) {
            enqueue_menu_command("Edit.Redo");
        }

        #[unsafe(method(oblikovatiQuit:))]
        fn quit_action(&self, _sender: Option<&AnyObject>) {
            TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
        }
    }
);

impl OblikovatiAppDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(());
        // SAFETY: `NSObject::init` is the designated initializer for our NSObject subclass.
        unsafe { msg_send![super(this), init] }
    }
}

/// Ensure `NSApplication`, its delegate, and the native macOS menu bar are initialized once.
pub(super) fn ensure_application(mtm: MainThreadMarker) -> Retained<NSApplication> {
    let app = NSApplication::sharedApplication(mtm);
    let needs_init = APP_DELEGATE.with(|slot| slot.borrow().is_none());
    if !needs_init {
        return app;
    }
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegate = OblikovatiAppDelegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    let main_menu = build_main_menu(mtm, &delegate);
    app.setMainMenu(Some(&main_menu));
    APP_DELEGATE.with(|slot| *slot.borrow_mut() = Some(delegate));
    app.finishLaunching();
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    app
}

/// Drain any document paths delivered via macOS `application:openURLs:` / `openFiles:` AppleEvents.
pub fn drain_macos_open_documents() -> Vec<PathBuf> {
    OPEN_DOCUMENTS
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

/// Drain canonical command IDs triggered from the native macOS menu bar (e.g. `Help.CheckForUpdates`).
pub fn drain_macos_menu_commands() -> Vec<String> {
    MENU_COMMANDS
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

/// Consume a pending macOS application termination request (`Cmd+Q` / Dock Quit).
pub fn take_macos_terminate_requested() -> bool {
    TERMINATE_REQUESTED.swap(false, Ordering::SeqCst)
}

fn enqueue_open_document(path: PathBuf) {
    if !is_supported_open_document(&path) {
        return;
    }
    if let Ok(mut queue) = OPEN_DOCUMENTS.lock() {
        queue.push(path);
    }
}

fn enqueue_menu_command(command_id: &str) {
    if let Ok(mut queue) = MENU_COMMANDS.lock() {
        queue.push(command_id.to_owned());
    }
}

fn build_main_menu(mtm: MainThreadMarker, delegate: &OblikovatiAppDelegate) -> Retained<NSMenu> {
    let menu_bar = NSMenu::new(mtm);
    let target: &AnyObject = delegate;
    add_submenu(mtm, &menu_bar, "Oblikovati", build_app_menu(mtm, target));
    add_submenu(mtm, &menu_bar, "File", build_file_menu(mtm, target));
    add_submenu(mtm, &menu_bar, "Edit", build_edit_menu(mtm, target));
    add_submenu(mtm, &menu_bar, "Window", build_window_menu(mtm));
    add_submenu(mtm, &menu_bar, "Help", build_help_menu(mtm, target));
    menu_bar
}

fn add_submenu(mtm: MainThreadMarker, bar: &NSMenu, title: &str, submenu: Retained<NSMenu>) {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setSubmenu(Some(&submenu));
    bar.addItem(&item);
}

fn build_app_menu(mtm: MainThreadMarker, target: &AnyObject) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Oblikovati"));
    let none = NSEventModifierFlags::empty();
    let updates = menu_item(
        mtm,
        "Check for Updates...",
        sel!(oblikovatiCheckForUpdates:),
        "",
        Some(target),
        none,
    );
    menu.addItem(&updates);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    append_app_lifecycle_items(&menu, mtm, target);
    menu
}

fn append_app_lifecycle_items(menu: &NSMenu, mtm: MainThreadMarker, target: &AnyObject) {
    let cmd = NSEventModifierFlags::Command;
    menu.addItem(&menu_item(
        mtm,
        "Hide Oblikovati",
        sel!(hide:),
        "h",
        None,
        cmd,
    ));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(
        mtm,
        "Quit Oblikovati",
        sel!(oblikovatiQuit:),
        "q",
        Some(target),
        cmd,
    ));
}

fn build_file_menu(mtm: MainThreadMarker, target: &AnyObject) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("File"));
    menu.addItem(&menu_item(
        mtm,
        "Save",
        sel!(oblikovatiSaveDocument:),
        "s",
        Some(target),
        NSEventModifierFlags::Command,
    ));
    menu.addItem(&menu_item(
        mtm,
        "Close Window",
        sel!(performClose:),
        "w",
        None,
        NSEventModifierFlags::Command,
    ));
    menu
}

fn build_edit_menu(mtm: MainThreadMarker, target: &AnyObject) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Edit"));
    menu.addItem(&menu_item(
        mtm,
        "Undo",
        sel!(oblikovatiUndo:),
        "z",
        Some(target),
        NSEventModifierFlags::Command,
    ));
    menu.addItem(&menu_item(
        mtm,
        "Redo",
        sel!(oblikovatiRedo:),
        "z",
        Some(target),
        NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
    ));
    menu
}

fn build_window_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Window"));
    menu.addItem(&menu_item(
        mtm,
        "Minimize",
        sel!(performMiniaturize:),
        "m",
        None,
        NSEventModifierFlags::Command,
    ));
    menu.addItem(&menu_item(
        mtm,
        "Zoom",
        sel!(performZoom:),
        "",
        None,
        NSEventModifierFlags::empty(),
    ));
    menu
}

fn build_help_menu(mtm: MainThreadMarker, target: &AnyObject) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Help"));
    menu.addItem(&menu_item(
        mtm,
        "Check for Updates...",
        sel!(oblikovatiCheckForUpdates:),
        "",
        Some(target),
        NSEventModifierFlags::empty(),
    ));
    menu
}

fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action: objc2::runtime::Sel,
    key: &str,
    target: Option<&AnyObject>,
    modifiers: NSEventModifierFlags,
) -> Retained<NSMenuItem> {
    let (title, key_eq) = (NSString::from_str(title), NSString::from_str(key));
    // SAFETY: `initWithTitle:action:keyEquivalent:` is the designated NSMenuItem initializer.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(mtm.alloc(), &title, Some(action), &key_eq)
    };
    configure_menu_item(&item, key, target, modifiers);
    item
}

fn configure_menu_item(
    item: &NSMenuItem,
    key: &str,
    target: Option<&AnyObject>,
    modifiers: NSEventModifierFlags,
) {
    if let Some(target) = target {
        // SAFETY: `target` is the retained `OblikovatiAppDelegate` living for the app lifetime.
        unsafe { item.setTarget(Some(target)) };
    }
    if !key.is_empty() {
        item.setKeyEquivalentModifierMask(modifiers);
    }
}
