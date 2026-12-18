//! Minimal native Cocoa chrome: one window, a slim toolbar (back / forward /
//! reload / address bar / spinner), menu-bar shortcuts, and the CEF container.

use cocoa::appkit::{
    NSApp, NSApplicationActivationPolicyRegular, NSBackingStoreBuffered, NSBezelStyle, NSMenu,
    NSMenuItem, NSViewHeightSizable, NSViewMaxYMargin, NSViewMinYMargin, NSViewWidthSizable,
    NSWindow, NSWindowStyleMask,
};
use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::{NSPoint, NSRect, NSSize, NSString};
use objc::runtime::{Object, Sel};
use objc::{class, msg_send, sel, sel_impl};
use std::sync::OnceLock;

use crate::cef;

pub const HOMEPAGE: &str = "https://lite.duckduckgo.com/lite/";

pub struct Ui {
    pub window: id,
    pub container: id,
    pub address_field: id,
    pub back_button: id,
    pub forward_button: id,
    pub reload_button: id,
    pub progress: id,
}

// All Ui handles are only ever touched on the main (UI) thread.
unsafe impl Send for Ui {}
unsafe impl Sync for Ui {}

pub static UI: OnceLock<Ui> = OnceLock::new();

fn ns(s: &str) -> id {
    unsafe { NSString::alloc(nil).init_str(s) }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

// ---------------------------------------------------------------------------
// URL normalization
// ---------------------------------------------------------------------------

pub fn normalize_url(input: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return HOMEPAGE.to_string();
    }
    if t.starts_with("https://")
        || t.starts_with("http://")
        || t.starts_with("about:")
        || t.starts_with("file://")
    {
        return t.to_string();
    }
    if looks_like_url(t) {
        format!("https://{}", t)
    } else {
        format!(
            "https://lite.duckduckgo.com/lite/?q={}",
            url_encode(t)
        )
    }
}

fn looks_like_url(s: &str) -> bool {
    if s.contains(char::is_whitespace) {
        return false;
    }
    let host = s.split('/').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    match host.rsplit('.').next() {
        Some(tld) => host.contains('.') && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()),
        None => false,
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Navigation helpers (call into CEF)
// ---------------------------------------------------------------------------

pub fn navigate(url: &str) {
    if let Some(b) = *crate::BROWSER.lock().unwrap() {
        unsafe { (*b.0).load_url(url) }
    }
}

pub fn go_back() {
    if let Some(b) = *crate::BROWSER.lock().unwrap() {
        unsafe { (*b.0).go_back() }
    }
}

pub fn go_forward() {
    if let Some(b) = *crate::BROWSER.lock().unwrap() {
        unsafe { (*b.0).go_forward() }
    }
}

pub fn reload() {
    if let Some(b) = *crate::BROWSER.lock().unwrap() {
        unsafe { (*b.0).reload() }
    }
}

// ---------------------------------------------------------------------------
// UI updates driven by CEF callbacks (all on the main thread)
// ---------------------------------------------------------------------------

pub fn set_address(text: &str) {
    if let Some(ui) = UI.get() {
        unsafe {
            let s = ns(text);
            let _: () = msg_send![ui.address_field, setStringValue: s];
        }
    }
}

pub fn set_title(text: &str) {
    if let Some(ui) = UI.get() {
        unsafe {
            let s = ns(if text.is_empty() { "Paon" } else { text });
            let _: () = msg_send![ui.window, setTitle: s];
        }
    }
}

pub fn set_loading(loading: bool, can_back: bool, can_fwd: bool) {
    if let Some(ui) = UI.get() {
        unsafe {
            if loading {
                let _: () = msg_send![ui.progress, startAnimation: nil];
            } else {
                let _: () = msg_send![ui.progress, stopAnimation: nil];
            }
            let _: () = msg_send![ui.back_button, setEnabled: if can_back { YES } else { NO }];
            let _: () = msg_send![ui.forward_button, setEnabled: if can_fwd { YES } else { NO }];
        }
    }
}

// ---------------------------------------------------------------------------
// Action handlers (Objective-C target methods on a runtime-declared class)
// ---------------------------------------------------------------------------

macro_rules! ffi_guard {
    ($body:expr) => {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $body)).ok();
    };
}

extern "C" fn on_back(_this: &Object, _sel: Sel) {
    ffi_guard!(go_back());
}
extern "C" fn on_forward(_this: &Object, _sel: Sel) {
    ffi_guard!(go_forward());
}
extern "C" fn on_reload(_this: &Object, _sel: Sel) {
    ffi_guard!(reload());
}
extern "C" fn on_focus_address(_this: &Object, _sel: Sel) {
    ffi_guard!(if let Some(ui) = UI.get() {
        unsafe {
            let _: () = msg_send![ui.window, makeFirstResponder: ui.address_field];
            let _: () = msg_send![ui.address_field, selectText: nil];
        }
    });
}
extern "C" fn on_address(_this: &Object, _sel: Sel, field: id) {
    ffi_guard!(unsafe {
        let s: id = msg_send![field, stringValue];
        let c: *const std::os::raw::c_char = msg_send![s, UTF8String];
        let text = std::ffi::CStr::from_ptr(c).to_string_lossy().into_owned();
        navigate(&normalize_url(&text));
    });
}
extern "C" fn on_tick(_this: &Object, _sel: Sel) {
    ffi_guard!(unsafe { cef::cef_do_message_loop_work() });
}

fn register_controller_class() -> id {
    use objc::declare::ClassDecl;
    let superclass = class!(NSObject);
    let mut decl = ClassDecl::new("PaonController", superclass).expect("class decl");
    unsafe {
        decl.add_method(sel!(onBack:), on_back as extern "C" fn(&Object, Sel));
        decl.add_method(sel!(onForward:), on_forward as extern "C" fn(&Object, Sel));
        decl.add_method(sel!(onReload:), on_reload as extern "C" fn(&Object, Sel));
        decl.add_method(
            sel!(onFocusAddress:),
            on_focus_address as extern "C" fn(&Object, Sel),
        );
        decl.add_method(sel!(onAddress:), on_address as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(onTick:), on_tick as extern "C" fn(&Object, Sel));
    }
    let cls = decl.register();
    unsafe { msg_send![cls, new] }
}

// ---------------------------------------------------------------------------
// Menu bar
// ---------------------------------------------------------------------------

unsafe fn add_item(menu: id, title: &str, action: Sel, key: &str, target: id) -> id {
    let item: id = NSMenuItem::new(nil);
    let _: () = msg_send![item, setTitle: ns(title)];
    let _: () = msg_send![item, setAction: action];
    let _: () = msg_send![item, setKeyEquivalent: ns(key)];
    if !target.is_null() {
        let _: () = msg_send![item, setTarget: target];
    }
    let _: () = msg_send![menu, addItem: item];
    item
}

unsafe fn build_menus(controller: id) {
    let app = NSApp();
    let menubar: id = NSMenu::new(nil);
    let _: () = msg_send![app, setMainMenu: menubar];

    // App menu (Quit)
    let app_item: id = NSMenuItem::new(nil);
    let _: () = msg_send![menubar, addItem: app_item];
    let app_menu: id = NSMenu::new(nil);
    let _: () = msg_send![app_item, setSubmenu: app_menu];
    add_item(app_menu, "Quit Paon", sel!(terminate:), "q", nil);

    // Edit menu (gives the address bar working Cmd+C/V/X/A)
    let edit_item: id = NSMenuItem::new(nil);
    let _: () = msg_send![menubar, addItem: edit_item];
    let edit_menu: id = NSMenu::new(nil);
    let _: () = msg_send![edit_item, setSubmenu: edit_menu];
    add_item(edit_menu, "Undo", sel!(undo:), "z", nil);
    add_item(edit_menu, "Redo", sel!(redo:), "Z", nil);
    let sep: id = NSMenuItem::separatorItem(nil);
    let _: () = msg_send![edit_menu, addItem: sep];
    add_item(edit_menu, "Cut", sel!(cut:), "x", nil);
    add_item(edit_menu, "Copy", sel!(copy:), "c", nil);
    add_item(edit_menu, "Paste", sel!(paste:), "v", nil);
    add_item(edit_menu, "Select All", sel!(selectAll:), "a", nil);

    // Page menu (navigation shortcuts; Cmd is the default modifier mask)
    let page_item: id = NSMenuItem::new(nil);
    let _: () = msg_send![menubar, addItem: page_item];
    let page_menu: id = NSMenu::new(nil);
    let _: () = msg_send![page_item, setSubmenu: page_menu];
    add_item(page_menu, "Back", sel!(onBack:), "\u{F702}", controller); // Cmd+Left
    add_item(page_menu, "Forward", sel!(onForward:), "\u{F703}", controller); // Cmd+Right
    add_item(page_menu, "Reload", sel!(onReload:), "r", controller);
    add_item(page_menu, "Focus Address Bar", sel!(onFocusAddress:), "l", controller);
}

// ---------------------------------------------------------------------------
// Window & toolbar
// ---------------------------------------------------------------------------

pub fn build_ui() -> Ui {
    unsafe {
        let app = NSApp();
        let _: () = msg_send![app, setActivationPolicy: NSApplicationActivationPolicyRegular];

        let controller = register_controller_class();
        build_menus(controller);

        let mask = NSWindowStyleMask::NSTitledWindowMask
            | NSWindowStyleMask::NSClosableWindowMask
            | NSWindowStyleMask::NSMiniaturizableWindowMask
            | NSWindowStyleMask::NSResizableWindowMask;
        let window: id = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
            rect(100.0, 100.0, 1100.0, 720.0),
            mask,
            NSBackingStoreBuffered,
            NO,
        );
        let _: () = msg_send![window, setTitle: ns("Paon")];
        let _: () = msg_send![window, setMinSize: NSSize::new(480.0, 320.0)];
        let _: () = msg_send![window, center];

        let content: id = msg_send![window, contentView];
        let _: () = msg_send![content, setWantsLayer: YES];

        // Toolbar strip
        let bar: id = msg_send![class!(NSView), alloc];
        let bar: id = msg_send![bar, initWithFrame: rect(0.0, 684.0, 1100.0, 36.0)];
        let _: () = msg_send![bar, setAutoresizingMask: NSViewWidthSizable | NSViewMinYMargin];
        let _: () = msg_send![content, addSubview: bar];

        let mk_button = |title: &str, action: Sel, x: f64| -> id {
            let b: id = msg_send![class!(NSButton), alloc];
            let b: id = msg_send![b, initWithFrame: rect(x, 5.0, 34.0, 26.0)];
            let _: () = msg_send![b, setTitle: ns(title)];
            let _: () = msg_send![b, setBezelStyle: NSBezelStyle::NSRoundedBezelStyle];
            let _: () = msg_send![b, setTarget: controller];
            let _: () = msg_send![b, setAction: action];
            let _: () = msg_send![bar, addSubview: b];
            b
        };
        let back_button = mk_button("‹", sel!(onBack:), 8.0);
        let forward_button = mk_button("›", sel!(onForward:), 46.0);
        let reload_button = mk_button("⟳", sel!(onReload:), 84.0);

        // Address bar
        let address_field: id = msg_send![class!(NSTextField), alloc];
        let address_field: id = msg_send![address_field, initWithFrame: rect(126.0, 5.0, 900.0, 26.0)];
        let _: () = msg_send![address_field, setBezeled: YES];
        let _: () = msg_send![address_field, setDrawsBackground: YES];
        let _: () = msg_send![address_field, setEditable: YES];
        let _: () = msg_send![address_field, setSelectable: YES];
        let _: () = msg_send![address_field, setTarget: controller];
        let _: () = msg_send![address_field, setAction: sel!(onAddress:)];
        let _: () = msg_send![address_field, setAutoresizingMask: NSViewWidthSizable];
        let _: () = msg_send![address_field, setStringValue: ns(HOMEPAGE)];
        let _: () = msg_send![bar, addSubview: address_field];

        // Loading spinner
        let progress: id = msg_send![class!(NSProgressIndicator), alloc];
        let progress: id = msg_send![progress, initWithFrame: rect(1038.0, 8.0, 20.0, 20.0)];
        let _: () = msg_send![progress, setStyle: 1u64]; // NSProgressIndicatorStyleSpinning
        let _: () = msg_send![progress, setDisplayedWhenStopped: NO];
        let _: () = msg_send![progress, setAutoresizingMask: NSViewMinYMargin | NSViewMaxYMargin];
        let _: () = msg_send![bar, addSubview: progress];

        // CEF container fills the rest of the window
        let container: id = msg_send![class!(NSView), alloc];
        let container: id = msg_send![container, initWithFrame: rect(0.0, 0.0, 1100.0, 684.0)];
        let _: () = msg_send![container, setAutoresizingMask: NSViewWidthSizable | NSViewHeightSizable];
        let _: () = msg_send![content, addSubview: container];

        let _: () = msg_send![window, makeKeyAndOrderFront: nil];
        let _: () = msg_send![app, activateIgnoringOtherApps: YES];

        Ui {
            window,
            container,
            address_field,
            back_button,
            forward_button,
            reload_button,
            progress,
        }
    }
}

pub fn install_message_loop_timer() {
    unsafe {
        let controller: id = {
            let cls = class!(PaonController);
            msg_send![cls, new]
        };
        let _: id = msg_send![class!(NSTimer), scheduledTimerWithTimeInterval: 0.01f64
            target: controller
            selector: sel!(onTick:)
            userInfo: nil
            repeats: YES];
    }
}
