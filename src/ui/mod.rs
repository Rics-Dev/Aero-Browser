mod components;
mod state;

use gtk::prelude::*;
use gtk::{Box as GtkBox, Orientation};
use tao::{platform::unix::WindowExtUnix, window::Window};

use components::{TabBar, Toolbar};
use state::TabManager;

pub struct BrowserUI {
    _root: GtkBox,
    tab_manager: TabManager,
    toolbar: Toolbar,
}

impl BrowserUI {
    pub fn new(window: &Window) -> anyhow::Result<Self> {
        let window_vbox = window
            .default_vbox()
            .ok_or_else(|| anyhow::anyhow!("Failed to get window vbox"))?;

        let root = GtkBox::new(Orientation::Vertical, 0);
        window_vbox.pack_start(&root, true, true, 0);

        let webview_stack = GtkBox::new(Orientation::Vertical, 0);
        let tab_manager = TabManager::new(webview_stack.clone());

        let tab_bar = TabBar::new(tab_manager.clone());
        let toolbar = Toolbar::new(tab_manager.clone());

        root.pack_start(tab_bar.widget(), false, false, 0);
        root.pack_start(toolbar.widget(), false, false, 0);
        root.pack_start(&webview_stack, true, true, 0);

        window_vbox.show_all();

        tab_manager.create_tab();

        Ok(Self {
            _root: root,
            tab_manager,
            toolbar,
        })
    }

    pub fn focus_url_bar(&self) {
        self.toolbar.focus_url_bar();
    }
}
