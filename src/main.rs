//! Paon - a very simple, lightweight, fast web browser.
//! Native Cocoa chrome + embedded Chromium 86 (CEF branch 4183), the last
//! Chromium that runs on macOS 10.13 High Sierra.

mod cef;
mod ui;

#[cfg(target_os = "macos")]
use cocoa::base::nil;
#[cfg(target_os = "macos")]
use cocoa::foundation::NSAutoreleasePool;
use std::sync::Mutex;

use cef::{
    cef_browser_host_create_browser_sync, cef_initialize, cef_shutdown, CefApp, CefBaseRefCounted,
    CefBrowser, CefBrowserSettings, CefClient, CefDisplayHandler, CefLoadHandler, CefLifeSpanHandler,
    CefMainArgs, CefSettings, CefString, CefWindowInfo,
};

/// The single CEF browser instance (main thread only).
#[derive(Copy, Clone)]
pub struct BrowserPtr(pub *mut CefBrowser);
unsafe impl Send for BrowserPtr {}
unsafe impl Sync for BrowserPtr {}

pub static BROWSER: Mutex<Option<BrowserPtr>> = Mutex::new(None);

// ---------------------------------------------------------------------------
// Navigation helpers shared by all platform UIs
// ---------------------------------------------------------------------------

pub fn navigate(url: &str) {
    if let Some(b) = *BROWSER.lock().unwrap() {
        unsafe { (*b.0).load_url(url) }
    }
}

pub fn go_back() {
    if let Some(b) = *BROWSER.lock().unwrap() {
        unsafe { (*b.0).go_back() }
    }
}

pub fn go_forward() {
    if let Some(b) = *BROWSER.lock().unwrap() {
        unsafe { (*b.0).go_forward() }
    }
}

pub fn reload() {
    if let Some(b) = *BROWSER.lock().unwrap() {
        unsafe { (*b.0).reload() }
    }
}

// ---------------------------------------------------------------------------
// CEF client handlers
// ---------------------------------------------------------------------------

macro_rules! ffi_guard {
    ($body:expr) => {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $body)).ok();
    };
}

unsafe extern "C" fn on_address_change(
    _self: *mut CefDisplayHandler,
    _browser: *mut CefBrowser,
    _frame: *mut cef::CefFrame,
    url: *const CefString,
) {
    ffi_guard!(if let Some(u) = url.as_ref() {
        ui::set_address(&u.to_rust_string());
    });
}

unsafe extern "C" fn on_title_change(
    _self: *mut CefDisplayHandler,
    _browser: *mut CefBrowser,
    title: *const CefString,
) {
    ffi_guard!(if let Some(t) = title.as_ref() {
        ui::set_title(&t.to_rust_string());
    });
}

unsafe extern "C" fn on_loading_state_change(
    _self: *mut CefLoadHandler,
    browser: *mut CefBrowser,
    is_loading: std::os::raw::c_int,
    can_go_back: std::os::raw::c_int,
    can_go_forward: std::os::raw::c_int,
) {
    ffi_guard!(ui::set_loading(
        is_loading != 0,
        can_go_back != 0,
        can_go_forward != 0
    ));
    let _ = browser;
}

unsafe extern "C" fn on_before_close(_self: *mut CefLifeSpanHandler, _browser: *mut CefBrowser) {
    ffi_guard!(*BROWSER.lock().unwrap() = None);
}

unsafe extern "C" fn get_display_handler(_self: *mut CefClient) -> *mut CefDisplayHandler {
    DISPLAY_HANDLER.with(|h| *h.get().unwrap())
}
unsafe extern "C" fn get_load_handler(_self: *mut CefClient) -> *mut CefLoadHandler {
    LOAD_HANDLER.with(|h| *h.get().unwrap())
}
unsafe extern "C" fn get_life_span_handler(_self: *mut CefClient) -> *mut CefLifeSpanHandler {
    LIFE_SPAN_HANDLER.with(|h| *h.get().unwrap())
}

thread_local! {
    static DISPLAY_HANDLER: std::cell::OnceCell<*mut CefDisplayHandler> = std::cell::OnceCell::new();
    static LOAD_HANDLER: std::cell::OnceCell<*mut CefLoadHandler> = std::cell::OnceCell::new();
    static LIFE_SPAN_HANDLER: std::cell::OnceCell<*mut CefLifeSpanHandler> = std::cell::OnceCell::new();
}

fn make_display_handler() -> *mut CefDisplayHandler {
    let h = Box::new(CefDisplayHandler {
        base: CefBaseRefCounted {
            size: std::mem::size_of::<CefDisplayHandler>(),
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        },
        on_address_change: Some(on_address_change),
        on_title_change: Some(on_title_change),
        on_favicon_urlchange: None,
        on_fullscreen_mode_change: None,
        on_tooltip: None,
        on_status_message: None,
        on_console_message: None,
        on_auto_resize: None,
        on_loading_progress_change: None,
    });
    Box::leak(h)
}

fn make_load_handler() -> *mut CefLoadHandler {
    let h = Box::new(CefLoadHandler {
        base: CefBaseRefCounted {
            size: std::mem::size_of::<CefLoadHandler>(),
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        },
        on_loading_state_change: Some(on_loading_state_change),
        on_load_start: None,
        on_load_end: None,
        on_load_error: None,
    });
    Box::leak(h)
}

fn make_life_span_handler() -> *mut CefLifeSpanHandler {
    let h = Box::new(CefLifeSpanHandler {
        base: CefBaseRefCounted {
            size: std::mem::size_of::<CefLifeSpanHandler>(),
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        },
        on_before_popup: None,
        on_after_created: None,
        do_close: None,
        on_before_close: Some(on_before_close),
    });
    Box::leak(h)
}

fn make_client() -> *mut CefClient {
    DISPLAY_HANDLER.with(|h| h.set(make_display_handler()).ok());
    LOAD_HANDLER.with(|h| h.set(make_load_handler()).ok());
    LIFE_SPAN_HANDLER.with(|h| h.set(make_life_span_handler()).ok());
    let c = Box::new(CefClient {
        base: CefBaseRefCounted {
            size: std::mem::size_of::<CefClient>(),
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        },
        get_audio_handler: None,
        get_context_menu_handler: None,
        get_dialog_handler: None,
        get_display_handler: Some(get_display_handler),
        get_download_handler: None,
        get_drag_handler: None,
        get_find_handler: None,
        get_focus_handler: None,
        get_jsdialog_handler: None,
        get_keyboard_handler: None,
        get_life_span_handler: Some(get_life_span_handler),
        get_load_handler: Some(get_load_handler),
        get_render_handler: None,
        get_request_handler: None,
        on_process_message_received: None,
    });
    Box::leak(c)
}

// ---------------------------------------------------------------------------
// CEF lifecycle
// ---------------------------------------------------------------------------

fn cache_dir() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    format!("{}/Library/Caches/com.sahaza.paon", home)
}

#[cfg(target_os = "macos")]
unsafe fn init_cef() {
    let argv0 = b"paon\0";
    let mut arg0 = argv0.as_ptr() as *mut std::os::raw::c_char;
    let args = CefMainArgs {
        argc: 1,
        argv: &mut arg0,
    };
    init_cef_with(args)
}

#[cfg(target_os = "windows")]
unsafe fn init_cef() {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    let hinst = GetModuleHandleW(None).unwrap();
    let args = CefMainArgs {
        instance: hinst.0 as *mut std::os::raw::c_void,
    };
    init_cef_with(args)
}

unsafe fn init_cef_with(args: CefMainArgs) {
    let mut settings = CefSettings::new();
    let cache = CefString::from_utf8(&cache_dir());
    settings.cache_path = cache;
    settings.root_cache_path = cache;
    let app = Box::leak(Box::new(CefApp {
        base: CefBaseRefCounted {
            size: std::mem::size_of::<CefApp>(),
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        },
        on_before_command_line_processing: None,
        on_register_custom_schemes: None,
        get_resource_bundle_handler: None,
        get_browser_process_handler: None,
        get_render_process_handler: None,
    }));
    let rc = cef_initialize(&args as *const _, &settings as *const _, app, std::ptr::null_mut());
    if rc != 1 {
        panic!("cef_initialize failed ({})", rc);
    }
}

unsafe fn create_browser(parent_view: cef::CefWindowHandle, url: &str) -> *mut CefBrowser {
    let window_info = CefWindowInfo::windowed(parent_view);
    let client = make_client();
    let url = CefString::from_utf8(url);
    let browser_settings = CefBrowserSettings::new();
    let browser = cef_browser_host_create_browser_sync(
        &window_info,
        client,
        &url,
        &browser_settings,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
    );
    if browser.is_null() {
        panic!("failed to create CEF browser");
    }
    browser
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

/// First command-line argument (file path or URL), else the homepage.
/// Used for .html file associations and http/https protocol handlers.
fn initial_url() -> String {
    if let Some(arg) = std::env::args().nth(1) {
        if arg.starts_with('-') {
            return ui::HOMEPAGE.to_string();
        }
        let path = std::path::Path::new(&arg);
        if path.exists() {
            let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
            return format!(
                "file:///{}",
                abs.to_string_lossy().replace('\\', "/").trim_start_matches('/')
            );
        }
        return ui::normalize_url(&arg);
    }
    ui::HOMEPAGE.to_string()
}

fn main() {
    unsafe {
        #[cfg(target_os = "macos")]
        let _pool = NSAutoreleasePool::new(nil);

        let ui_obj = ui::build_ui();
        ui::UI.set(ui_obj).ok();

        init_cef();
        let parent = ui::UI.get().unwrap().cef_parent();
        let browser = create_browser(parent, &initial_url());
        *BROWSER.lock().unwrap() = Some(BrowserPtr(browser));

        ui::run();

        cef_shutdown();
    }
}
