use gtk::prelude::*;
use gtk::{Box as GtkBox, Button, Entry, Orientation};

use crate::ui::state::TabManager;

pub struct Toolbar {
    container: GtkBox,
}

impl Toolbar {
    pub fn new(tab_manager: TabManager) -> Self {
        let container = GtkBox::new(Orientation::Horizontal, 6);
        container.set_margin_start(8);
        container.set_margin_end(8);
        container.set_margin_bottom(6);

        let back_btn = Button::with_label("←");
        let fwd_btn = Button::with_label("→");
        let reload_btn = Button::with_label("⟳");
        let url_entry = Entry::new();
        let go_btn = Button::with_label("Go");

        url_entry.set_hexpand(true);

        container.pack_start(&back_btn, false, false, 0);
        container.pack_start(&fwd_btn, false, false, 0);
        container.pack_start(&reload_btn, false, false, 0);
        container.pack_start(&url_entry, true, true, 0);
        container.pack_start(&go_btn, false, false, 0);

        Self::setup_navigation(&back_btn, &fwd_btn, &reload_btn, &tab_manager);
        Self::setup_url_navigation(&url_entry, &go_btn, &tab_manager);

        Self { container }
    }

    fn setup_navigation(
        back_btn: &Button,
        fwd_btn: &Button,
        reload_btn: &Button,
        tab_manager: &TabManager,
    ) {
        let manager = tab_manager.clone();
        back_btn.connect_clicked(move |_| {
            if let Some(tab) = manager.active_tab() {
                tab.go_back();
            }
        });

        let manager = tab_manager.clone();
        fwd_btn.connect_clicked(move |_| {
            if let Some(tab) = manager.active_tab() {
                tab.go_forward();
            }
        });

        let manager = tab_manager.clone();
        reload_btn.connect_clicked(move |_| {
            if let Some(tab) = manager.active_tab() {
                tab.reload();
            }
        });
    }

    fn setup_url_navigation(url_entry: &Entry, go_btn: &Button, tab_manager: &TabManager) {
        let entry_clone = url_entry.clone();
        let manager = tab_manager.clone();
        go_btn.connect_clicked(move |_| {
            if let Some(tab) = manager.active_tab() {
                tab.load_url(&entry_clone.text());
            }
        });

        let manager = tab_manager.clone();
        url_entry.connect_activate(move |entry| {
            if let Some(tab) = manager.active_tab() {
                tab.load_url(&entry.text());
            }
        });

        let entry_clone = url_entry.clone();
        tab_manager.set_url_callback(move |url| {
            entry_clone.set_text(&url);
        });
    }

    pub fn widget(&self) -> &GtkBox {
        &self.container
    }
}