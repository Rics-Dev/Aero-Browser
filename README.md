# Aero Browser

Minimal web browser built with Rust, GTK, and WRY.

## Architecture

```
src/
├── main.rs              # Entry point
├── app.rs               # Application lifecycle & event loop
├── ui/
│   ├── mod.rs           # UI orchestration
│   ├── state.rs         # TabManager - central state
│   └── components/
│       ├── mod.rs
│       ├── tab_bar.rs   # Tab navigation UI
│       └── toolbar.rs   # Browser controls UI
└── webview/
    └── mod.rs           # BrowserTab - webview wrapper
```

## Module Responsibilities

### `app.rs`
- Window creation
- Event loop ownership
- Lifecycle management

### `ui/mod.rs`
- GTK widget hierarchy
- Component initialization
- Layout orchestration

### `ui/state.rs` (TabManager)
- Tab collection management
- Active tab tracking
- Tab creation/switching logic

### `ui/components/`
- Self-contained UI components
- Event handler binding
- No direct webview access (uses TabManager)

### `webview/mod.rs` (BrowserTab)
- WebView lifecycle
- Navigation APIs
- URL callback mechanism

## Build

```bash
cargo build --release
```

## Design Principles

- **Separation of Concerns**: UI, state, and webview are isolated
- **Single Responsibility**: Each module has one clear purpose
- **Shared State**: TabManager provides controlled access
- **No God Objects**: No single struct owns everything
- **Clean Boundaries**: Clear interfaces between layers