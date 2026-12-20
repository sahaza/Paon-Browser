//! Minimal Rust FFI bindings for the CEF (Chromium Embedded Framework) C API,
//! matching branch 4183 (Chromium 86) headers byte-for-byte. Chromium 86 is the
//! last Chromium/CEF release that runs on macOS 10.13 High Sierra.
//!
//! Only the structs/functions Paon actually uses are declared. All handler
//! structs carry their `size` field; CEF treats fields beyond `size` as default,
//! so trailing fields of newer CEF versions are irrelevant here.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::os::raw::{c_char, c_int, c_void};

pub type CefWindowHandle = *mut c_void;

// ---------------------------------------------------------------------------
// cef_string_t (cef_string_utf16_t)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CefString {
    pub length: usize,
    pub str: *mut u16,
    pub dtor: Option<unsafe extern "C" fn(*mut u16)>,
}

impl CefString {
    pub const fn empty() -> CefString {
        CefString {
            length: 0,
            str: std::ptr::null_mut(),
            dtor: None,
        }
    }

    /// Builds a cef_string_t from a Rust string. The UTF-16 buffer is leaked
    /// (tiny, bounded by URL length); CEF copies the contents during the call,
    /// and `dtor = None` means CEF will not try to free it.
    pub fn from_utf8(s: &str) -> CefString {
        let v: Vec<u16> = s.encode_utf16().collect();
        let len = v.len();
        let ptr = Box::leak(v.into_boxed_slice()).as_mut_ptr();
        CefString {
            length: len,
            str: ptr,
            dtor: None,
        }
    }

    /// # Safety: `self.str` must point to `self.length` valid UTF-16 code units.
    pub unsafe fn to_rust_string(&self) -> String {
        if self.str.is_null() || self.length == 0 {
            return String::new();
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(self.str, self.length))
    }
}

// ---------------------------------------------------------------------------
// Base struct
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CefBaseRefCounted {
    pub size: usize,
    pub add_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted)>,
    pub release: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
    pub has_one_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
    pub has_at_least_one_ref: Option<unsafe extern "C" fn(*mut CefBaseRefCounted) -> c_int>,
}

impl CefBaseRefCounted {
    pub const fn zeroed() -> CefBaseRefCounted {
        CefBaseRefCounted {
            size: 0,
            add_ref: None,
            release: None,
            has_one_ref: None,
            has_at_least_one_ref: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Opaque types
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CefBrowserHost {
    _private: [u8; 0],
}
#[repr(C)]
pub struct CefCommandLine {
    _private: [u8; 0],
}
#[repr(C)]
pub struct CefSchemeRegistrar {
    _private: [u8; 0],
}

// ---------------------------------------------------------------------------
// cef_main_args_t (macOS), cef_window_info_t (macOS), settings
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
#[repr(C)]
pub struct CefMainArgs {
    pub argc: c_int,
    pub argv: *mut *mut c_char,
}

#[cfg(target_os = "windows")]
#[repr(C)]
pub struct CefMainArgs {
    pub instance: *mut c_void, // HINSTANCE
}

#[repr(C)]
pub struct CefSettings {
    pub size: usize,
    pub no_sandbox: c_int,
    pub browser_subprocess_path: CefString,
    pub framework_dir_path: CefString,
    pub main_bundle_path: CefString,
    pub chrome_runtime: c_int,
    pub multi_threaded_message_loop: c_int,
    pub external_message_pump: c_int,
    pub windowless_rendering_enabled: c_int,
    pub command_line_args_disabled: c_int,
    pub cache_path: CefString,
    pub root_cache_path: CefString,
    pub user_data_path: CefString,
    pub persist_session_cookies: c_int,
    pub persist_user_preferences: c_int,
    pub user_agent: CefString,
    pub product_version: CefString,
    pub locale: CefString,
    pub log_file: CefString,
    pub log_severity: c_int,
    pub javascript_flags: CefString,
    pub resources_dir_path: CefString,
    pub locales_dir_path: CefString,
    pub pack_loading_disabled: c_int,
    pub remote_debugging_port: c_int,
    pub uncaught_exception_stack_size: c_int,
    pub ignore_certificate_errors: c_int,
    pub background_color: u32,
    pub accept_language_list: CefString,
    pub application_client_id_for_file_scanning: CefString,
}

impl CefSettings {
    pub fn new() -> CefSettings {
        CefSettings {
            size: std::mem::size_of::<CefSettings>(),
            no_sandbox: 1, // see README: sandbox helpers are skipped for 10.13 simplicity
            browser_subprocess_path: CefString::empty(),
            framework_dir_path: CefString::empty(),
            main_bundle_path: CefString::empty(),
            chrome_runtime: 0,
            multi_threaded_message_loop: 0, // we pump cef_do_message_loop_work() ourselves
            external_message_pump: 0,
            windowless_rendering_enabled: 0, // windowed (on-screen) rendering
            command_line_args_disabled: 0,
            cache_path: CefString::empty(),
            root_cache_path: CefString::empty(),
            user_data_path: CefString::empty(),
            persist_session_cookies: 0,
            persist_user_preferences: 0,
            user_agent: CefString::empty(),
            product_version: CefString::empty(),
            locale: CefString::empty(),
            log_file: CefString::empty(),
            log_severity: 0, // LOG_SEVERITY_DEFAULT
            javascript_flags: CefString::empty(),
            resources_dir_path: CefString::empty(),
            locales_dir_path: CefString::empty(),
            pack_loading_disabled: 0,
            remote_debugging_port: 0,
            uncaught_exception_stack_size: 0,
            ignore_certificate_errors: 0, // keep TLS 1.3 + modern certificate validation strict
            background_color: 0xFFFFFFFF,
            accept_language_list: CefString::empty(),
            application_client_id_for_file_scanning: CefString::empty(),
        }
    }
}

#[cfg(target_os = "macos")]
#[repr(C)]
pub struct CefWindowInfo {
    pub window_name: CefString,
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub hidden: c_int,
    pub parent_view: CefWindowHandle, // NSView*
    pub windowless_rendering_enabled: c_int,
    pub shared_texture_enabled: c_int,
    pub external_begin_frame_enabled: c_int,
    pub view: CefWindowHandle, // NSView*
}

#[cfg(target_os = "macos")]
impl CefWindowInfo {
    pub fn windowed(parent_view: CefWindowHandle) -> CefWindowInfo {
        CefWindowInfo {
            window_name: CefString::empty(),
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            hidden: 0,
            parent_view,
            windowless_rendering_enabled: 0,
            shared_texture_enabled: 0,
            external_begin_frame_enabled: 0,
            view: std::ptr::null_mut(),
        }
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
pub struct CefWindowInfo {
    pub ex_style: u32, // DWORD
    pub window_name: CefString,
    pub style: u32, // DWORD
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub parent_window: CefWindowHandle, // HWND
    pub menu: *mut c_void,              // HMENU
    pub windowless_rendering_enabled: c_int,
    pub shared_texture_enabled: c_int,
    pub external_begin_frame_enabled: c_int,
    pub window: CefWindowHandle, // HWND
}

#[cfg(target_os = "windows")]
impl CefWindowInfo {
    pub fn windowed(parent_window: CefWindowHandle) -> CefWindowInfo {
        CefWindowInfo {
            ex_style: 0,
            window_name: CefString::empty(),
            style: 0x10000000 | 0x00C00000 | 0x00080000 | 0x00040000, // WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS|WS_CLIPCHILDREN
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            parent_window,
            menu: std::ptr::null_mut(),
            windowless_rendering_enabled: 0,
            shared_texture_enabled: 0,
            external_begin_frame_enabled: 0,
            window: std::ptr::null_mut(),
        }
    }
}

#[repr(C)]
pub struct CefBrowserSettings {
    pub size: usize,
    pub windowless_frame_rate: c_int,
    pub standard_font_family: CefString,
    pub fixed_font_family: CefString,
    pub serif_font_family: CefString,
    pub sans_serif_font_family: CefString,
    pub cursive_font_family: CefString,
    pub fantasy_font_family: CefString,
    pub default_font_size: c_int,
    pub default_fixed_font_size: c_int,
    pub minimum_font_size: c_int,
    pub minimum_logical_font_size: c_int,
    pub default_encoding: CefString,
    pub remote_fonts: c_int,
    pub javascript: c_int,
    pub javascript_close_windows: c_int,
    pub javascript_access_clipboard: c_int,
    pub javascript_dom_paste: c_int,
    pub plugins: c_int,
    pub universal_access_from_file_urls: c_int,
    pub file_access_from_file_urls: c_int,
    pub web_security: c_int,
    pub image_loading: c_int,
    pub image_shrink_standalone_to_fit: c_int,
    pub text_area_resize: c_int,
    pub tab_to_links: c_int,
    pub local_storage: c_int,
    pub databases: c_int,
    pub application_cache: c_int,
    pub webgl: c_int,
    pub background_color: u32,
    pub accept_language_list: CefString,
}

impl CefBrowserSettings {
    pub fn new() -> CefBrowserSettings {
        // All cef_state_t fields default to STATE_DEFAULT (0), which keeps
        // JavaScript, WebGL, local storage etc. enabled with engine defaults.
        CefBrowserSettings {
            size: std::mem::size_of::<CefBrowserSettings>(),
            windowless_frame_rate: 0,
            standard_font_family: CefString::empty(),
            fixed_font_family: CefString::empty(),
            serif_font_family: CefString::empty(),
            sans_serif_font_family: CefString::empty(),
            cursive_font_family: CefString::empty(),
            fantasy_font_family: CefString::empty(),
            default_font_size: 0,
            default_fixed_font_size: 0,
            minimum_font_size: 0,
            minimum_logical_font_size: 0,
            default_encoding: CefString::empty(),
            remote_fonts: 0,
            javascript: 0,
            javascript_close_windows: 0,
            javascript_access_clipboard: 0,
            javascript_dom_paste: 0,
            plugins: 0,
            universal_access_from_file_urls: 0,
            file_access_from_file_urls: 0,
            web_security: 0,
            image_loading: 0,
            image_shrink_standalone_to_fit: 0,
            text_area_resize: 0,
            tab_to_links: 0,
            local_storage: 0,
            databases: 0,
            application_cache: 0,
            webgl: 0,
            background_color: 0xFFFFFFFF,
            accept_language_list: CefString::empty(),
        }
    }
}

// ---------------------------------------------------------------------------
// Handler structs (vtable prefixes exactly as in CEF 4183 capi headers)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CefDisplayHandler {
    pub base: CefBaseRefCounted,
    pub on_address_change:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *mut CefFrame, *const CefString)>,
    pub on_title_change:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *const CefString)>,
    pub on_favicon_urlchange:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *mut c_void)>,
    pub on_fullscreen_mode_change:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, c_int)>,
    pub on_tooltip:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *mut CefString) -> c_int>,
    pub on_status_message:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *const CefString)>,
    pub on_console_message: Option<
        unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *const CefString, c_int, *const CefString) -> c_int,
    >,
    pub on_auto_resize:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, *mut c_void) -> c_int>,
    pub on_loading_progress_change:
        Option<unsafe extern "C" fn(*mut CefDisplayHandler, *mut CefBrowser, f64)>,
}

#[repr(C)]
pub struct CefLoadHandler {
    pub base: CefBaseRefCounted,
    pub on_loading_state_change:
        Option<unsafe extern "C" fn(*mut CefLoadHandler, *mut CefBrowser, c_int, c_int, c_int)>,
    pub on_load_start:
        Option<unsafe extern "C" fn(*mut CefLoadHandler, *mut CefBrowser, *mut CefFrame, c_int)>,
    pub on_load_end:
        Option<unsafe extern "C" fn(*mut CefLoadHandler, *mut CefBrowser, *mut CefFrame, c_int, c_int)>,
    pub on_load_error: Option<
        unsafe extern "C" fn(*mut CefLoadHandler, *mut CefBrowser, *mut CefFrame, c_int, *const CefString, *const CefString) -> c_int,
    >,
}

#[repr(C)]
pub struct CefLifeSpanHandler {
    pub base: CefBaseRefCounted,
    pub on_before_popup: Option<
        unsafe extern "C" fn(*mut CefLifeSpanHandler, *mut CefBrowser, *mut CefFrame, *const CefString, *const CefString, *mut c_void, *mut c_void, *mut c_void, *mut c_int) -> c_int,
    >,
    pub on_after_created: Option<unsafe extern "C" fn(*mut CefLifeSpanHandler, *mut CefBrowser)>,
    pub do_close: Option<unsafe extern "C" fn(*mut CefLifeSpanHandler, *mut CefBrowser) -> c_int>,
    pub on_before_close: Option<unsafe extern "C" fn(*mut CefLifeSpanHandler, *mut CefBrowser)>,
}

#[repr(C)]
pub struct CefClient {
    pub base: CefBaseRefCounted,
    pub get_audio_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_context_menu_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_dialog_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_display_handler:
        Option<unsafe extern "C" fn(*mut CefClient) -> *mut CefDisplayHandler>,
    pub get_download_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_drag_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_find_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_focus_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_jsdialog_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_keyboard_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_life_span_handler:
        Option<unsafe extern "C" fn(*mut CefClient) -> *mut CefLifeSpanHandler>,
    pub get_load_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut CefLoadHandler>,
    pub get_render_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub get_request_handler: Option<unsafe extern "C" fn(*mut CefClient) -> *mut c_void>,
    pub on_process_message_received: Option<
        unsafe extern "C" fn(*mut CefClient, *mut CefBrowser, *mut CefFrame, c_int, *mut c_void) -> c_int,
    >,
}

#[repr(C)]
pub struct CefApp {
    pub base: CefBaseRefCounted,
    pub on_before_command_line_processing:
        Option<unsafe extern "C" fn(*mut CefApp, *mut CefCommandLine)>,
    pub on_register_custom_schemes:
        Option<unsafe extern "C" fn(*mut CefApp, *mut CefSchemeRegistrar)>,
    pub get_resource_bundle_handler: Option<unsafe extern "C" fn(*mut CefApp) -> *mut c_void>,
    pub get_browser_process_handler: Option<unsafe extern "C" fn(*mut CefApp) -> *mut c_void>,
    pub get_render_process_handler: Option<unsafe extern "C" fn(*mut CefApp) -> *mut c_void>,
}

// ---------------------------------------------------------------------------
// Browser / frame vtables (only the prefix Paon uses)
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CefBrowser {
    pub base: CefBaseRefCounted,
    pub get_host: Option<unsafe extern "C" fn(*mut CefBrowser) -> *mut CefBrowserHost>,
    pub can_go_back: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub go_back: Option<unsafe extern "C" fn(*mut CefBrowser)>,
    pub can_go_forward: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub go_forward: Option<unsafe extern "C" fn(*mut CefBrowser)>,
    pub is_loading: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub reload: Option<unsafe extern "C" fn(*mut CefBrowser)>,
    pub reload_ignore_cache: Option<unsafe extern "C" fn(*mut CefBrowser)>,
    pub stop_load: Option<unsafe extern "C" fn(*mut CefBrowser)>,
    pub get_identifier: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub is_same: Option<unsafe extern "C" fn(*mut CefBrowser, *mut CefBrowser) -> c_int>,
    pub is_popup: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub has_document: Option<unsafe extern "C" fn(*mut CefBrowser) -> c_int>,
    pub get_main_frame: Option<unsafe extern "C" fn(*mut CefBrowser) -> *mut CefFrame>,
}

impl CefBrowser {
    pub unsafe fn main_frame(&self) -> *mut CefFrame {
        match self.get_main_frame {
            Some(f) => f(self as *const _ as *mut _),
            None => std::ptr::null_mut(),
        }
    }
    pub unsafe fn go_back(&self) {
        if let Some(f) = self.go_back {
            f(self as *const _ as *mut _)
        }
    }
    pub unsafe fn go_forward(&self) {
        if let Some(f) = self.go_forward {
            f(self as *const _ as *mut _)
        }
    }
    pub unsafe fn reload(&self) {
        if let Some(f) = self.reload {
            f(self as *const _ as *mut _)
        }
    }
    pub unsafe fn can_go_back(&self) -> bool {
        self.can_go_back.map(|f| f(self as *const _ as *mut _) != 0).unwrap_or(false)
    }
    pub unsafe fn can_go_forward(&self) -> bool {
        self.can_go_forward.map(|f| f(self as *const _ as *mut _) != 0).unwrap_or(false)
    }
    pub unsafe fn load_url(&self, url: &str) {
        let frame = self.main_frame();
        if frame.is_null() {
            return;
        }
        if let Some(load_url) = (*frame).load_url {
            let s = CefString::from_utf8(url);
            load_url(frame, &s);
        }
    }
}

#[repr(C)]
pub struct CefFrame {
    pub base: CefBaseRefCounted,
    pub is_valid: Option<unsafe extern "C" fn(*mut CefFrame) -> c_int>,
    pub undo: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub redo: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub cut: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub copy: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub paste: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub del: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub select_all: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub view_source: Option<unsafe extern "C" fn(*mut CefFrame)>,
    pub get_source: Option<unsafe extern "C" fn(*mut CefFrame, *mut c_void)>,
    pub get_text: Option<unsafe extern "C" fn(*mut CefFrame, *mut c_void)>,
    pub load_request: Option<unsafe extern "C" fn(*mut CefFrame, *mut c_void)>,
    pub load_url: Option<unsafe extern "C" fn(*mut CefFrame, *const CefString)>,
}

// ---------------------------------------------------------------------------
// Exported CEF functions
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "macos", link(name = "Chromium Embedded Framework", kind = "framework"))]
#[cfg_attr(target_os = "windows", link(name = "libcef"))]
extern "C" {
    pub fn cef_initialize(
        args: *const CefMainArgs,
        settings: *const CefSettings,
        application: *mut CefApp,
        windows_sandbox_info: *mut c_void,
    ) -> c_int;
    pub fn cef_shutdown();
    pub fn cef_do_message_loop_work();
    pub fn cef_browser_host_create_browser_sync(
        window_info: *const CefWindowInfo,
        client: *mut CefClient,
        url: *const CefString,
        settings: *const CefBrowserSettings,
        extra_info: *mut c_void,
        request_context: *mut c_void,
    ) -> *mut CefBrowser;
}
