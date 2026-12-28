//! Chromium adapters for the BabyBrowser browser engine port.

use babybrowser_domain::TabId;
use babybrowser_ports::{BrowserEngine, EngineError, EngineNavigation};

/// Development engine used when the CEF feature is not enabled.
#[derive(Debug, Default)]
pub struct UnavailableChromiumEngine;

impl BrowserEngine for UnavailableChromiumEngine {
    fn open(&self, _: EngineNavigation) -> Result<(), EngineError> {
        Err(EngineError::unavailable(
            "Chromium runtime is disabled; build with the cef-runtime feature",
        ))
    }

    fn close(&self, _: TabId) -> Result<(), EngineError> {
        Ok(())
    }

    fn navigate(&self, _: EngineNavigation) -> Result<(), EngineError> {
        Err(EngineError::unavailable(
            "Chromium runtime is disabled; build with the cef-runtime feature",
        ))
    }

    fn go_back(&self, _: TabId) -> Result<(), EngineError> {
        Ok(())
    }

    fn go_forward(&self, _: TabId) -> Result<(), EngineError> {
        Ok(())
    }

    fn reload(&self, _: TabId) -> Result<(), EngineError> {
        Ok(())
    }
}

#[cfg(feature = "cef-runtime")]
mod cef_runtime {
    use std::collections::HashMap;
    use std::fmt::{Display, Formatter};
    use std::sync::{Arc, Mutex};

    use babybrowser_domain::TabId;
    use babybrowser_ports::{
        BrowserEngine, BrowserFrame, BrowserSurface, EngineError, EngineNavigation,
    };
    use cef::{self, args::Args, rc::Rc as _, *};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CefStartupError {
        message: String,
    }

    impl CefStartupError {
        fn new(message: impl Into<String>) -> Self {
            Self {
                message: message.into(),
            }
        }
    }

    impl Display for CefStartupError {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(&self.message)
        }
    }

    impl std::error::Error for CefStartupError {}

    #[derive(Clone)]
    struct RuntimeApp;

    cef::wrap_app! {
        struct AppBuilder {
            app: RuntimeApp,
        }

        impl App {}
    }

    impl AppBuilder {
        fn build(app: RuntimeApp) -> cef::App {
            Self::new(app)
        }
    }

    #[derive(Clone)]
    struct RuntimeClient {
        render_handler: cef::RenderHandler,
    }

    cef::wrap_client! {
        struct ClientBuilder {
            client: RuntimeClient,
        }

        impl Client {
            fn render_handler(&self) -> Option<cef::RenderHandler> {
                Some(self.client.render_handler.clone())
            }
        }
    }

    impl ClientBuilder {
        fn build(render_handler: cef::RenderHandler) -> cef::Client {
            Self::new(RuntimeClient { render_handler })
        }
    }

    #[derive(Clone)]
    struct OsrRenderHandler {
        tab_id: TabId,
        frames: Arc<Mutex<HashMap<TabId, BrowserFrame>>>,
    }

    cef::wrap_render_handler! {
        struct OsrRenderHandlerBuilder {
            handler: OsrRenderHandler,
        }

        impl RenderHandler {
            fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
                if let Some(rect) = rect {
                    rect.width = 1280;
                    rect.height = 720;
                }
            }

            fn screen_info(
                &self,
                _browser: Option<&mut Browser>,
                screen_info: Option<&mut ScreenInfo>,
            ) -> std::os::raw::c_int {
                if let Some(screen_info) = screen_info {
                    screen_info.device_scale_factor = 1.0;
                    return 1;
                }
                0
            }

            fn on_paint(
                &self,
                _browser: Option<&mut Browser>,
                type_: PaintElementType,
                _dirty_rects: Option<&[Rect]>,
                buffer: *const u8,
                width: std::os::raw::c_int,
                height: std::os::raw::c_int,
            ) {
                if type_ != PaintElementType::default() || buffer.is_null() || width <= 0 || height <= 0 {
                    return;
                }
                let byte_count = width as usize * height as usize * 4;
                // SAFETY: CEF guarantees a BGRA buffer with width * height * 4 bytes for on_paint.
                let source = unsafe {
                    std::slice::from_raw_parts(buffer, byte_count)
                };
                let mut pixels = Vec::with_capacity(byte_count);
                for chunk in source.as_chunks::<4>().0 {
                    pixels.extend_from_slice(&[chunk[2], chunk[1], chunk[0], chunk[3]]);
                }
                if let Ok(mut frames) = self.handler.frames.lock() {
                    frames.insert(
                        self.handler.tab_id,
                        BrowserFrame {
                            tab_id: self.handler.tab_id,
                            width: width as u32,
                            height: height as u32,
                            pixels,
                        },
                    );
                }
            }
        }
    }

    impl OsrRenderHandlerBuilder {
        fn build(handler: OsrRenderHandler) -> cef::RenderHandler {
            Self::new(handler)
        }
    }

    #[derive(Debug)]
    pub struct CefRuntime {
        initialized: bool,
    }

    impl CefRuntime {
        pub fn initialize() -> Result<Option<Self>, CefStartupError> {
            if cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0).is_null() {
                return Err(CefStartupError::new("CEF API version negotiation failed"));
            }
            let args = Args::new();
            let Some(command_line) = args.as_cmd_line() else {
                return Err(CefStartupError::new(
                    "failed to parse Chromium command line",
                ));
            };
            let mut app = AppBuilder::build(RuntimeApp);
            let process_result = cef::execute_process(
                Some(args.as_main_args()),
                Some(&mut app),
                std::ptr::null_mut(),
            );
            let process_type = CefString::from("type");
            if command_line.has_switch(Some(&process_type)) == 1 {
                if process_result < 0 {
                    return Err(CefStartupError::new(
                        "Chromium child process returned an invalid exit code",
                    ));
                }
                return Ok(None);
            }
            if process_result >= 0 {
                return Ok(None);
            }

            let settings = Settings {
                multi_threaded_message_loop: 1,
                windowless_rendering_enabled: 1,
                ..Default::default()
            };
            let initialized = cef::initialize(
                Some(args.as_main_args()),
                Some(&settings),
                Some(&mut app),
                std::ptr::null_mut(),
            );
            if initialized != 1 {
                return Err(CefStartupError::new("Chromium initialization failed"));
            }
            Ok(Some(Self { initialized: true }))
        }

        pub fn shutdown(mut self) {
            if self.initialized {
                cef::shutdown();
                self.initialized = false;
            }
        }
    }

    #[derive(Default)]
    pub struct CefBrowserEngine {
        browsers: Arc<Mutex<HashMap<TabId, Browser>>>,
        frames: Arc<Mutex<HashMap<TabId, BrowserFrame>>>,
    }

    impl std::fmt::Debug for CefBrowserEngine {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter
                .debug_struct("CefBrowserEngine")
                .finish_non_exhaustive()
        }
    }

    impl CefBrowserEngine {
        pub fn new() -> Self {
            Self {
                browsers: Arc::new(Mutex::new(HashMap::new())),
                frames: Arc::new(Mutex::new(HashMap::new())),
            }
        }

        fn browser(&self, tab_id: TabId) -> Result<Browser, EngineError> {
            let browsers = self.browsers.lock().map_err(|_| {
                EngineError::unavailable("Chromium browser registry lock is poisoned")
            })?;
            browsers
                .get(&tab_id)
                .cloned()
                .ok_or_else(|| EngineError::unavailable("Chromium tab is not open"))
        }
    }

    impl BrowserSurface for CefBrowserEngine {
        fn take_frame(&self, tab_id: TabId) -> Option<BrowserFrame> {
            self.frames.lock().ok()?.remove(&tab_id)
        }
    }

    impl BrowserEngine for CefBrowserEngine {
        fn open(&self, navigation: EngineNavigation) -> Result<(), EngineError> {
            let window_info = WindowInfo::default().set_as_windowless(0);
            let render_handler = OsrRenderHandlerBuilder::build(OsrRenderHandler {
                tab_id: navigation.tab_id,
                frames: Arc::clone(&self.frames),
            });
            let mut client = ClientBuilder::build(render_handler);
            let settings = BrowserSettings {
                windowless_frame_rate: 60,
                ..Default::default()
            };
            let url = CefString::from(navigation.url.as_str());
            let browser = cef::browser_host_create_browser_sync(
                Some(&window_info),
                Some(&mut client),
                Some(&url),
                Some(&settings),
                None,
                None,
            )
            .ok_or_else(|| EngineError::unavailable("CEF failed to create a browser"))?;
            let mut browsers = self.browsers.lock().map_err(|_| {
                EngineError::unavailable("Chromium browser registry lock is poisoned")
            })?;
            browsers.insert(navigation.tab_id, browser);
            Ok(())
        }

        fn close(&self, tab_id: TabId) -> Result<(), EngineError> {
            if let Ok(mut frames) = self.frames.lock() {
                frames.remove(&tab_id);
            }
            if let Some(browser) = self
                .browsers
                .lock()
                .map_err(|_| {
                    EngineError::unavailable("Chromium browser registry lock is poisoned")
                })?
                .remove(&tab_id)
                && let Some(host) = browser.host()
            {
                host.close_browser(1);
            }
            Ok(())
        }

        fn navigate(&self, navigation: EngineNavigation) -> Result<(), EngineError> {
            let browser = self.browser(navigation.tab_id)?;
            let frame = browser
                .main_frame()
                .ok_or_else(|| EngineError::unavailable("Chromium main frame is unavailable"))?;
            let url = CefString::from(navigation.url.as_str());
            frame.load_url(Some(&url));
            Ok(())
        }

        fn go_back(&self, tab_id: TabId) -> Result<(), EngineError> {
            self.browser(tab_id)?.go_back();
            Ok(())
        }

        fn go_forward(&self, tab_id: TabId) -> Result<(), EngineError> {
            self.browser(tab_id)?.go_forward();
            Ok(())
        }

        fn reload(&self, tab_id: TabId) -> Result<(), EngineError> {
            self.browser(tab_id)?.reload();
            Ok(())
        }
    }
}

#[cfg(feature = "cef-runtime")]
pub use cef_runtime::{CefBrowserEngine, CefRuntime, CefStartupError};
