# Tauri 2.11 monitor work area and overlay edge placement

Windows-first research against **primary sources only**, locked to this repo’s versions. Do **not** upgrade crates. This note is for docking the 480×420 Appearance overlay to a monitor **work area** (usable desktop, excluding the taskbar). Research only — no placement code is in the repo yet.

Tauri 2.11 does **not** use winit. The windowing crate is **tao** (a winit fork). Work area is **not** on tao’s public `MonitorHandle`; Tauri adds it in `tauri-runtime-wry`.

## Locked versions in this repo

Resolved from `src-tauri/Cargo.lock` and `src-tauri/Cargo.toml`:

| Piece | Locked version | Notes |
| --- | --- | --- |
| `tauri` | **2.11.5** | `Cargo.toml` says `version = "2"`. Features: `macos-private-api`, `tray-icon`. |
| `tauri-runtime` | **2.11.3** | Defines `Monitor { work_area: PhysicalRect<i32, u32>, … }`. |
| `tauri-runtime-wry` | **2.11.4** | Fills `work_area` via platform APIs. Includes Linux physical-rect fix and macOS work-area Y fix. |
| `tao` | **0.35.3** | Native window. **No** public `work_area()`. `set_outer_position` is what Tauri calls. |
| `dpi` | **0.1.2** | `PhysicalPosition` / `LogicalPosition` / `Position` / `PhysicalSize` / `LogicalSize`. |
| `wry` | **0.55.1** | WebView2 host. Not involved in monitor geometry. |

This crate line already has the 2.11.4 work-area fixes. Do not bump for this slice.

Current overlay (`src-tauri/tauri.conf.json`): label `"main"`, `width`/`height` **480×420 logical**, `"center": true`, `"visible": false`, `transparent`, `decorations: false`, `alwaysOnTop`, `skipTaskbar`, `focus: false`, `shadow: false`, `resizable: false`.

Current Rust (`src-tauri/src/lib.rs`): `present_overlay` only `set_ignore_cursor_events(true)` + `show()`. No `set_position`, no monitor lookup. Startup hides the overlay. Config `center: true` still applies at **create** time, so the HWND’s last position is “centered on the monitor used at creation,” then hidden.

---

## 1. Getting work area vs full monitor size (Rust, 2.11.5)

### APIs that return `Monitor`

All of these exist on `WebviewWindow` / `Window` in 2.11.5:

| Method | What it means | Use for this slice? |
| --- | --- | --- |
| `current_monitor()` | Monitor the **window HWND currently occupies**. `None` if undetectable. | **No** for a hidden/centered overlay. Answers “where is the HWND,” not “where is the user.” |
| `primary_monitor()` | OS primary display. `None` if none identified. | **Yes (v0 default).** Independent of overlay visibility. |
| `available_monitors()` | Every display. | Fallback / later picker. |
| `monitor_from_point(x, y)` | Display containing a point. | Optional: pair with `AppHandle::cursor_position()`. |

Same monitor list, **without a window**, on `AppHandle` (2.11.5):

- `AppHandle::primary_monitor() -> Result<Option<Monitor>>`
- `AppHandle::available_monitors() -> Result<Vec<Monitor>>`
- `AppHandle::monitor_from_point(x, y) -> Result<Option<Monitor>>`
- `AppHandle::cursor_position() -> Result<PhysicalPosition<f64>>`

There is **no** `AppHandle::current_monitor()`. That method is window-scoped only.

Sources:

- Window methods: <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html#method.current_monitor>
- <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html#method.primary_monitor>
- <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html#method.available_monitors>
- <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html#method.monitor_from_point>
- WebviewWindow (what this repo holds as `"main"`): <https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html#method.current_monitor>
- AppHandle (no window required): <https://docs.rs/tauri/2.11.5/tauri/struct.AppHandle.html#method.primary_monitor>
- <https://docs.rs/tauri/2.11.5/tauri/struct.AppHandle.html#method.cursor_position>

`AppHandle::primary_monitor` in `tauri-runtime-wry` 2.11.4 reads `main_thread.window_target` directly. Call it from the same main-thread paths as `present_overlay` (tray / `run_on_main_thread` ticker). `WebviewWindow::primary_monitor` goes through the dispatcher channel.

### `Monitor` fields (all physical)

```rust
// tauri 2.11.5 — tauri::window::Monitor
pub fn name(&self) -> Option<&String>
pub fn size(&self) -> &PhysicalSize<u32>           // full resolution (rcMonitor)
pub fn position(&self) -> &PhysicalPosition<i32>   // top-left of full monitor in the virtual desktop
pub fn work_area(&self) -> &PhysicalRect<i32, u32> // usable rect (excludes taskbar/dock)
pub fn scale_factor(&self) -> f64
```

```rust
// PhysicalRect — crate root in 2.11.5
pub struct PhysicalRect<P, S> {
    pub position: PhysicalPosition<P>, // i32
    pub size: PhysicalSize<S>,         // u32
}
```

| Field | Space | Meaning |
| --- | --- | --- |
| `size()` | Physical pixels | Full monitor resolution. Includes taskbar. **Do not dock to this.** |
| `position()` | Physical, virtual desktop | Top-left of the **full** monitor. Can be negative (monitor left/above origin). |
| `work_area()` | Physical rect | Usable area **excluding taskbars and docks**. Dock to this. |
| `scale_factor()` | dimensionless | Logical ↔ physical for **this** monitor. |

JS docs (same runtime fields, camelCase) state work area is “the monitor area excluding taskbars and docks” **in physical pixels**:

- <https://v2.tauri.app/reference/javascript/api/namespacewindow/#monitor>
- Rust Monitor: <https://docs.rs/tauri/2.11.5/tauri/window/struct.Monitor.html>
- PhysicalRect: <https://docs.rs/tauri/2.11.5/tauri/struct.PhysicalRect.html>
- Runtime struct: <https://docs.rs/tauri-runtime/2.11.3/tauri_runtime/monitor/struct.Monitor.html>

Config `width`/`height`/`x`/`y` are **logical** pixels. Monitor geometry is **physical**. Do not subtract 480 from `work_area.size.width` without converting.

- WindowConfig width: “The window width in **logical** pixels.” <https://v2.tauri.app/reference/config/#width>
- Same for `x` / `y`: <https://v2.tauri.app/reference/config/#x>

### Physical vs logical

From `dpi` 0.1.2 (what Tauri 2.11 re-exports):

- **Physical** = device pixels on the virtual desktop.
- **Logical** = physical / `scale_factor`.
- `PhysicalPosition::to_logical(scale)` / `LogicalPosition::to_physical(scale)`.
- `Position` enum: `Physical(PhysicalPosition<i32>)` or `Logical(LogicalPosition<f64>)`.
- Do **not** `as i32` on floats; `Pixel` conversions round.

Sources:

- <https://docs.rs/dpi/0.1.2/dpi/index.html>
- <https://docs.rs/dpi/0.1.2/dpi/struct.PhysicalPosition.html>
- <https://docs.rs/dpi/0.1.2/dpi/enum.Position.html>
- Conversion source: <https://docs.rs/dpi/0.1.2/src/dpi/lib.rs.html>

### Where `work_area` actually comes from (not tao, not winit)

tao 0.35.3 `MonitorHandle` only exposes `name`, `size`, `position`, `scale_factor`, `video_modes`. No work area.

- <https://github.com/tauri-apps/tao/blob/3c2b4447/src/monitor.rs>

Tauri fills it when converting a tao handle:

```rust
// tauri-runtime-wry 2.11.4
work_area: monitor.0.work_area(),  // MonitorExt, not tao
```

<https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/lib.rs>

**Windows** (`GetMonitorInfoW` → `MONITORINFO.rcWork`), already physical virtual-screen coords:

```rust
// crates/tauri-runtime-wry/src/monitor/windows.rs @ 2.11.4
PhysicalRect {
    size: PhysicalSize::new(
        (monitor_info.rcWork.right - monitor_info.rcWork.left) as u32,
        (monitor_info.rcWork.bottom - monitor_info.rcWork.top) as u32,
    ),
    position: PhysicalPosition::new(monitor_info.rcWork.left, monitor_info.rcWork.top),
}
```

- Source: <https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/monitor/windows.rs>
- MSDN `rcWork`: work area in **virtual-screen coordinates**; secondary monitors may be **negative**. <https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfo>

If `GetMonitorInfoW` fails, Tauri falls back to full `size()` + `position()` (taskbar not excluded).

**macOS:** `NSScreen.visibleFrame`, converted to physical; Y is flipped from Cocoa. 2.11.4 fixed work-area Y (`tauri-runtime-wry` 2.11.4 changelog). <https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/monitor/macos.rs>

**Linux:** GDK workarea was wrongly returned as logical-inside-`PhysicalRect` until **2.11.4**. This lockfile already includes that fix. Aside is Windows-first; do not treat Linux as verified.

Mobile: `work_area` = full `size`/`position` (unsupported). Irrelevant here.

---

## 2. `set_position`: coordinate space, origin, multi-monitor

### API (2.11.5)

```rust
// WebviewWindow / Window
pub fn set_position<Pos: Into<Position>>(&self, position: Pos) -> Result<()>
```

JS wording (same runtime call): **“Sets the window outer position.”** Accepts `LogicalPosition | PhysicalPosition | Position`.

- Rust: <https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html#method.set_position>
- JS: <https://v2.tauri.app/reference/javascript/api/namespacewindow/#setposition>

Runtime maps it to tao **`set_outer_position`**, not inner/client origin:

```rust
// tauri-runtime-wry 2.11.4
WindowMessage::SetPosition(position) => {
    window.set_outer_position(PositionWrapper::from(position).0)
}
```

<https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/lib.rs>

tao 0.35.3:

> Returns / sets the position of the **top-left hand corner of the window** relative to the **top-left hand corner of the desktop**.  
> The desktop origin is the top-left of the monitor at the top-left of the virtual desktop (on Windows/macOS that is typically the primary’s top-left, which may not be `(0,0)` if a monitor sits left/above).  
> **Coordinates can be negative.**  
> Wayland: unsupported (no global coordinate system).

- <https://docs.rs/tao/0.35.3/tao/window/struct.Window.html#method.outer_position>
- <https://docs.rs/tao/0.35.3/tao/window/struct.Window.html#method.set_outer_position>

`outer_position()` / `inner_position()` return **`PhysicalPosition<i32>`** in that same desktop space. <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html#method.outer_position>

For this overlay (`decorations: false`, `shadow: false`), inner ≈ outer. Still **set outer** and measure with **`outer_size()`** (physical), because that is what `set_position` moves.

### What `set_position` expects

`Pos: Into<Position>`. Both work:

- `PhysicalPosition::new(x, y)` → used as-is. **This is the right type** when `x,y` come from `work_area()`.
- `LogicalPosition::new(x, y)` → converted to physical with the **window’s current** `scale_factor()`, which is the **source** monitor, not the destination. Wrong on mixed-DPI.

`From<PhysicalPosition<P>> for Position` exists in dpi 0.1.2, so `window.set_position(PhysicalPosition::new(x, y))` compiles.

### Origin and negative coords

Origin = virtual desktop top-left, **not** “this monitor’s top-left,” **not** work-area origin.

- Primary often has `monitor.position() == (0, 0)`, but a left-side display is negative X.
- Taskbar on the left/top: `work_area.position` is **inset** from `monitor.position()`.
- Pass `work_area.position.x` / `.y` (already virtual-desktop physical). Do not add `monitor.position()` again.

`AppHandle::cursor_position()` is documented the same way (physical, desktop origin, may be negative). <https://docs.rs/tauri/2.11.5/tauri/struct.AppHandle.html#method.cursor_position>

---

## 3. Computing x,y for a 480×420 overlay on the work area

Overlay logical size is 480×420 (`tauri.conf.json`). Convert with the **target** monitor’s scale:

```text
scale = monitor.scale_factor()
ow = LogicalSize::new(480.0, 420.0).to_physical::<u32>(scale).width   // or window.outer_size() if already on this monitor
oh = LogicalSize::new(480.0, 420.0).to_physical::<u32>(scale).height

wa = monitor.work_area()
wx, wy = wa.position.x, wa.position.y
ww, wh = wa.size.width as i32, wa.size.height as i32
ow, oh = ow as i32, oh as i32
```

v0 stages (flush to work-area edges; inset is a product choice, default 0):

| Stage | x | y |
| --- | --- | --- |
| `right` | `wx + ww - ow` | `wy + (wh - oh) / 2` |
| `left` | `wx` | `wy + (wh - oh) / 2` |
| `bottomRight` | `wx + ww - ow` | `wy + wh - oh` |
| `bottomLeft` | `wx` | `wy + wh - oh` |

Then:

```rust
window.set_position(PhysicalPosition::new(x, y))?;
```

Notes:

- `right` / `left` vertical centering is a product default (“from the wings”). Corners sit on the bottom of the **work area**, so they sit above the taskbar when the bar is at the bottom.
- Do **not** use `monitor.size()` / `monitor.position()` or the overlay sits under/over the taskbar.
- If `ow > ww` or `oh > wh` (tiny work area / huge scale), clamp so the window stays inside `work_area` (Tauri already clamps **new** windows to work area at create time in wry; `set_position` does not).
- Prefer `LogicalSize(480, 420).to_physical(target.scale_factor())` over `window.outer_size()` while the HWND still lives on another DPI. After a successful move, `outer_size()` should match.
- `dpi` warns: do not truncate floats with `as`; `to_physical` rounds.

Do **not** call `window.center()` for this slice — that is work-area **center**, which is today’s `"center": true` behavior.

---

## 4. Which monitor? What this repo does today

### Verdict for v0

Use **`WebviewWindow::primary_monitor()`** (or `AppHandle::primary_monitor()` on the main thread). Dock to **`work_area()`** of that monitor.

Do **not** use `current_monitor()` for the first show of a hidden overlay.

### Why `current_monitor` is the wrong question here

Docs: “Returns the monitor on which the window currently resides. Returns `None` if current monitor can’t be detected.”

On Windows, tao implements that as `MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)`:

```rust
pub fn current_monitor(hwnd: HWND) -> MonitorHandle {
    let hmonitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    MonitorHandle::new(hmonitor)
}
```

<https://github.com/tauri-apps/tao/blob/3c2b4447/src/platform_impl/windows/monitor.rs>

Hidden windows still have an HWND and a last position. This repo creates `"main"` with `"center": true` then `hide()`. So `current_monitor()` will usually return **whatever display the window was centered on at startup** (typically primary), not “the monitor the user is using now.” `MONITOR_DEFAULTTONEAREST` also means a weird/off-desktop rect still yields *some* monitor rather than `None`. First-party commentary already treats `MonitorFromWindow` as unreliable for some window states (maximized / wrong monitor). <https://github.com/tauri-apps/tao/pull/472>

### Better “relevant monitor” options (still 2.11.5)

| Policy | API | When |
| --- | --- | --- |
| **v0: primary** | `window.primary_monitor()` | Deterministic. Matches `"center": true`. Good for Pomodoro/tray until there is a reason to follow the cursor. |
| Follow the user | `app.cursor_position()` then `app.monitor_from_point(x, y)` | Tray click / “appear beside me.” On Windows, cursor is physical; pass those coords. Cross-platform `monitor_from_point` historically mixed logical/physical (Windows physical, macOS was logical). <https://github.com/tauri-apps/tauri/issues/12676> Aside is Windows-first; still prefer primary for v0. |
| Explicit list | `available_monitors()` | Later settings / “this display.” |

Fallback if `primary_monitor()` is `None`: `available_monitors()?.into_iter().next()`, else skip move and keep create-time center.

### What this repo currently does

| Location | Behavior |
| --- | --- |
| `src-tauri/tauri.conf.json` | `"center": true`, `"visible": false`, 480×420 logical. No `x`/`y`. |
| `present_overlay` | click-through + `show()`. **No move.** |
| `hide_overlay` | `hide()` only. Last position is whatever `center` (or a later move) left. |
| `start_appearance` | `present_overlay` then `appearance://start`. No stage, no coords. |
| `src/appearance/events.ts` | Zod start payload: `appearanceId`, `characterId`, `trigger`. No `stage`. |
| `src-tauri/capabilities/default.json` | Rust `set_position` does **not** need ACL. JS `setPosition` would. |

Older architecture notes mention `move_overlay_by` / `show_overlay` commands. Those **are not in the tree**. Grep of `src-tauri` + frontend finds **no** `set_position` / `work_area` / `current_monitor` usage. Placement is still “centered at create, then hide/show in place.”

`AppHandle::primary_monitor` exists without touching the overlay. That is the right lookup for a tray-owned hidden window.

---

## 5. Mixed-DPI: stay in physical pixels

**Yes:** compute and `set_position` in **physical** using `work_area()` (already physical) and the **target** `scale_factor()`.

Why:

1. `Monitor.size` / `position` / `work_area` are physical. Official JS docs: convert with `scaleFactor` only if you need logical (window **creation** `x`/`y` are logical). Rust `set_position(PhysicalPosition)` skips that conversion.
2. `LogicalPosition` into `set_position` is converted with the **current window** scale. A hidden overlay still sitting on a 100% primary, moved with logical coords derived from a 150% secondary, will land in the wrong place.
3. Crossing DPI boundaries can fire `WM_DPICHANGED` and change physical `outer_size` while logical 480×420 stays. Computing expected physical size from the **destination** scale before the move matches that. Re-read `outer_size()` after show if you need to confirm.
4. `tauri-runtime-wry` 2.11.4 includes “Fix initial window position when positioning it to another monitor” (`#15250`). Runtime move via `set_outer_position` is the supported path; do not invent a second coordinate system.

Single-monitor 100% DPI: physical ≈ logical and this still works.

Do not mix: `work_area` physical minus `480` logical, or `set_position(LogicalPosition)` built from physical work-area numbers.

---

## 6. Gotchas: alwaysOnTop, skipTaskbar, transparent, decorations:false

These flags do **not** block `set_position`. They do affect *when* and *how* you move.

1. **Move while hidden, then show.** `present_overlay` currently shows in place (center). If you `show()` then `set_position()`, the overlay can flash in the center. Order: compute → `set_position` → existing click-through → `show()` → then `appearance://start`.
2. **Hidden HWND is still positionable.** Windows tracks `WINDOWPLACEMENT` while hidden. No need to show first.
3. **alwaysOnTop.** tao `set_outer_position` is a move of the outer frame. Do not call `set_always_on_top` as part of placement. Avoid `set_focus()` (config is `focus: false`; see tray lifecycle note).
4. **skipTaskbar.** Unrelated to coordinates. Keep it.
5. **transparent + decorations:false + shadow:false.** Overlay stack already chosen. Layered/`WS_EX_TRANSPARENT` click-through (`set_ignore_cursor_events`) is independent of `SetWindowPos` as long as you only change x/y. Re-assert click-through after show if a Windows build drops it (see `Docs/architecture/tauri-2-tray-events-lifecycle.md` §5).
6. **`set_position` un-maximizes** if maximized (tao docs). Overlay is not maximizable; ignore.
7. **Wayland:** `set_outer_position` unsupported. Aside is Windows-first.
8. **macOS:** wry comments that `with_position` is content origin; they call `set_outer_position` for precise placement. Rust `set_position` already maps there. Frameless overlay should match.
9. **Do not toggle decorations/transparency** to move. Unnecessary.
10. **First-frame flash.** Keep `visible: false` until positioned. Transparent + `shadow: false` already set. Ready handshake still matters so Three.js is not painted at the old center.
11. **ACL.** Rust placement needs no new capability. Do not add `core:window:allow-set-position` unless JS starts moving the overlay (it should not; ADR-008).
12. **Linux work_area** was logical-in-a-physical-type before 2.11.4. Locked wry is 2.11.4. Still Windows-first.

---

## 7. Existing placement code in this repo

**None.** No overlay bounds helper, no stage enum, no monitor query.

Touched surfaces for a later implementation (do not implement in this research pass):

- `src-tauri/src/lib.rs` — `present_overlay` / `start_appearance`
- `src-tauri/tauri.conf.json` — keep 480×420; `"center": true` becomes harmless once every Appearance moves before show
- `src/appearance/events.ts` — add `stage` when the engine emits it
- ADR-006 already allows moving the small overlay: `Docs/architecture/ARCHITECTURE_DECISIONS.md`

A standalone ADR is **not** required: physical `work_area` + `PhysicalPosition` is the 2.11.5 API as designed, not a surprising trade-off. Record monitor policy (primary vs cursor) in the Appearance start notes / glossary when it is locked.

---

## Recommended API calls for this slice

Main-thread, on the existing `"main"` `WebviewWindow`, **before** `show()`:

```rust
use tauri::{LogicalSize, PhysicalPosition, Size};

let window = app.get_webview_window("main")?;
let monitor = window
    .primary_monitor()?
    .or_else(|| window.available_monitors().ok()?.into_iter().next())?;

let work = monitor.work_area();
let scale = monitor.scale_factor();
let overlay: tauri::PhysicalSize<u32> =
    LogicalSize::new(480.0, 420.0).to_physical(scale);

// stage → x, y from work.position / work.size and overlay (table in §3)

window.set_position(PhysicalPosition::new(x, y))?;
// then existing: set_ignore_cursor_events(true); show(); emit appearance://start
```

Equivalent lookup without using the HWND: `app.primary_monitor()?`.

Do **not**: `current_monitor()`, `set_position(LogicalPosition{…})` from work-area numbers, `monitor.size()` for docking, or `window.center()`.

---

## Primary sources (version-pinned)

- Tauri 2.11.5 Window / Monitor / set_position: <https://docs.rs/tauri/2.11.5/tauri/window/struct.Window.html>
- Tauri 2.11.5 Monitor: <https://docs.rs/tauri/2.11.5/tauri/window/struct.Monitor.html>
- Tauri 2.11.5 WebviewWindow: <https://docs.rs/tauri/2.11.5/tauri/webview/struct.WebviewWindow.html>
- Tauri 2.11.5 AppHandle monitors / cursor: <https://docs.rs/tauri/2.11.5/tauri/struct.AppHandle.html>
- tauri-runtime 2.11.3 Monitor: <https://docs.rs/tauri-runtime/2.11.3/tauri_runtime/monitor/struct.Monitor.html>
- wry 2.11.4 MonitorExt + Windows `rcWork`: <https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/monitor/windows.rs>
- wry 2.11.4 `set_position` → `set_outer_position`: <https://github.com/tauri-apps/tauri/blob/tauri-runtime-wry-v2.11.4/crates/tauri-runtime-wry/src/lib.rs>
- tao 0.35.3 MonitorHandle (no work_area): <https://github.com/tauri-apps/tao/blob/3c2b4447/src/monitor.rs>
- tao 0.35.3 `current_monitor` = `MonitorFromWindow`: <https://github.com/tauri-apps/tao/blob/3c2b4447/src/platform_impl/windows/monitor.rs>
- tao 0.35.3 outer position: <https://docs.rs/tao/0.35.3/tao/window/struct.Window.html#method.set_outer_position>
- dpi 0.1.2: <https://docs.rs/dpi/0.1.2/dpi/index.html>
- JS Monitor.workArea (physical, excludes taskbar): <https://v2.tauri.app/reference/javascript/api/namespacewindow/#monitor>
- WindowConfig logical width: <https://v2.tauri.app/reference/config/#width>
- MSDN MONITORINFO.rcWork: <https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-monitorinfo>
- wry 2.11.4 work-area / position fixes: <https://v2.tauri.app/release/tauri-runtime-wry/>
