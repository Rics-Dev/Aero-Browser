use gtk::Box as GtkBox;
use std::cell::RefCell;
use std::rc::Rc;

use crate::webview::BrowserTab;

#[derive(Clone)]
pub struct TabManager {
    inner: Rc<RefCell<TabManagerInner>>,
}

struct TabManagerInner {
    tabs: Vec<BrowserTab>,
    active_index: Option<usize>,
    webview_stack: GtkBox,
    url_callback: Option<Rc<dyn Fn(String)>>,
}

impl TabManager {
    pub fn new(webview_stack: GtkBox) -> Self {
        Self {
            inner: Rc::new(RefCell::new(TabManagerInner {
                tabs: Vec::new(),
                active_index: None,
                webview_stack,
                url_callback: None,
            })),
        }
    }

    pub fn create_tab(&self) {
        let mut inner = self.inner.borrow_mut();

        // Hide current active tab if it exists
        if let Some(index) = inner.active_index {
            if let Some(active_tab) = inner.tabs.get(index) {
                active_tab.hide();
            }
        }

        let tab = BrowserTab::new(&inner.webview_stack, "https://google.com");

        // If there's a registered callback, apply it to the new tab
        if let Some(callback) = &inner.url_callback {
            let cb = callback.clone();
            tab.set_url_callback(move |url| cb(url));
        }

        tab.show();

        let index = inner.tabs.len();
        inner.tabs.push(tab);
        inner.active_index = Some(index);
    }

    pub fn switch_to(&self, index: usize) {
        let mut inner = self.inner.borrow_mut();

        if inner.active_index == Some(index) {
            return;
        }

        // Hide current active tab
        if let Some(current_index) = inner.active_index {
            if let Some(current_tab) = inner.tabs.get(current_index) {
                current_tab.hide();
            }
        }

        // Show new tab
        if let Some(tab) = inner.tabs.get(index) {
            tab.show();
            inner.active_index = Some(index);
        }
    }

    pub fn active_tab(&self) -> Option<BrowserTab> {
        let inner = self.inner.borrow();
        inner.active_index.and_then(|i| inner.tabs.get(i).cloned())
    }

    pub fn tab_count(&self) -> usize {
        self.inner.borrow().tabs.len()
    }

    pub fn set_url_callback<F>(&self, callback: F)
    where
        F: Fn(String) + Clone + 'static,
    {
        let mut inner = self.inner.borrow_mut();
        inner.url_callback = Some(Rc::new(callback.clone()));

        for tab in &inner.tabs {
            tab.set_url_callback(callback.clone());
        }
    }
}
