fn main() -> Result<(), Box<dyn std::error::Error>> {
    babybrowser_iced_ui::BrowserShell::run().map_err(Into::into)
}
