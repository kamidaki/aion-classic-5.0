use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Fullscreen, Window, WindowId, WindowLevel};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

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

struct DashboardApp<F: Fn() + Send + Sync + 'static> {
    url: String,
    init_w: f64,
    init_h: f64,
    cleanup_on_exit: F,
    web_context: WebContext,
    window: Option<Window>,
    webview: Option<WebView>,
    is_compact: bool,
}

impl<F: Fn() + Send + Sync + 'static> DashboardApp<F> {
    fn sync_webview_bounds(&self) {
        if let (Some(window), Some(wv)) = (&self.window, &self.webview) {
            let size = window.inner_size().to_logical::<f64>(window.scale_factor());
            let _ = wv.set_bounds(Rect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(size.width.max(1.0), size.height.max(1.0)).into(),
            });
        }
    }
}

impl<F: Fn() + Send + Sync + 'static> ApplicationHandler<UserEvent> for DashboardApp<F> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title("Aion Classic - EMULADOR")
            .with_inner_size(LogicalSize::new(self.init_w, self.init_h))
            .with_min_inner_size(LogicalSize::new(1024.0, 680.0));

        let window = event_loop
            .create_window(attrs)
            .expect("Failed to build window");

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetSystemMetrics, LoadIconW, LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL,
                IMAGE_ICON, LR_SHARED, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, WM_SETICON,
            };

            if let Ok(handle) = window.window_handle() {
                if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                    unsafe {
                        let hwnd = win32.hwnd.get() as HWND;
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
                            SendMessageW(
                                hwnd,
                                WM_SETICON,
                                ICON_SMALL as usize,
                                hicon_small as isize,
                            );
                        }
                    }
                }
            }
        }

        let webview = match WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_url(&self.url)
            .build(&window)
        {
            Ok(wv) => Some(wv),
            Err(e) => {
                let _ = std::fs::write("logs/webview_error.log", format!("WebView Error: {:?}", e));
                eprintln!("WARN: [WebView] Failed to initialize WebView2: {}", e);
                None
            }
        };

        window.focus_window();
        self.window = Some(window);
        self.webview = webview;
        self.sync_webview_bounds();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ToggleCompactMode => {
                self.is_compact = !self.is_compact;
                if let Some(window) = &self.window {
                    if self.is_compact {
                        window.set_window_level(WindowLevel::AlwaysOnTop);
                        window.set_decorations(false);
                        window.set_resizable(false);
                        let _ = window.request_inner_size(LogicalSize::new(420.0, 275.0));
                        if let Some(wv) = &self.webview {
                            let _ = wv.evaluate_script(
                                "if(typeof setCompactMode === 'function') setCompactMode(true);",
                            );
                        }
                    } else {
                        window.set_window_level(WindowLevel::Normal);
                        window.set_decorations(true);
                        window.set_resizable(true);
                        let _ = window.request_inner_size(LogicalSize::new(self.init_w, self.init_h));
                        if let Some(wv) = &self.webview {
                            let _ = wv.evaluate_script(
                                "if(typeof setCompactMode === 'function') setCompactMode(false);",
                            );
                        }
                    }
                    window.set_visible(true);
                    window.focus_window();
                }
                self.sync_webview_bounds();
            }
            UserEvent::DragWindow => {
                if let Some(window) = &self.window {
                    let _ = window.drag_window();
                }
            }
            UserEvent::ShowDashboard => {
                if let Some(window) = &self.window {
                    window.set_visible(true);
                    window.focus_window();
                }
            }
            UserEvent::HideDashboard => {
                if let Some(window) = &self.window {
                    window.set_visible(false);
                }
            }
            UserEvent::ToggleFullscreen => {
                if let Some(window) = &self.window {
                    if window.fullscreen().is_some() {
                        window.set_fullscreen(None);
                    } else {
                        window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                    }
                }
            }
            UserEvent::RequestShutdownConfirmation | UserEvent::ExitProcess => {
                (self.cleanup_on_exit)();
                event_loop.exit();
                std::process::exit(0);
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.sync_webview_bounds();
            }
            WindowEvent::CloseRequested => {
                if let Some(window) = &self.window {
                    window.set_visible(false);
                }
            }
            WindowEvent::Destroyed => {
                let _ = std::fs::write("logs/exit_reason.log", "Window Destroyed received\n");
            }
            _ => (),
        }
    }
}

impl WebViewApp {
    pub fn new() -> Self {
        let event_loop = EventLoop::<UserEvent>::with_user_event()
            .build()
            .expect("Failed to create event loop");
        event_loop.set_control_flow(ControlFlow::Wait);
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
        let web_context = WebContext::new(Some(webview_data_dir));

        let init_w = (window_width.max(1024)) as f64;
        let init_h = (window_height.max(680)) as f64;

        let mut app = DashboardApp {
            url,
            init_w,
            init_h,
            cleanup_on_exit,
            web_context,
            window: None,
            webview: None,
            is_compact: false,
        };

        let _ = self.event_loop.run_app(&mut app);
    }
}
