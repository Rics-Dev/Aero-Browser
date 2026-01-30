mod app;
mod ui;
mod webview;

use app::BrowserApp;

fn main() -> anyhow::Result<()> {
    BrowserApp::new()?.run()
}