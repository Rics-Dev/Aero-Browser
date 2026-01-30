# Aero Browser - Complete Project Structure

```
aero/
├── .gitignore
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs
    ├── app.rs
    ├── ui/
    │   ├── mod.rs
    │   ├── state.rs
    │   └── components/
    │       ├── mod.rs
    │       ├── tab_bar.rs
    │       └── toolbar.rs
    └── webview/
        └── mod.rs
```

---

## File Contents

### `.gitignore`

```gitignore
/target
Cargo.lock
*.swp
*.swo
*~
.DS_Store
```

---

### `Cargo.toml`

```toml
[package]
name = "aero"
version = "0.1.0"
edition = "2021"

[dependencies]
wry = "0.54.1"
tao = "0.34.5"
gtk = "0.18.1"
glib = "0.21.5"
anyhow = "1.0"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

---

### `src/main.rs`

```rust
mod app;
mod ui;
mod webview;

use app::BrowserApp;

fn main() -> anyhow::Result<()> {
    BrowserApp::new()?.run()
}
```

**Purpose**: Entry point. Delegates to `BrowserApp`.

---

### `src/app.rs`

```rust
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

use crate::ui::BrowserUI;

pub struct BrowserApp {
    event_loop: EventLoop<()>,
    window: Window,
    ui: BrowserUI,
}

impl BrowserApp {
    pub fn new() -> anyhow::Result<Self> {
        let event_loop = EventLoop::new();

        let window = WindowBuilder::new()
            .with_title("AeroWry Browser")
            .with_inner_size(tao::dpi::LogicalSize::new(1280, 800))
            .build(&event_loop)?;

        let ui = BrowserUI::new(&window)?;

        Ok(Self {
            event_loop,
            window,
            ui,
        })
    }

    pub fn run(self) -> anyhow::Result<()> {
        self.event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;

            match event {
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => *control_flow = ControlFlow::Exit,
                _ => {}
            }
        });
    }
}
```

**Responsibilities**:
- Window creation and configuration
- Event loop ownership and execution
- Application lifecycle management

---

### `src/ui/mod.rs`

```rust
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
        })
    }
}
```

**Responsibilities**:
- GTK widget hierarchy setup
- Component initialization and wiring
- Layout orchestration
- Initial tab creation

---

### `src/ui/state.rs`

```rust
use gtk::{prelude::*, Box as GtkBox};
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
}

impl TabManager {
    pub fn new(webview_stack: GtkBox) -> Self {
        Self {
            inner: Rc::new(RefCell::new(TabManagerInner {
                tabs: Vec::new(),
                active_index: None,
                webview_stack,
            })),
        }
    }

    pub fn create_tab(&self) {
        let mut inner = self.inner.borrow_mut();

        let tab = BrowserTab::new(&inner.webview_stack, "https://google.com");

        for existing_tab in &inner.tabs {
            existing_tab.hide();
        }

        tab.show();

        let index = inner.tabs.len();
        inner.tabs.push(tab);
        inner.active_index = Some(index);
    }

    pub fn switch_to(&self, index: usize) {
        let inner = self.inner.borrow();

        for tab in &inner.tabs {
            tab.hide();
        }

        if let Some(tab) = inner.tabs.get(index) {
            tab.show();
        }

        drop(inner);
        self.inner.borrow_mut().active_index = Some(index);
    }

    pub fn active_tab(&self) -> Option<BrowserTab> {
        let inner = self.inner.borrow();
        inner
            .active_index
            .and_then(|i| inner.tabs.get(i).cloned())
    }

    pub fn tab_count(&self) -> usize {
        self.inner.borrow().tabs.len()
    }

    pub fn set_url_callback<F>(&self, callback: F)
    where
        F: Fn(String) + 'static,
    {
        let inner = self.inner.borrow();
        for tab in &inner.tabs {
            tab.set_url_callback(callback.clone());
        }
    }
}
```

**Responsibilities**:
- Central state authority for all tabs
- Tab collection management
- Active tab tracking
- Visibility coordination
- URL callback propagation

---

### `src/ui/components/mod.rs`

```rust
mod tab_bar;
mod toolbar;

pub use tab_bar::TabBar;
pub use toolbar::Toolbar;
```

**Purpose**: Component module exports.

---

### `src/ui/components/tab_bar.rs`

```rust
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
```

**Responsibilities**:
- Tab button UI management
- New tab button handling
- Tab switching via TabManager
- Visual tab representation

---

### `src/ui/components/toolbar.rs`

```rust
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
```

**Responsibilities**:
- Navigation control UI (back, forward, reload)
- URL entry and submission
- Button event handling
- URL synchronization via callback

---

### `src/webview/mod.rs`

```rust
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

        let url_callback: Rc<RefCell<Option<Box<dyn Fn(String)>>>> =
            Rc::new(RefCell::new(None));

        let callback_clone = url_callback.clone();
        let webview = WebViewBuilder::new()
            .with_url(initial_url)
            .with_navigation_handler(Box::new(move |url: String| {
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
```

**Responsibilities**:
- WebView lifecycle management
- Navigation API encapsulation
- Visibility control
- URL change notification via callback
- Container widget management

---

## Architecture Summary

**Data Flow**:
1. User clicks toolbar button
2. Toolbar queries TabManager for active tab
3. TabManager returns BrowserTab reference
4. Toolbar calls navigation method on BrowserTab
5. BrowserTab executes webview operation
6. Navigation triggers callback
7. Callback updates URL entry

**State Management**:
- TabManager owns all tabs
- Components hold TabManager reference
- No direct component-to-component communication
- All state mutations through TabManager

**Separation of Concerns**:
- `app`: System integration
- `ui`: Presentation layer
- `ui/state`: Business logic
- `ui/components`: UI widgets
- `webview`: Browser engine abstraction