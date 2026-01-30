use gtk::prelude::*;
use gtk::{Box as GtkBox, Orientation};
use std::cell::RefCell;
use std::rc::Rc;
use wry::{WebView, WebViewBuilder, WebViewBuilderExtUnix};

#[derive(Clone)]
pub struct BrowserTab {
    container: GtkBox,
    webview: Rc<WebView>,
    url_callback: Rc<RefCell<Option<Box<dyn Fn(String)>>>>,
}

impl BrowserTab {
    pub fn new(parent: &GtkBox, initial_url: &str) -> Self {
        let container = GtkBox::new(Orientation::Vertical, 0);
        parent.pack_start(&container, true, true, 0);

        let url_callback: Rc<RefCell<Option<Box<dyn Fn(String)>>>> = Rc::new(RefCell::new(None));

        let callback_clone = url_callback.clone();
        let webview = WebViewBuilder::new()
            .with_url(initial_url)
            .with_navigation_handler(Box::new(move |url: String| {
                if url == "about:blank" {
                    return true;
                }
                if let Some(cb) = callback_clone.borrow().as_ref() {
                    cb(url);
                }
                true
            }))
            .build_gtk(&container)
            .expect("Failed to create webview");

        Self {
            container,
            webview: Rc::new(webview),
            url_callback,
        }
    }

    pub fn load_url(&self, url: &str) {
        self.webview.load_url(url);
    }

    pub fn go_back(&self) {
        let _ = self.webview.evaluate_script("history.back()");
    }

    pub fn go_forward(&self) {
        let _ = self.webview.evaluate_script("history.forward()");
    }

    pub fn reload(&self) {
        self.webview.reload();
    }

    pub fn show(&self) {
        self.container.show_all();
    }

    pub fn hide(&self) {
        self.container.hide();
    }

    pub fn set_url_callback<F>(&self, callback: F)
    where
        F: Fn(String) + 'static,
    {
        *self.url_callback.borrow_mut() = Some(Box::new(callback));
    }
}
