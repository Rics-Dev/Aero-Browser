use gtk::prelude::*;
use gtk::{Box as GtkBox, Button, Entry, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

use tao::platform::unix::WindowExtUnix;
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

use wry::{WebView, WebViewBuilder};
use wry::WebViewBuilderExtUnix;

struct Tab {
    container: GtkBox,
    webview: Rc<WebView>,
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("AeroWry Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280, 800))
        .build(&event_loop)
        .unwrap();

    let window_vbox = window.default_vbox().unwrap();

    let root = GtkBox::new(Orientation::Vertical, 0);
    window_vbox.pack_start(&root, true, true, 0);

    // ---------------- TAB BAR ----------------

    let tab_bar = GtkBox::new(Orientation::Horizontal, 4);
    tab_bar.set_margin_start(6);
    tab_bar.set_margin_top(6);
    tab_bar.set_margin_bottom(4);

    let new_tab_btn = Button::with_label("+");
    tab_bar.pack_start(&new_tab_btn, false, false, 0);
    
    root.pack_start(&tab_bar, false, false, 0);

    // ---------------- TOOLBAR ----------------

    let toolbar = GtkBox::new(Orientation::Horizontal, 6);
    toolbar.set_margin_start(8);
    toolbar.set_margin_end(8);
    toolbar.set_margin_bottom(6);

    let back_btn = Button::with_label("←");
    let fwd_btn = Button::with_label("→");
    let reload_btn = Button::with_label("⟳");

    let url_entry = Entry::new();
    url_entry.set_hexpand(true);

    let go_btn = Button::with_label("Go");

    toolbar.pack_start(&back_btn, false, false, 0);
    toolbar.pack_start(&fwd_btn, false, false, 0);
    toolbar.pack_start(&reload_btn, false, false, 0);
    toolbar.pack_start(&url_entry, true, true, 0);
    toolbar.pack_start(&go_btn, false, false, 0);

    root.pack_start(&toolbar, false, false, 0);

    // ---------------- WEBVIEW STACK ----------------

    let webview_stack = GtkBox::new(Orientation::Vertical, 0);
    root.pack_start(&webview_stack, true, true, 0);

    window_vbox.show_all();

    // ---------------- TAB STATE ----------------

    let tabs: Rc<RefCell<Vec<Tab>>> = Rc::new(RefCell::new(Vec::new()));
    let active_tab: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));

    // ---------------- CREATE TAB FUNCTION ----------------

    let create_tab = {
        let tabs = tabs.clone();
        let active_tab = active_tab.clone();
        let webview_stack = webview_stack.clone();
        let tab_bar = tab_bar.clone();
        let url_entry = url_entry.clone();

        move || {
            let container = GtkBox::new(Orientation::Vertical, 0);
            webview_stack.pack_start(&container, true, true, 0);

            let url_entry_nav = url_entry.clone();

            let webview = WebViewBuilder::new()
                .with_url("https://google.com")
                .with_navigation_handler(Box::new(move |url: String| {
                    url_entry_nav.set_text(&url);
                    true
                }))
                .build_gtk(&container)
                .unwrap();

            let webview = Rc::new(webview);

            let index = tabs.borrow().len();

            let tab_btn = Button::with_label(&format!("Tab {}", index + 1));
            tab_bar.pack_start(&tab_btn, false, false, 0);
            
            tab_btn.show();
            tab_bar.show_all();


            for tab in tabs.borrow().iter() {
                tab.container.hide();
            }

            container.show_all();

            tabs.borrow_mut().push(Tab {
                container: container.clone(),
                webview: webview.clone(),
            });

            *active_tab.borrow_mut() = Some(index);

            let tabs_clone = tabs.clone();
            let active_clone = active_tab.clone();

            tab_btn.connect_clicked(move |_| {
                for tab in tabs_clone.borrow().iter() {
                    tab.container.hide();
                }

                tabs_clone.borrow()[index].container.show_all();
                *active_clone.borrow_mut() = Some(index);
            });
        }
    };

    // initial tab
    create_tab();

    // new tab button
    new_tab_btn.connect_clicked(move |_| {
        create_tab();
    });

    // ---------------- TOOLBAR ACTIONS ----------------

    {
        let tabs = tabs.clone();
        let active = active_tab.clone();

        back_btn.connect_clicked(move |_| {
            if let Some(i) = *active.borrow() {
                let _ = tabs.borrow()[i].webview.evaluate_script("history.back()");
            }
        });
    }

    {
        let tabs = tabs.clone();
        let active = active_tab.clone();

        fwd_btn.connect_clicked(move |_| {
            if let Some(i) = *active.borrow() {
                let _ = tabs.borrow()[i].webview.evaluate_script("history.forward()");
            }
        });
    }

    {
        let tabs = tabs.clone();
        let active = active_tab.clone();

        reload_btn.connect_clicked(move |_| {
            if let Some(i) = *active.borrow() {
                tabs.borrow()[i].webview.reload();
            }
        });
    }

    {
        let tabs = tabs.clone();
        let active = active_tab.clone();
        let entry = url_entry.clone();

        go_btn.connect_clicked(move |_| {
            if let Some(i) = *active.borrow() {
                tabs.borrow()[i]
                    .webview
                    .load_url(&entry.text());
            }
        });
    }

    {
        let tabs = tabs.clone();
        let active = active_tab.clone();

        url_entry.connect_activate(move |e| {
            if let Some(i) = *active.borrow() {
                tabs.borrow()[i]
                    .webview
                    .load_url(&e.text());
            }
        });
    }

    // ---------------- EVENT LOOP ----------------

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}