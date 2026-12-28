#[cfg(not(feature = "cef-runtime"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    babybrowser_iced_ui::BrowserShell::run().map_err(Into::into)
}

#[cfg(feature = "cef-runtime")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::Arc;

    use babybrowser_chromium::{CefBrowserEngine, CefRuntime};
    use babybrowser_ports::{BrowserEngine, BrowserSurface};

    let Some(runtime) = CefRuntime::initialize()? else {
        return Ok(());
    };
    let cef_engine = Arc::new(CefBrowserEngine::new());
    let surface: Arc<dyn BrowserSurface> = cef_engine.clone();
    let engine: Arc<dyn BrowserEngine> = cef_engine;
    let result = babybrowser_iced_ui::BrowserShell::run_with_engine(
        Arc::new(babybrowser_persistence::FilePreferencesRepository::in_local_project()),
        engine,
        Some(surface),
    )
    .map_err(Into::into);
    runtime.shutdown();
    result
}
