use gtk::prelude::*;
use gtk::{Box as GtkBox, Button, Orientation};

use crate::ui::state::TabManager;

pub struct TabBar {
    container: GtkBox,
    tab_manager: TabManager,
}

impl TabBar {
    pub fn new(tab_manager: TabManager) -> Self {
        let container = GtkBox::new(Orientation::Horizontal, 4);
        container.set_margin_start(6);
        container.set_margin_top(6);
        container.set_margin_bottom(4);

        let new_tab_btn = Button::with_label("+");

        let manager_clone = tab_manager.clone();
        let container_clone = container.clone();
        new_tab_btn.connect_clicked(move |_| {
            Self::add_tab_button(&container_clone, &manager_clone);
            manager_clone.create_tab();
        });

        container.pack_start(&new_tab_btn, false, false, 0);

        Self {
            container,
            tab_manager,
        }
    }

    fn add_tab_button(container: &GtkBox, tab_manager: &TabManager) {
        let index = tab_manager.tab_count();
        let tab_btn = Button::with_label(&format!("Tab {}", index + 1));

        let manager_clone = tab_manager.clone();
        tab_btn.connect_clicked(move |_| {
            manager_clone.switch_to(index);
        });

        container.pack_start(&tab_btn, false, false, 0);
        tab_btn.show();
    }

    pub fn widget(&self) -> &GtkBox {
        &self.container
    }
}