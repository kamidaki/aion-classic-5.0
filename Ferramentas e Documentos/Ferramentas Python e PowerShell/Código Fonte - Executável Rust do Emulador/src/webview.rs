use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

pub enum UserEvent {
    ShowDashboard,
    HideDashboard,
    #[allow(dead_code)]
    RequestShutdownConfirmation,
    ExitProcess,
    ToggleFullscreen,
    ToggleCompactMode,
    DragWindow,
}

pub struct WebViewApp {
    event_loop: EventLoop<UserEvent>,
    proxy: EventLoopProxy<UserEvent>,
}

/// Preserves a warm WebView2 profile under `%LOCALAPPDATA%\AionClassicEmulador\WebView2`
/// instead of wiping and cold-creating ~300 Chromium profile files on every launch.
fn prepare_persistent_appdata_webview_dir() -> std::path::PathBuf {
    let legacy_local = std::path::Path::new("Aion Classic - EMULADOR.exe.WebView2");
    if legacy_local.exists() {
        let _ = std::fs::remove_dir_all(legacy_local);
    }

    let appdata_base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);

    let webview_data_dir = appdata_base.join("AionClassicEmulador").join("WebView2");
    let _ = std::fs::create_dir_all(&webview_data_dir);
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &webview_data_dir);
    webview_data_dir
}

impl WebViewApp {
    pub fn new() -> Self {
        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        Self { event_loop, proxy }
    }

    pub fn get_proxy(&self) -> EventLoopProxy<UserEvent> {
        self.proxy.clone()
    }

    pub fn run(
        self,
        url: String,
        window_width: u32,
        window_height: u32,
        cleanup_on_exit: impl Fn() + Send + Sync + 'static,
    ) {
        let webview_data_dir = prepare_persistent_appdata_webview_dir();
        let mut web_context = WebContext::new(Some(webview_data_dir));

        let init_w = (window_width.max(1024)) as f64;
        let init_h = (window_height.max(680)) as f64;

        let window = WindowBuilder::new()
            .with_title("Aion Classic - EMULADOR")
            .with_inner_size(LogicalSize::new(init_w, init_h))
            .with_min_inner_size(LogicalSize::new(1024.0, 680.0))
            .build(&self.event_loop)
            .expect("Failed to build window");

        #[cfg(target_os = "windows")]
        {
            use tao::platform::windows::WindowExtWindows;
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetSystemMetrics, LoadIconW, LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL,
                IMAGE_ICON, LR_SHARED, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, WM_SETICON,
            };

            unsafe {
                let hwnd = window.hwnd() as HWND;
                let hinstance = GetModuleHandleW(std::ptr::null());

                let big_w = GetSystemMetrics(SM_CXICON).max(32);
                let big_h = GetSystemMetrics(SM_CYICON).max(32);
                let small_w = GetSystemMetrics(SM_CXSMICON).max(16);
                let small_h = GetSystemMetrics(SM_CYSMICON).max(16);

                let mut hicon_big = LoadImageW(
                    hinstance,
                    1 as *const u16,
                    IMAGE_ICON,
                    big_w,
                    big_h,
                    LR_SHARED,
                );
                if hicon_big.is_null() {
                    hicon_big = LoadIconW(hinstance, 1 as *const u16);
                }

                let mut hicon_small = LoadImageW(
                    hinstance,
                    1 as *const u16,
                    IMAGE_ICON,
                    small_w,
                    small_h,
                    LR_SHARED,
                );
                if hicon_small.is_null() {
                    hicon_small = hicon_big;
                }

                if !hicon_big.is_null() {
                    SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, hicon_big as isize);
                }
                if !hicon_small.is_null() {
                    SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hicon_small as isize);
                }
            }
        }

        let webview = match WebViewBuilder::new_with_web_context(&mut web_context)
            .with_url(&url)
            .build(&window)
        {
            Ok(wv) => Some(wv),
            Err(e) => {
                let _ = std::fs::write("logs/webview_error.log", format!("WebView Error: {:?}", e));
                eprintln!("WARN: [WebView] Failed to initialize WebView2: {}", e);
                None
            }
        };

        window.set_focus();

        let mut is_compact = false;

        self.event_loop.run(move |event, _, control_flow| {
            let _keep_alive = (&webview, &web_context);
            *control_flow = ControlFlow::Wait;

            match event {
                Event::UserEvent(UserEvent::ToggleCompactMode) => {
                    is_compact = !is_compact;
                    if is_compact {
                        window.set_always_on_top(true);
                        window.set_decorations(false);
                        window.set_resizable(false);
                        window.set_inner_size(LogicalSize::new(420.0, 275.0));
                        if let Some(wv) = &webview {
                            let _ = wv.evaluate_script(
                                "if(typeof setCompactMode === 'function') setCompactMode(true);",
                            );
                        }
                    } else {
                        window.set_always_on_top(false);
                        window.set_decorations(true);
                        window.set_resizable(true);
                        window.set_inner_size(LogicalSize::new(init_w, init_h));
                        if let Some(wv) = &webview {
                            let _ = wv.evaluate_script(
                                "if(typeof setCompactMode === 'function') setCompactMode(false);",
                            );
                        }
                    }
                    window.set_visible(true);
                    window.set_focus();
                }
                Event::UserEvent(UserEvent::DragWindow) => {
                    let _ = window.drag_window();
                }
                Event::UserEvent(UserEvent::ShowDashboard) => {
                    window.set_visible(true);
                    window.set_focus();
                }
                Event::UserEvent(UserEvent::HideDashboard) => {
                    window.set_visible(false);
                }
                Event::UserEvent(UserEvent::ToggleFullscreen) => {
                    if window.fullscreen().is_some() {
                        window.set_fullscreen(None);
                    } else {
                        window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                    }
                }
                Event::UserEvent(UserEvent::RequestShutdownConfirmation)
                | Event::UserEvent(UserEvent::ExitProcess) => {
                    cleanup_on_exit();
                    *control_flow = ControlFlow::Exit;
                    std::process::exit(0);
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    window.set_visible(false);
                }
                Event::WindowEvent {
                    event: WindowEvent::Destroyed,
                    ..
                } => {
                    let _ = std::fs::write("logs/exit_reason.log", "Window Destroyed received\n");
                }
                _ => (),
            }
        });
    }
}
