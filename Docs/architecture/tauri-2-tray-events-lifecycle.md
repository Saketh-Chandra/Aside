# Tauri 2.11 tray, events, window lifecycle, and click-through

Windows-first research against **primary sources only**, locked to this repo’s versions. Do **not** upgrade crates. This note is implementation-ready for a tray-owned hidden overlay (Aside Phase 1).

## Locked versions in this repo

Resolved from `src-tauri/Cargo.lock` and `src-tauri/Cargo.toml`:

| Piece | Locked version | Notes |
| --- | --- | --- |
| `tauri` | **2.11.5** | Features today: `["macos-private-api"]` only. Tray needs an extra **crate feature**, not a plugin. |
| `tauri-build` | **2.6.3** | Unchanged for this work. |
| `wry` | **0.55.1** | WebView2 host on Windows. |
| `tao` | **0.35.3** | Native window; implements `set_ignore_cursor_events`. |
| `tauri-runtime` | **2.11.3** | Transitive. |
| `tray-icon` | **0.24.2** | Optional dep of `tauri`; unused until the `tray-icon` feature is enabled. Not listed in this repo’s `Cargo.toml`. |
| `muda` | **0.19.3** | Menus; already a Tauri dependency. |

Current overlay window (`src-tauri/tauri.conf.json`): label `"main"`, transparent, frameless (`decorations: false`), `alwaysOnTop`, `skipTaskbar`, `focus: false`, `visible: true`, 480×420.

Current Rust commands: `show_overlay`, `hide_overlay_for`, `move_overlay_by`. Frontend uses `@tauri-apps/api` `invoke`.

---

## 1. System tray in Tauri 2.11: `TrayIconBuilder`, not a plugin

### Verdict

Use **core** `tauri::tray::TrayIconBuilder` behind the **`tray-icon` crate feature**. There is **no** official `tauri-plugin-tray` on the v2 plugin list. System tray is a built-in feature, same class as window customization.

Sources:

- Official guide: <https://v2.tauri.app/learn/system-tray/>
- Official plugin catalog (no tray plugin crate; “system-tray” is listed as a built-in feature): <https://v2.tauri.app/plugin/>
- v1 → v2 migration (removed `tauri::Builder::system_tray`; use `TrayIconBuilder` in `setup`): <https://v2.tauri.app/start/migrate/from-tauri-1/>
- Crate feature map for 2.11.5 (`"tray-icon": ["dep:tray-icon"]`): <https://crates.io/api/v1/crates/tauri/2.11.5>
- `TrayIconBuilder` 2.11.5: <https://docs.rs/tauri/2.11.5/tauri/tray/struct.TrayIconBuilder.html>
- Module gated `desktop` + `tray-icon`: <https://docs.rs/tauri/2.11.5/tauri/tray/index.html>

**Required Cargo feature (keep existing `macos-private-api`):**

```toml
tauri = { version = "2", features = ["macos-private-api", "tray-icon"] }
```

Do **not** add a tray plugin dependency. Optional extra features:

- `image-png` / `image-ico` — only if you load PNG/ICO bytes or paths via `tauri::image::Image::from_bytes` / `from_path`. Bundled window icon does **not** need these. <https://docs.rs/tauri/2.11.5/tauri/image/struct.Image.html>
- `common-controls-v6` is already in Tauri’s **default** features (Windows visual styles for menus/tray). <https://crates.io/api/v1/crates/tauri/2.11.5>

### Exact Rust types (2.11.5)

| Type | Module | Role |
| --- | --- | --- |
| `TrayIconBuilder<R>` | `tauri::tray` | Construct and register a tray icon |
| `TrayIcon<R>` | `tauri::tray` | Handle; dropped last clone may remove the icon |
| `TrayIconId` | `tauri::tray` | Stable id (`with_id`) |
| `TrayIconEvent` | `tauri::tray` | Click / DoubleClick / Enter / Move / Leave |
| `MouseButton` | `tauri::tray` | `Left`, `Right`, `Middle` |
| `MouseButtonState` | `tauri::tray` | `Up`, `Down` |
| `Menu` / `MenuBuilder` / `MenuItem` / `MenuEvent` | `tauri::menu` | Tray context menu |
| `Image` | `tauri::image` | Icon pixels |

`TrayIconEvent` (2.11.5):

```rust
pub enum TrayIconEvent {
    Click { id, position, rect, button, button_state },
    DoubleClick { id, position, rect, button },
    Enter { id, position, rect },
    Move { id, position, rect },
    Leave { id, position, rect },
}
```

Linux does **not** emit these events (menu still works). Windows and macOS do.

- <https://docs.rs/tauri/2.11.5/tauri/tray/enum.TrayIconEvent.html>
- <https://docs.rs/tauri/2.11.5/tauri/tray/enum.MouseButton.html>
- <https://docs.rs/tauri/2.11.5/tauri/tray/enum.MouseButtonState.html>
- <https://docs.rs/tauri/2.11.5/tauri/menu/struct.MenuItem.html>
- <https://docs.rs/tauri/2.11.5/tauri/menu/struct.MenuBuilder.html>
- <https://docs.rs/tauri/2.11.5/tauri/menu/struct.MenuEvent.html>

### Two ways to create a tray

**A. Rust `TrayIconBuilder` in `setup` (recommended for Aside).** Menu actions and overlay show/hide stay in Rust; the WebView never has to be visible to own the tray.

**B. Config `app.trayIcon`** (`TrayIconConfig`: `iconPath` required, `id` default `"main"`, `showMenuOnLeftClick` default `true`, `tooltip` on Windows/macOS, `title` macOS-only). Good for a static icon; weaker for tray-driven lifecycle. `menuOnLeftClick` is deprecated since v2.2 — use `showMenuOnLeftClick`.

- Config: <https://v2.tauri.app/reference/config/#trayiconconfig>
- JS equivalent `@tauri-apps/api/tray` `TrayIcon.new`: <https://v2.tauri.app/reference/javascript/api/namespacetray/>

Aside should use **A**. JS tray APIs are optional and need capabilities (section 6).

### Implementation-ready Rust (2.11 APIs)

```rust
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};

// inside Builder::setup(|app| { ... })
let test_item = MenuItem::with_id(app, "test-appearance", "Test Appearance", true, None::<&str>)?;
let send_away = MenuItem::with_id(app, "send-away", "Send away", true, None::<&str>)?;
let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
let menu = Menu::with_items(app, &[&test_item, &send_away, &quit_item])?;

let _tray = TrayIconBuilder::with_id("aside-tray")
    .icon(
        app.default_window_icon()
            .expect("bundled window icon")
            .clone(),
    )
    .tooltip("Aside")
    .menu(&menu)
    // Windows: default is true (left click opens the menu).
    // false => left click is yours; right click still uses the menu.
    .show_menu_on_left_click(false)
    .on_menu_event(|app, event| match event.id().as_ref() {
        "test-appearance" => { /* show overlay + emit; see §§3–4 */ }
        "send-away" => { /* emit cancel; hide */ }
        "quit" => app.exit(0), // see §2 — prevent_exit is ignored for AppHandle::exit
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let app = tray.app_handle();
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
            }
        }
    })
    .build(app)?;
```

Official left-click pattern (show/focus `main`): <https://v2.tauri.app/learn/system-tray/> and <https://v2.tauri.app/start/migrate/from-tauri-1/>.

`on_menu_event` fires for **any** menu (window or tray). Match on `event.id()`. <https://docs.rs/tauri/2.11.5/tauri/tray/struct.TrayIconBuilder.html#method.on_menu_event>

`App::default_window_icon()` is the bundled icon from `bundle.icon` (`icons/icon.ico` on Windows). <https://docs.rs/tauri/2.11.5/tauri/struct.App.html#method.default_window_icon>

Keep the `TrayIcon` (or let Tauri retain it via `build(app)`). `remove_tray_by_id` + drop can make the icon disappear. <https://docs.rs/tauri/2.11.5/tauri/struct.App.html#method.remove_tray_by_id>

### Windows-specific tray notes

1. **Icon.** Prefer `default_window_icon()` so you use the already-bundled ICO. Loading PNG/ICO from a path needs `image-png` or `image-ico`. <https://docs.rs/tauri/2.11.5/tauri/image/struct.Image.html>
2. **Tooltip works on Windows; title does not.** `TrayIconBuilder::title` is **Windows: Unsupported**. Use `tooltip`. <https://docs.rs/tauri/2.11.5/tauri/tray/struct.TrayIconBuilder.html#method.title>
3. **Left vs right click.** `show_menu_on_left_click` default **true**; **Linux: Unsupported** (so Windows/macOS honor it). <https://docs.rs/tauri/2.11.5/tauri/tray/struct.TrayIconBuilder.html#method.show_menu_on_left_click> For Aside, set **`false`**: left click can start a test Appearance; the menu remains the right-click / overflow path. Click payloads include `MouseButton::Left | Right | Middle` and `MouseButtonState::Up | Down`. Match **`Up`** to avoid double-firing on press+release (same as the official example).
4. **No extra Windows permission** beyond enabling the feature. Tray creation in Rust is not an ACL command.

### JS tray (only if the frontend owns the tray)

```ts
import { TrayIcon } from '@tauri-apps/api/tray';
import { Menu } from '@tauri-apps/api/menu';
import { defaultWindowIcon } from '@tauri-apps/api/app';

const menu = await Menu.new({
  items: [{ id: 'quit', text: 'Quit', action: () => { /* ... */ } }],
});
const tray = await TrayIcon.new({
  icon: await defaultWindowIcon(),
  menu,
  showMenuOnLeftClick: false,
  action: (event) => { /* Click | DoubleClick | Enter | Move | Leave */ },
});
```

<https://v2.tauri.app/learn/system-tray/>

Needs `core:tray:*` (already inside `core:default` — section 6). For Aside, keep tray in Rust so a hidden overlay still owns Quit / Test / Send away.

---

## 2. Keep the process alive when the overlay is hidden (Windows-first)

### What actually keeps the app alive

Hiding a window does **not** destroy it. `WebviewWindow::hide` only hides. The labeled window stays in `Manager::webview_windows()`. The event loop keeps running.

Closing/destroying the **last** window **does** request exit. `WebviewWindow::close` emits `WindowEvent::CloseRequested` first (interceptable). `destroy` force-closes with **no** events.

- `hide` / `show` / `close` / `destroy`: <https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html>
- `WindowEvent::CloseRequested { api }`: <https://docs.rs/tauri/2.11.5/tauri/enum.WindowEvent.html>
- `CloseRequestApi::prevent_close`: <https://docs.rs/tauri/2.11.5/tauri/struct.CloseRequestApi.html>

### `RunEvent::ExitRequested` and `prevent_exit`

You only get a `RunEvent` callback if you use `Builder::build` + `App::run`. Today Aside uses `Builder::run`, which is a shorthand that **does not** expose the callback.

- `Builder::run` = `build` then `App::run`: <https://docs.rs/tauri/2.11.5/tauri/struct.Builder.html#method.run>
- `App::run` example with `ExitRequested`: <https://docs.rs/tauri/2.11.5/tauri/struct.App.html#method.run>

```rust
#[non_exhaustive]
pub enum RunEvent {
    Exit,
    ExitRequested { code: Option<i32>, api: ExitRequestApi },
    WindowEvent { label: String, event: WindowEvent },
    WebviewEvent { label: String, event: WebviewEvent },
    Ready,
    Resumed,
    MainEventsCleared,
    MenuEvent(MenuEvent),
    TrayIconEvent(TrayIconEvent),
}
```

<https://docs.rs/tauri/2.11.5/tauri/enum.RunEvent.html>

```rust
pub fn prevent_exit(&self)
// Prevents the app from exiting.
// Note: This is ignored when using AppHandle.
```

<https://docs.rs/tauri/2.11.5/tauri/struct.ExitRequestApi.html>

`AppHandle::exit(code)` “Exits the app by triggering `RunEvent::ExitRequested` and `RunEvent::Exit`.” That path **cannot** be cancelled with `prevent_exit`. Use it for tray **Quit**.

<https://docs.rs/tauri/2.11.5/tauri/struct.AppHandle.html#method.exit>

### Recommended keep-alive (Windows overlay)

1. **Do not close `main`.** Hide it at idle (`visible: false` at startup and/or `hide()` after an Appearance).
2. **Intercept accidental close** (Alt+F4, etc.): `prevent_close` + `hide`.
3. **Belt and suspenders:** on `ExitRequested`, `prevent_exit` unless the exit came from `AppHandle::exit` (tray Quit).
4. **Quit only via tray** → `app.exit(0)`.

```rust
use tauri::{Manager, RunEvent, WindowEvent};

let app = tauri::Builder::default()
    .setup(|app| { /* tray from §1 */ Ok(()) })
    .invoke_handler(tauri::generate_handler![/* existing commands */])
    .build(tauri::generate_context!())
    .expect("error while building tauri application");

app.run(|app_handle, event| match event {
    RunEvent::ExitRequested { api, .. } => {
        // Ignored when this exit was requested via AppHandle::exit (tray Quit).
        api.prevent_exit();
    }
    RunEvent::WindowEvent { label, event, .. } if label == "main" => {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            if let Some(window) = app_handle.get_webview_window("main") {
                let _ = window.hide();
            }
        }
    }
    _ => {}
});
```

`Builder::on_window_event` can hide on `WindowEvent::Focused(false)` if you ever want click-outside-to-dismiss; do **not** use that for an always-on-top click-through overlay.

<https://docs.rs/tauri/2.11.5/tauri/struct.Builder.html#method.on_window_event>

**Windows:** a hidden HWND + a tray icon is enough. You do not need a dummy visible window. `skipTaskbar: true` is already set. <https://v2.tauri.app/reference/config/> (`skipTaskbar`: “hides the window icon from the taskbar on Windows and Linux”)

---

## 3. Rust → WebView events, and React `listen`

### How emit works

`AppHandle` and `WebviewWindow` implement `Emitter` and `Listener`. Events are **not** type-safe, always async, JSON-only, and **not** gated by capabilities on the Rust side. They are the wrong tool for high-throughput streams (use Channels). Under the hood they **evaluate JavaScript** in the webview.

- Guide: <https://v2.tauri.app/develop/calling-frontend/>
- `Emitter`: <https://docs.rs/tauri/2.11.5/tauri/trait.Emitter.html>
- JS API: <https://v2.tauri.app/reference/javascript/api/namespaceevent/>

### Rust emit APIs (2.11.5)

```rust
fn emit<S: Serialize + Clone>(&self, event: &str, payload: S) -> Result<()>;
fn emit_to<I, S>(&self, target: I, event: &str, payload: S) -> Result<()>
    where I: Into<EventTarget>, S: Serialize + Clone;
fn emit_filter<S, F>(&self, event: &str, payload: S, filter: F) -> Result<()>
    where S: Serialize + Clone, F: Fn(&EventTarget) -> bool;
```

- `emit` — **all** targets (every webview listener + Rust listeners).
- `emit_to("main", ...)` — label `"main"` (Aside’s window). Prefer this so you do not broadcast.
- `emit_to(EventTarget::webview_window("main"), ...)` — only `WebviewWindow::listen` on that label.
- Payload: any `Serialize + Clone` type. Official pattern: a struct with `#[derive(Clone, Serialize)]` and `#[serde(rename_all = "camelCase")]`.

<https://v2.tauri.app/develop/calling-frontend/> (Event Payload)

Event names on the JS side: alphanumeric plus `-`, `/`, `:`, `_`. <https://v2.tauri.app/reference/javascript/api/namespaceevent/>

### React listen

`listen` from `@tauri-apps/api/event` listens to **any** target by default (`{ kind: 'Any' }`). `getCurrentWebviewWindow().listen` is webview-scoped.

```tsx
import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';

type AppearanceStart = {
  appearanceId: string;
  characterId: string;
};

function Overlay() {
  useEffect(() => {
    const unlisten = listen<AppearanceStart>('appearance://start', (event) => {
      // event.event, event.id, event.payload
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);
  return null;
}
```

Official React cleanup (await the Promise in cleanup — **do not** call `unlisten()` before it resolves): <https://v2.tauri.app/develop/calling-frontend/>

JS `Event<T>`: `{ event, id, payload }`. <https://v2.tauri.app/reference/javascript/api/namespaceevent/>

`once` exists on both JS and Rust.

Frontend → Rust uses the same bus: `emit` / `webview.emit`. Rust `app.listen("frontend-ready", ...)`. <https://v2.tauri.app/develop/calling-rust/>

### Suggested Aside event contract (payload pattern)

Match the official camelCase JSON objects, not ad-hoc strings:

```rust
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppearanceStart<'a> {
    appearance_id: &'a str,
    character_id: &'a str,
}

app.emit_to("main", "appearance://start", AppearanceStart {
    appearance_id: "test-1",
    character_id: "dev-spiderman",
})?;
```

Cancel:

```rust
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppearanceCancel<'a> {
    appearance_id: &'a str,
    reason: &'a str, // "tray-send-away" | ...
}
```

Frontend can `emit("appearance://complete", { appearanceId })` when choreography ends so Rust can `hide()` and stay idle.

### Must the window be visible to receive events?

**No primary source says visibility is required.** Delivery is JS eval on the webview:

- `WebviewWindow::eval`: <https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html#method.eval>
- `wry::WebView::evaluate_script` (0.55.1): <https://docs.rs/wry/0.55.1/wry/struct.WebView.html#method.evaluate_script>
- Frontend listen guide: <https://v2.tauri.app/develop/calling-frontend/>

Microsoft WebView2: `IsVisible = FALSE` means the view is **not rendered**, but it is still the same controller. Chromium **throttles animations** and may purge caches. It does **not** say the document is torn down or that `ExecuteScript` stops.

<https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller#get_isvisible>

**Practical rules for Aside:**

1. Keep the same `"main"` webview for the process lifetime (hide, do not destroy). Listeners stay registered.
2. Events can fire while hidden. Register `listen` in `useEffect` on mount — the page still loads when `visible: false` (section 7).
3. **Lost events:** there is no replay. If Rust emits before React `listen` resolves, the event is gone. Have the frontend emit `overlay://ready` after listeners are attached, or have Rust `once` that before the first Appearance.
4. Hidden WebView2 **throttles rAF**. That is desirable at idle. After `show()`, start the scene on `appearance://start`, not on an rAF that may have been frozen.
5. Config `backgroundThrottling` is **Unsupported on Windows**. Do not rely on it. <https://v2.tauri.app/reference/config/> (`backgroundThrottling`)

---

## 4. Show / hide a labeled window from Rust

Label `"main"` is already in `tauri.conf.json`. Unspecified labels default to `"main"`. Get it with `Manager::get_webview_window`.

- <https://v2.tauri.app/reference/config/> (windows example)
- <https://docs.rs/tauri/2.11.5/tauri/trait.Manager.html#method.get_webview_window>
- v1 `get_window` renamed to `get_webview_window`: <https://v2.tauri.app/start/migrate/from-tauri-1/>

**There is no `set_visible` on `WebviewWindow` in 2.11.5.** Use:

| API | Effect |
| --- | --- |
| `show()` | Show this window |
| `hide()` | Hide this window |
| `is_visible()` | Current visibility |
| `set_focus()` | Focus (overlay is `focus: false` — usually skip) |
| `unminimize()` | Official tray example also calls this |

<https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html>

(`set_visible_on_all_workspaces` is a different API and **unsupported on Windows**.)

```rust
if let Some(window) = app.get_webview_window("main") {
    window.show()?;
    // optional: window.set_ignore_cursor_events(true)?;
}
// idle:
if let Some(window) = app.get_webview_window("main") {
    window.hide()?;
}
```

JS (only if the frontend shows/hides itself):

```ts
import { getCurrentWindow } from '@tauri-apps/api/window';
await getCurrentWindow().show();
await getCurrentWindow().hide();
```

<https://v2.tauri.app/reference/javascript/api/namespacewindow/>

JS `show`/`hide` are ACL commands (`plugin:window|show` / `hide`). Rust `WebviewWindow::show` is **not**. Existing `show_overlay` / `hide_overlay_for` already call Rust `show`/`hide` and need no extra window permissions.

`wry` 0.55.1 also has `WebView::set_visible` (controller-level). Tauri’s window `hide`/`show` is what you should call; it is what maps to WebView2 `IsVisible` on Windows (see §7).

<https://docs.rs/wry/0.55.1/wry/struct.WebView.html#method.set_visible>

---

## 5. Click-through: `set_ignore_cursor_events` in 2.11

### API (runtime-toggleable)

Rust:

```rust
pub fn set_ignore_cursor_events(&self, ignore: bool) -> Result<()>
// Ignores the window cursor events.
```

<https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html#method.set_ignore_cursor_events>

JS:

```ts
import { getCurrentWindow } from '@tauri-apps/api/window';
await getCurrentWindow().setIgnoreCursorEvents(true);  // click-through
await getCurrentWindow().setIgnoreCursorEvents(false); // interactive
```

<https://v2.tauri.app/reference/javascript/api/namespacewindow/> (`setIgnoreCursorEvents`)

`ignore: true` → pass events to whatever is behind the window; `false` → this window receives them. **Default is not ignored.** Can be toggled at runtime (the method takes a `bool` on an existing window).

tao 0.35.3 (what Tauri uses):

> If `true`, the events are passed through the window such that any other window behind it receives them.

<https://docs.rs/tao/0.35.3/tao/window/struct.Window.html#method.set_ignore_cursor_events>

On Windows, tao sets extended styles **`WS_EX_TRANSPARENT | WS_EX_LAYERED`** when `IGNORE_CURSOR_EVENT` is on:

<https://github.com/tauri-apps/tao/blob/3c2b4447/src/platform_impl/windows/window_state.rs>

There is **no** Electron-style `{ forward: true }` (JS still receiving moves while the OS click-through is on). That limitation is discussed in first-party issues; per-pixel “only transparent pixels click through” is not a Tauri API.

- <https://github.com/tauri-apps/tauri/issues/2090>
- Original tao API: <https://github.com/tauri-apps/tao/pull/421>

For Aside ambient Appearances: set **`true` from Rust** when showing the overlay; leave it **`true` at idle** if the window might flash visible. **Send away** stays on the tray (which is not click-through). Do not depend on overlay clicks to cancel.

### Windows WebView2 caveats

1. **WebView2 is a child HWND** that normally eats input before the parent sees it. wry maintainers: “the webview2 control is separate from the win32 window … in most cases, it intercepts all events before it can reach the parent window.” <https://github.com/tauri-apps/wry/issues/902>
2. **Parent `WS_EX_TRANSPARENT` is still the supported click-through switch.** It is supposed to take the whole window (children included) out of hit-testing. Verify on the target Windows/WebView2 build: some apps reported `setIgnoreCursorEvents(true)` not click-through on extra webview windows. <https://github.com/tauri-apps/tauri/issues/11461>
3. **CSS `pointer-events: none` is not native click-through.** It only affects the page; the WebView HWND can still eat hits. Use `set_ignore_cursor_events`.
4. **Toggling back to interactive from JS is impossible while ignore is `true`** (no mouse events reach the page). Toggle from **Rust** (tray) or a polling/hit-test helper. Aside’s tray “Send away” is the right cancel path.
5. **Layered-window side effects.** `WS_EX_LAYERED` is also used for this flag. Combined with `transparent: true` + `shadow: false` (already set) this is the intended overlay stack. First-party commentary: layered windows are subtle and can fight GPU surfaces. <https://github.com/tauri-apps/tao/pull/833>
6. **Hover GDI leak (WebView2, not Tauri).** Mouse-move over the WebView2 surface has leaked GDI objects on some Win11 + WebView2 builds. Click-through (no hover) avoids that path. <https://github.com/tauri-apps/wry/issues/1691>

**Phase 1:** `set_ignore_cursor_events(true)` for the whole overlay, tray-owned cancel, empirically confirm clicks pass through to desktop apps on Windows.

---

## 6. Capability permissions

ACL applies to **frontend** `invoke` of core plugin commands, **not** to Rust `TrayIconBuilder`, `window.show()`, or `app.emit()`. Events have **no** fine-grained ACL.

> The major differences between a Tauri command and a Tauri event are that events have no strong type support … and there is no support of the capabilities system to fine grain control event data

<https://v2.tauri.app/develop/calling-frontend/>

This app already has `core:default` + `opener:default` on window `"main"`. <https://v2.tauri.app/reference/acl/core-permissions/>

### What `core:default` already includes

| Nested default | Includes (relevant) |
| --- | --- |
| `core:event:default` | `allow-listen`, `allow-unlisten`, `allow-emit`, `allow-emit-to` |
| `core:tray:default` | `allow-new`, `allow-get-by-id`, `allow-remove-by-id`, `allow-set-icon`, `allow-set-menu`, `allow-set-tooltip`, `allow-set-title`, `allow-set-visible`, `allow-set-show-menu-on-left-click`, … |
| `core:menu:default` | JS menu APIs |
| `core:window:default` | **Read-ish only**: `allow-is-visible`, sizes, monitors, … **Not** `allow-show`, `allow-hide`, `allow-set-ignore-cursor-events` |
| `core:webview:default` | `allow-webview-show` / `allow-webview-hide` are **not** in the default list |

Full tables: <https://v2.tauri.app/reference/acl/core-permissions/>

### What Aside should add

**If tray + show/hide + emit stay in Rust (recommended):** keep current capabilities. React `listen` / `emit` already work via `core:event:default`. Custom commands (`show_overlay`, …) do not need window ACL.

**If the frontend also calls window/tray APIs**, add explicitly:

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "opener:default",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-set-ignore-cursor-events"
  ]
}
```

| Permission | Needed when |
| --- | --- |
| `core:event:default` (via `core:default`) | React `listen` / `emit` |
| `core:tray:default` (via `core:default`) | JS `TrayIcon.new` — skip if tray is Rust-only |
| `core:window:allow-show` | `getCurrentWindow().show()` |
| `core:window:allow-hide` | `getCurrentWindow().hide()` |
| `core:window:allow-set-ignore-cursor-events` | `setIgnoreCursorEvents` from JS |
| none extra | Rust `get_webview_window("main").show()/hide()/set_ignore_cursor_events()`, Rust tray, Rust `emit` |

Window customization example of adding `core:window:*` allow-lists: <https://v2.tauri.app/learn/window-customization/>

Do **not** add `core:window:allow-close` / `allow-destroy` unless you want the page to be able to kill the overlay.

---

## 7. `visible: false` at startup, then later `show()` on Windows

Config field: `visible` boolean, **default `true`**. <https://v2.tauri.app/reference/config/> (`WindowConfig.visible`)

This is a **supported** pattern: start hidden, `show()` when the UI is ready. Maintainers recommend it to hide WebView2’s first white/blank frame.

- <https://github.com/tauri-apps/tauri/issues/5170>
- <https://github.com/tauri-apps/tauri/issues/12809>
- Tracking: <https://github.com/tauri-apps/tauri/issues/1564>

### What is true on Windows / WebView2

1. **The window and WebView are still created.** `visible: false` is not “no webview.” wry creates the child HWND and calls `controller.SetIsVisible(attributes.visible)`. <https://github.com/tauri-apps/wry/blob/dev/src/webview2/mod.rs>
2. **Hide/show should set WebView2 `IsVisible`.** Tauri merged this so minimize/hide/show update the controller (CPU/RAM; otherwise the page keeps rendering). <https://github.com/tauri-apps/tauri/pull/9246> Microsoft: set `IsVisible` false when minimized, true when restored; hidden pages throttle animations and may purge caches. <https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller#get_isvisible>
3. **First show can still be blank/white for a frame.** Official guidance: keep hidden until the frontend is ready, then `show()`. For a transparent overlay, also keep `transparent: true` and `shadow: false` (already set). Optional `backgroundColor` with alpha `0` if you add it later. wry: on Windows 8+, alpha `0` is the transparent path; other alpha is forced to 255. <https://docs.rs/wry/0.55.1/wry/struct.WebView.html#method.set_background_color>
4. **Do not combine `visible: false` with `maximized: true`** in config; first-party reports the window appearing anyway. <https://github.com/tauri-apps/tauri/issues/7669> Aside is not maximized.
5. **`tauri-plugin-window-state` can override `visible`.** This repo does not use it. If added later, exclude `StateFlags::VISIBLE`. <https://github.com/tauri-apps/tauri/issues/5170>
6. **The webview is initialized while hidden**, but Chromium will throttle timers/rAF until `IsVisible` is true. Do not run the Appearance loop until after `show()` + `appearance://start`.
7. **Ready handshake.** React should `listen` first, then `emit('overlay://ready')`. Rust then allows tray “Test Appearance”. That avoids a blank first frame **and** a lost first event.
8. **Devtools while hidden.** Some reports that hidden windows do not surface devtools until shown. Not a production blocker.

Historical wry workaround (always-visible WebView2 because of a Microsoft bug) is old: <https://github.com/tauri-apps/wry/pull/128> / <https://github.com/MicrosoftEdge/WebView2Feedback/issues/1077>. Current wry 0.55.1 exposes `set_visible` and startup `with_visible`; Tauri 2.11 is expected to drive `IsVisible` on hide/show. **Verify** once: hide at idle and confirm CPU drops, then `show()` and confirm the first Appearance paints.

---

## Aside Phase 1 recipe (do not upgrade crates)

1. **Cargo:** add `"tray-icon"` next to `"macos-private-api"`. No tray plugin.
2. **Config:** set `"main"` `"visible": false`. Keep transparent / frameless / alwaysOnTop / skipTaskbar / focus false / shadow false.
3. **Runtime:** `Builder::build` + `App::run`. `prevent_close` + `hide` on `main`. `prevent_exit` on `ExitRequested`. Tray Quit → `app.exit(0)`.
4. **Tray (Rust):** `TrayIconBuilder::with_id("aside-tray")`, bundled icon, tooltip, menu: Test Appearance / Send away / Quit. `show_menu_on_left_click(false)`.
5. **Test Appearance:** `get_webview_window("main")` → `set_ignore_cursor_events(true)` → `show()` → `emit_to("main", "appearance://start", payload)`.
6. **Send away / complete:** `emit_to("main", "appearance://cancel", …)` and/or listen for `appearance://complete` → stop rAF on the frontend → `hide()`. Do not `close()` / `destroy()`.
7. **React:** `listen` in `useEffect`, clean up the Promise, then `emit('overlay://ready')`. Do not call `setIgnoreCursorEvents` from JS unless you add the ACL permission.
8. **Capabilities:** unchanged if all of the above stays in Rust; React only `listen`/`emit`.

---

## Source index

| Topic | URL |
| --- | --- |
| System tray guide | https://v2.tauri.app/learn/system-tray/ |
| v1 tray migration | https://v2.tauri.app/start/migrate/from-tauri-1/ |
| Official plugins (no tray plugin) | https://v2.tauri.app/plugin/ |
| Config `trayIcon` / `visible` / `skipTaskbar` / `backgroundThrottling` | https://v2.tauri.app/reference/config/ |
| Core permissions | https://v2.tauri.app/reference/acl/core-permissions/ |
| Calling frontend (emit / listen / React) | https://v2.tauri.app/develop/calling-frontend/ |
| Calling Rust (events from JS) | https://v2.tauri.app/develop/calling-rust/ |
| JS `event` | https://v2.tauri.app/reference/javascript/api/namespaceevent/ |
| JS `window.setIgnoreCursorEvents` | https://v2.tauri.app/reference/javascript/api/namespacewindow/ |
| JS `tray` | https://v2.tauri.app/reference/javascript/api/namespacetray/ |
| tauri 2.11.5 `TrayIconBuilder` | https://docs.rs/tauri/2.11.5/tauri/tray/struct.TrayIconBuilder.html |
| tauri 2.11.5 `RunEvent` | https://docs.rs/tauri/2.11.5/tauri/enum.RunEvent.html |
| tauri 2.11.5 `App::run` | https://docs.rs/tauri/2.11.5/tauri/struct.App.html |
| tauri 2.11.5 `ExitRequestApi` | https://docs.rs/tauri/2.11.5/tauri/struct.ExitRequestApi.html |
| tauri 2.11.5 `WebviewWindow` | https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html |
| tauri 2.11.5 `Emitter` | https://docs.rs/tauri/2.11.5/tauri/trait.Emitter.html |
| tauri 2.11.5 `Manager::get_webview_window` | https://docs.rs/tauri/2.11.5/tauri/trait.Manager.html |
| tauri 2.11.5 features | https://crates.io/api/v1/crates/tauri/2.11.5 |
| tao 0.35.3 `set_ignore_cursor_events` | https://docs.rs/tao/0.35.3/tao/window/struct.Window.html |
| wry 0.55.1 `WebView` | https://docs.rs/wry/0.55.1/wry/struct.WebView.html |
| WebView2 `IsVisible` | https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller#get_isvisible |
| tao Windows `WS_EX_TRANSPARENT` | https://github.com/tauri-apps/tao/blob/3c2b4447/src/platform_impl/windows/window_state.rs |
| Hidden-start / first-frame | https://github.com/tauri-apps/tauri/issues/5170, https://github.com/tauri-apps/tauri/issues/1564 |
| WebView2 `IsVisible` on hide/show | https://github.com/tauri-apps/tauri/pull/9246 |
