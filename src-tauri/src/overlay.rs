use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalSize, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::appearance::Stage;

/// Logical overlay size from `tauri.conf.json` (`width` / `height`).
pub const OVERLAY_LOGICAL_WIDTH: f64 = 480.0;
pub const OVERLAY_LOGICAL_HEIGHT: f64 = 420.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DisplayMode {
    #[default]
    Primary,
    Cursor,
    Specific,
}

impl DisplayMode {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "primary" => Ok(Self::Primary),
            "cursor" | "follow" | "follow-cursor" => Ok(Self::Cursor),
            "specific" | "pinned" => Ok(Self::Specific),
            _ => Err("Display mode must be primary, cursor, or specific.".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Pure snapshot of one connected Display in physical virtual-desktop pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    /// 1-based index in the deterministic list (primary first, then left-to-right).
    pub index: usize,
    /// Composite key surviving ordinary dock/undock cycles better than index or name alone.
    pub key: String,
    /// OS-reported monitor name (e.g. `\\.\DISPLAY1` or `Built-in Retina Display`).
    pub name: String,
    /// Human-readable label for Settings and CLI output.
    pub label: String,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub work_area: WorkArea,
    pub scale_factor: f64,
    pub scale_percent: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub position: PhysicalPosition<i32>,
    pub size: PhysicalSize<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedDisplay {
    pub display: DisplayInfo,
    pub fell_back_from_missing_pin: bool,
    pub used_override: bool,
}

pub fn scale_percent(scale_factor: f64) -> u32 {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        (scale_factor * 100.0).round() as u32
    } else {
        100
    }
}

pub fn make_display_key(
    name: &str,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale_factor: f64,
) -> String {
    let clean_name = name.trim().replace('|', " ");
    format!(
        "{clean_name}|{x},{y}|{width}x{height}|{}",
        scale_percent(scale_factor)
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedDisplayKey<'a> {
    name: &'a str,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale_pct: u32,
}

fn parse_display_key(key: &str) -> Option<ParsedDisplayKey<'_>> {
    let mut parts = key.trim().split('|');
    let name = parts.next()?;
    let origin = parts.next()?;
    let size = parts.next()?;
    let pct = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let (xs, ys) = origin.split_once(',')?;
    let (ws, hs) = size.split_once('x')?;
    Some(ParsedDisplayKey {
        name,
        x: xs.parse().ok()?,
        y: ys.parse().ok()?,
        width: ws.parse().ok()?,
        height: hs.parse().ok()?,
        scale_pct: pct.parse().ok()?,
    })
}

fn display_label(
    index: usize,
    is_primary: bool,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale_pct: u32,
    primary_origin: Option<(i32, i32)>,
) -> String {
    let role = if is_primary {
        "Primary"
    } else if let Some((px, py)) = primary_origin {
        if x < px {
            "Left"
        } else if x > px {
            "Right"
        } else if y < py {
            "Above"
        } else if y > py {
            "Below"
        } else {
            "Secondary"
        }
    } else {
        "Secondary"
    };
    format!("Display {index} · {role} ({width}×{height} @ {scale_pct}%)")
}

/// Build a deterministically ordered list of `DisplayInfo` (primary first, then
/// left-to-right, top-to-bottom).
pub fn build_display_list(raw: Vec<DisplayInfo>) -> Vec<DisplayInfo> {
    let mut displays = raw;
    displays.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.x.cmp(&b.x))
            .then_with(|| a.y.cmp(&b.y))
            .then_with(|| a.name.cmp(&b.name))
    });
    let primary_origin = displays
        .iter()
        .find(|d| d.is_primary)
        .map(|d| (d.x, d.y));
    for (i, display) in displays.iter_mut().enumerate() {
        let index = i + 1;
        display.index = index;
        display.scale_percent = scale_percent(display.scale_factor);
        display.key = make_display_key(
            &display.name,
            display.x,
            display.y,
            display.width,
            display.height,
            display.scale_factor,
        );
        display.label = display_label(
            index,
            display.is_primary,
            display.x,
            display.y,
            display.width,
            display.height,
            display.scale_percent,
            primary_origin,
        );
    }
    displays
}

/// Match a saved composite key (or raw OS monitor name) against connected Displays.
pub fn resolve_specific_display<'a>(
    displays: &'a [DisplayInfo],
    target: &str,
) -> Option<&'a DisplayInfo> {
    let target = target.trim();
    if target.is_empty() {
        return None;
    }

    // 1. Exact composite key match.
    if let Some(exact) = displays.iter().find(|d| d.key == target) {
        return Some(exact);
    }

    // 2. Structured composite key fallback (handles dock/undock origin or scale shifts).
    if let Some(parsed) = parse_display_key(target) {
        if !parsed.name.is_empty() {
            let name_matches: Vec<&DisplayInfo> = displays
                .iter()
                .filter(|d| d.name.trim() == parsed.name)
                .collect();
            if name_matches.len() == 1 {
                return Some(name_matches[0]);
            }
            if name_matches.len() > 1 {
                if let Some(hit) = name_matches.iter().find(|d| {
                    d.x == parsed.x
                        && d.y == parsed.y
                        && d.width == parsed.width
                        && d.height == parsed.height
                        && d.scale_percent == parsed.scale_pct
                }) {
                    return Some(*hit);
                }
                if let Some(hit) = name_matches.iter().find(|d| {
                    d.width == parsed.width
                        && d.height == parsed.height
                        && d.scale_percent == parsed.scale_pct
                }) {
                    return Some(*hit);
                }
            }
        }
        // Last fallback: unique geometry + scale match if OS renamed the monitor.
        let geo_matches: Vec<&DisplayInfo> = displays
            .iter()
            .filter(|d| {
                d.x == parsed.x
                    && d.y == parsed.y
                    && d.width == parsed.width
                    && d.height == parsed.height
                    && d.scale_percent == parsed.scale_pct
            })
            .collect();
        if geo_matches.len() == 1 {
            return Some(geo_matches[0]);
        }
        return None;
    }

    // 3. Raw OS monitor name match (only when unambiguous).
    let name_matches: Vec<&DisplayInfo> = displays
        .iter()
        .filter(|d| d.name.trim().eq_ignore_ascii_case(target))
        .collect();
    if name_matches.len() == 1 {
        return Some(name_matches[0]);
    }
    None
}

/// Resolve a CLI `--display` selector: accepts a 1-based index or a composite key/name.
pub fn resolve_cli_display<'a>(
    displays: &'a [DisplayInfo],
    selector: &str,
) -> Result<&'a DisplayInfo, String> {
    let trimmed = selector.trim();
    if trimmed.is_empty() {
        return Err("Display cannot be empty. Run `aside displays` to list connected displays.".into());
    }
    if let Ok(index) = trimmed.parse::<usize>() {
        if index >= 1 {
            if let Some(found) = displays.iter().find(|d| d.index == index) {
                return Ok(found);
            }
        }
        return Err(format!(
            "Display {trimmed} is not connected ({} available). Run `aside displays` to see options.",
            displays.len()
        ));
    }
    resolve_specific_display(displays, trimmed).ok_or_else(|| {
        format!(
            "Display \"{trimmed}\" is not connected. Run `aside displays` to see available displays."
        )
    })
}

pub fn primary_display(displays: &[DisplayInfo]) -> Option<&DisplayInfo> {
    displays
        .iter()
        .find(|d| d.is_primary)
        .or_else(|| displays.first())
}

/// Geometric containment against each Display's physical rectangle.
/// Avoids Tauri 2.11's cross-platform `monitor_from_point` logical/physical quirk.
pub fn display_containing_point(
    displays: &[DisplayInfo],
    x: i32,
    y: i32,
) -> Option<&DisplayInfo> {
    displays.iter().find(|d| {
        let right = d.x.saturating_add(d.width as i32);
        let bottom = d.y.saturating_add(d.height as i32);
        x >= d.x && x < right && y >= d.y && y < bottom
    })
}

pub fn select_target_display(
    displays: &[DisplayInfo],
    mode: DisplayMode,
    pinned_key: Option<&str>,
    cursor_physical: Option<(i32, i32)>,
    override_selector: Option<&str>,
) -> Option<ResolvedDisplay> {
    if displays.is_empty() {
        return None;
    }

    if let Some(selector) = override_selector {
        if let Ok(found) = resolve_cli_display(displays, selector) {
            return Some(ResolvedDisplay {
                display: found.clone(),
                fell_back_from_missing_pin: false,
                used_override: true,
            });
        }
    }

    match mode {
        DisplayMode::Primary => primary_display(displays).map(|d| ResolvedDisplay {
            display: d.clone(),
            fell_back_from_missing_pin: false,
            used_override: false,
        }),
        DisplayMode::Cursor => {
            let found = cursor_physical
                .and_then(|(cx, cy)| display_containing_point(displays, cx, cy))
                .or_else(|| primary_display(displays));
            found.map(|d| ResolvedDisplay {
                display: d.clone(),
                fell_back_from_missing_pin: false,
                used_override: false,
            })
        }
        DisplayMode::Specific => {
            if let Some(found) = pinned_key.and_then(|key| resolve_specific_display(displays, key)) {
                return Some(ResolvedDisplay {
                    display: found.clone(),
                    fell_back_from_missing_pin: false,
                    used_override: false,
                });
            }
            primary_display(displays).map(|d| ResolvedDisplay {
                display: d.clone(),
                fell_back_from_missing_pin: true,
                used_override: false,
            })
        }
    }
}

pub fn overlay_origin(
    stage: Stage,
    work: WorkArea,
    overlay: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let wx = work.x;
    let wy = work.y;
    let ww = work.width as i32;
    let wh = work.height as i32;
    let ow = overlay.width as i32;
    let oh = overlay.height as i32;

    let unclamped_x = match stage {
        Stage::Left | Stage::BottomLeft => wx,
        Stage::Right | Stage::BottomRight => wx + ww - ow,
    };
    let unclamped_y = match stage {
        Stage::Left | Stage::Right => wy + (wh - oh) / 2,
        Stage::BottomLeft | Stage::BottomRight => wy + wh - oh,
    };

    PhysicalPosition::new(
        unclamped_x.clamp(wx, wx + (ww - ow).max(0)),
        unclamped_y.clamp(wy, wy + (wh - oh).max(0)),
    )
}

/// Expected physical outer size of the logical `480×420` overlay on a Display with
/// `scale_factor`. Using the destination scale avoids placing a 100% window onto a
/// 150% Display at 480px width and letting `WM_DPICHANGED` expand it off-edge.
pub fn expected_overlay_size(scale_factor: f64) -> PhysicalSize<u32> {
    let safe_scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    LogicalSize::new(OVERLAY_LOGICAL_WIDTH, OVERLAY_LOGICAL_HEIGHT).to_physical(safe_scale)
}

/// Shrink `outer` so it fits in `work`, preserving aspect ratio.
///
/// `outer` and `work` are the same physical pixels. A size that is already inside is unchanged.
fn fit_inside(work: WorkArea, outer: PhysicalSize<u32>) -> PhysicalSize<u32> {
    let max_w = work.width.max(1);
    let max_h = work.height.max(1);
    let ow = outer.width.max(1);
    let oh = outer.height.max(1);
    if ow <= max_w && oh <= max_h {
        return PhysicalSize::new(ow, oh);
    }

    // Height binds when the overlay is proportionally taller than the work area.
    let height_binds = (oh as u64) * (max_w as u64) >= (ow as u64) * (max_h as u64);
    if height_binds {
        let width = ((ow as u64) * (max_h as u64) / (oh as u64)).max(1) as u32;
        PhysicalSize::new(width.min(max_w), max_h)
    } else {
        let height = ((oh as u64) * (max_w as u64) / (ow as u64)).max(1) as u32;
        PhysicalSize::new(max_w, height.min(max_h))
    }
}

/// Position `target` on `stage` and keep the whole rectangle inside `work`.
pub fn placement_for(stage: Stage, work: WorkArea, target: PhysicalSize<u32>) -> Placement {
    let size = fit_inside(work, target);
    Placement {
        position: overlay_origin(stage, work, size),
        size,
    }
}

/// Query all connected Displays in physical virtual-desktop coordinates.
pub fn list_displays(app: &AppHandle) -> tauri::Result<Vec<DisplayInfo>> {
    let primary = app.primary_monitor()?;
    let monitors = app.available_monitors()?;
    let raw = monitors
        .into_iter()
        .enumerate()
        .map(|(i, monitor)| {
            let pos = monitor.position();
            let size = monitor.size();
            let wa = monitor.work_area();
            let name = monitor
                .name()
                .cloned()
                .unwrap_or_else(|| format!("Display {}", i + 1));
            let is_primary = primary.as_ref().is_some_and(|p| {
                p.position() == pos && p.size() == size && p.name() == monitor.name()
            });
            let scale_factor = monitor.scale_factor();
            DisplayInfo {
                index: i + 1,
                key: String::new(),
                name,
                label: String::new(),
                is_primary,
                x: pos.x,
                y: pos.y,
                width: size.width,
                height: size.height,
                work_area: WorkArea {
                    x: wa.position.x,
                    y: wa.position.y,
                    width: wa.size.width,
                    height: wa.size.height,
                },
                scale_factor,
                scale_percent: scale_percent(scale_factor),
            }
        })
        .collect();
    Ok(build_display_list(raw))
}

pub fn cursor_physical_position(app: &AppHandle) -> Option<(i32, i32)> {
    let pos = app.cursor_position().ok()?;
    Some((pos.x.round() as i32, pos.y.round() as i32))
}

/// Re-resolve a locked Display against the currently connected list; if it
/// disconnected mid-Appearance, fall back to the primary Display.
pub fn refresh_locked_display(
    app: &AppHandle,
    locked_key: &str,
) -> tauri::Result<Option<DisplayInfo>> {
    let displays = list_displays(app)?;
    if let Some(found) = resolve_specific_display(&displays, locked_key) {
        return Ok(Some(found.clone()));
    }
    Ok(primary_display(&displays).cloned())
}

/// Place `window` on `stage` inside `display.work_area`, sized for
/// `display.scale_factor` in physical virtual-desktop pixels.
///
/// Always operates in physical pixels so cross-DPI moves (e.g. 100% primary to
/// 150% left-hand Display) never clip Scout after `WM_DPICHANGED`.
pub fn place_on_display(
    window: &WebviewWindow,
    stage: Stage,
    display: &DisplayInfo,
) -> tauri::Result<Placement> {
    let target_size = expected_overlay_size(display.scale_factor);
    let desired = placement_for(stage, display.work_area, target_size);

    let current_size = window.outer_size().ok();
    if current_size != Some(desired.size) {
        window.set_size(desired.size)?;
    }
    window.set_position(desired.position)?;

    // Re-check after moving across a DPI boundary: Windows may synchronously
    // adjust outer size on `WM_DPICHANGED`, which can shift the right/bottom edge.
    let actual_size = window.outer_size().ok().unwrap_or(desired.size);
    let actual_pos = window.outer_position().ok().unwrap_or(desired.position);
    let settled = placement_for(stage, display.work_area, actual_size);
    if settled.size != actual_size {
        window.set_size(settled.size)?;
    }
    if settled.position != actual_pos {
        window.set_position(settled.position)?;
    }
    Ok(settled)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMARY: WorkArea = WorkArea {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
    };
    const OVERLAY: PhysicalSize<u32> = PhysicalSize {
        width: 480,
        height: 420,
    };

    fn make_display(
        name: &str,
        is_primary: bool,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        scale_factor: f64,
        taskbar_bottom: u32,
    ) -> DisplayInfo {
        DisplayInfo {
            index: 0,
            key: String::new(),
            name: name.to_string(),
            label: String::new(),
            is_primary,
            x,
            y,
            width,
            height,
            work_area: WorkArea {
                x,
                y,
                width,
                height: height.saturating_sub(taskbar_bottom),
            },
            scale_factor,
            scale_percent: scale_percent(scale_factor),
        }
    }

    fn rect_inside(work: WorkArea, placement: Placement) -> bool {
        let right = placement.position.x + placement.size.width as i32;
        let bottom = placement.position.y + placement.size.height as i32;
        placement.position.x >= work.x
            && placement.position.y >= work.y
            && right <= work.x + work.width as i32
            && bottom <= work.y + work.height as i32
    }

    #[test]
    fn docks_flush_to_the_work_area() {
        assert_eq!(
            overlay_origin(Stage::Right, PRIMARY, OVERLAY),
            PhysicalPosition::new(1440, 310)
        );
        assert_eq!(
            overlay_origin(Stage::Left, PRIMARY, OVERLAY),
            PhysicalPosition::new(0, 310)
        );
        assert_eq!(
            overlay_origin(Stage::BottomRight, PRIMARY, OVERLAY),
            PhysicalPosition::new(1440, 620)
        );
        assert_eq!(
            overlay_origin(Stage::BottomLeft, PRIMARY, OVERLAY),
            PhysicalPosition::new(0, 620)
        );
    }

    #[test]
    fn uses_work_area_origin_on_a_left_hand_monitor() {
        let work = WorkArea {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(
            overlay_origin(Stage::Left, work, OVERLAY),
            PhysicalPosition::new(-1920, 310)
        );
        assert_eq!(
            overlay_origin(Stage::Right, work, OVERLAY),
            PhysicalPosition::new(-480, 310)
        );
    }

    #[test]
    fn left_hand_150_percent_display_with_vertical_offset_fits_without_clipping() {
        // Exact Studio capture regression scenario:
        // Left secondary display at 150% scaling, negative X origin, vertical offset.
        let left_150 = make_display("\\\\.\\DISPLAY2", false, -1920, -240, 1920, 1080, 1.5, 60);
        let target_size = expected_overlay_size(left_150.scale_factor);
        assert_eq!(target_size, PhysicalSize::new(720, 630));

        for stage in Stage::ALL {
            let placement = placement_for(stage, left_150.work_area, target_size);
            assert_eq!(placement.size, PhysicalSize::new(720, 630));
            assert!(rect_inside(left_150.work_area, placement));
        }

        let right = placement_for(Stage::Right, left_150.work_area, target_size);
        // Flush right edge of left display (-1920 + 1920 = 0), never spilling onto primary.
        assert_eq!(right.position.x + right.size.width as i32, 0);
        assert_eq!(right.position.x, -720);
        assert_eq!(right.position.y, -240 + (1020 - 630) / 2);

        let bottom_right = placement_for(Stage::BottomRight, left_150.work_area, target_size);
        assert_eq!(bottom_right.position.x + bottom_right.size.width as i32, 0);
        assert_eq!(
            bottom_right.position.y + bottom_right.size.height as i32,
            -240 + 1020
        );
    }

    #[test]
    fn respects_a_left_taskbar_inset() {
        let work = WorkArea {
            x: 48,
            y: 0,
            width: 1872,
            height: 1080,
        };
        assert_eq!(
            overlay_origin(Stage::Left, work, OVERLAY),
            PhysicalPosition::new(48, 330)
        );
        assert_eq!(
            overlay_origin(Stage::BottomRight, work, OVERLAY),
            PhysicalPosition::new(1440, 660)
        );
    }

    #[test]
    fn clamps_when_the_overlay_is_larger_than_the_work_area() {
        let work = WorkArea {
            x: 10,
            y: 20,
            width: 200,
            height: 200,
        };
        assert_eq!(
            overlay_origin(Stage::Right, work, OVERLAY),
            PhysicalPosition::new(10, 20)
        );
        assert_eq!(
            overlay_origin(Stage::BottomLeft, work, OVERLAY),
            PhysicalPosition::new(10, 20)
        );
    }

    #[test]
    fn fitting_target_size_docks_like_overlay_origin() {
        for stage in Stage::ALL {
            let placement = placement_for(stage, PRIMARY, OVERLAY);
            assert_eq!(placement.size, OVERLAY);
            assert_eq!(placement.position, overlay_origin(stage, PRIMARY, OVERLAY));
            assert!(rect_inside(PRIMARY, placement));
        }
    }

    #[test]
    fn high_dpi_target_size_shrinks_aspect_preservingly_inside_small_work_area() {
        // On a small high-DPI work area (e.g. 2× logical 480×420 = 960×840 inside 1280×680),
        // shrinking preserves the 480:420 aspect ratio and docks flush inside the work area.
        let work = WorkArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 680,
        };
        let scaled = expected_overlay_size(2.0);
        assert_eq!(scaled, PhysicalSize::new(960, 840));

        let placement = placement_for(Stage::Right, work, scaled);
        assert!(placement.size.width <= work.width);
        assert_eq!(placement.size.height, work.height);
        assert_eq!(
            placement.position.x + placement.size.width as i32,
            work.x + work.width as i32
        );
        assert!(rect_inside(work, placement));
    }

    #[test]
    fn stage_right_shrinks_an_outer_size_larger_than_the_work_area() {
        let work = WorkArea {
            x: 10,
            y: 20,
            width: 500,
            height: 400,
        };
        let outer = PhysicalSize::new(960, 840);
        let placement = placement_for(Stage::Right, work, outer);
        assert!(placement.size.width <= work.width);
        assert!(placement.size.height <= work.height);
        assert_eq!(
            placement.position.x + placement.size.width as i32,
            work.x + work.width as i32
        );
        assert_ne!(placement.position, PhysicalPosition::new(10, 20));
        assert!(rect_inside(work, placement));
    }

    #[test]
    fn oversized_wide_window_stays_vertically_centered_on_stage_right() {
        let work = WorkArea {
            x: 0,
            y: 40,
            width: 900,
            height: 700,
        };
        let outer = PhysicalSize::new(2000, 800);
        let placement = placement_for(Stage::Right, work, outer);
        assert_eq!(placement.size, PhysicalSize::new(900, 360));
        assert_eq!(
            placement.position,
            PhysicalPosition::new(0, 40 + (700 - 360) / 2)
        );
        assert!(placement.position.y > work.y);
        assert!(rect_inside(work, placement));

        let bottom = placement_for(Stage::BottomRight, work, outer);
        assert_eq!(
            bottom.position.y + bottom.size.height as i32,
            work.y + work.height as i32
        );
        assert!(rect_inside(work, bottom));
    }

    #[test]
    fn display_list_orders_primary_first_and_labels_relative_positions() {
        let displays = build_display_list(vec![
            make_display("\\\\.\\DISPLAY2", false, -1920, -100, 1920, 1080, 1.5, 48),
            make_display("\\\\.\\DISPLAY1", true, 0, 0, 2560, 1440, 1.0, 48),
            make_display("\\\\.\\DISPLAY3", false, 2560, 0, 1920, 1080, 1.25, 48),
        ]);
        assert_eq!(displays[0].index, 1);
        assert!(displays[0].is_primary);
        assert!(displays[0].label.contains("Primary"));
        assert_eq!(displays[1].index, 2);
        assert!(displays[1].label.contains("Left"));
        assert!(displays[1].label.contains("150%"));
        assert_eq!(displays[2].index, 3);
        assert!(displays[2].label.contains("Right"));
    }

    #[test]
    fn composite_key_matches_exact_and_shifted_reconnect_and_disambiguates_identical_names() {
        let displays = build_display_list(vec![
            make_display("Dell U2723QE", true, 0, 0, 3840, 2160, 1.5, 48),
            make_display("Dell U2723QE", false, -2560, 0, 2560, 1440, 1.25, 48),
        ]);
        let left_key = displays[1].key.clone();
        assert_eq!(
            resolve_specific_display(&displays, &left_key).map(|d| d.index),
            Some(2)
        );

        // Unique monitor whose origin shifted slightly after redock still matches by name.
        let single_shifted = build_display_list(vec![
            make_display("Primary", true, 0, 0, 1920, 1080, 1.0, 48),
            make_display("Studio Left", false, -1920, 200, 1920, 1080, 1.5, 48),
        ]);
        let old_key = make_display_key("Studio Left", -1920, 0, 1920, 1080, 1.5);
        assert_eq!(
            resolve_specific_display(&single_shifted, &old_key).map(|d| d.name.as_str()),
            Some("Studio Left")
        );

        // Missing monitor does not match another unrelated monitor.
        let only_primary = build_display_list(vec![make_display(
            "Primary", true, 0, 0, 1920, 1080, 1.0, 48,
        )]);
        assert!(resolve_specific_display(&only_primary, &old_key).is_none());
    }

    #[test]
    fn cli_display_selector_accepts_index_or_key_and_fails_loudly_when_missing() {
        let displays = build_display_list(vec![
            make_display("Primary", true, 0, 0, 1920, 1080, 1.0, 48),
            make_display("Left", false, -1920, 0, 1920, 1080, 1.5, 48),
        ]);
        assert_eq!(resolve_cli_display(&displays, "2").unwrap().name, "Left");
        assert_eq!(
            resolve_cli_display(&displays, &displays[1].key)
                .unwrap()
                .name,
            "Left"
        );
        assert!(resolve_cli_display(&displays, "0").is_err());
        assert!(resolve_cli_display(&displays, "3").is_err());
        assert!(resolve_cli_display(&displays, "Missing").is_err());
    }

    #[test]
    fn cursor_lookup_and_disconnect_fallback_work_as_specified() {
        let displays = build_display_list(vec![
            make_display("Primary", true, 0, 0, 1920, 1080, 1.0, 48),
            make_display("Left", false, -1920, -120, 1920, 1080, 1.5, 48),
        ]);
        let on_left = select_target_display(
            &displays,
            DisplayMode::Cursor,
            None,
            Some((-500, 100)),
            None,
        )
        .unwrap();
        assert_eq!(on_left.display.name, "Left");
        assert!(!on_left.fell_back_from_missing_pin);

        // Outside all displays falls back to primary.
        let outside = select_target_display(
            &displays,
            DisplayMode::Cursor,
            None,
            Some((9999, 9999)),
            None,
        )
        .unwrap();
        assert_eq!(outside.display.name, "Primary");

        // Missing pinned display falls back temporarily to primary with flag set.
        let missing = select_target_display(
            &displays,
            DisplayMode::Specific,
            Some("OldDisplay|-3840,0|1920x1080|100"),
            None,
            None,
        )
        .unwrap();
        assert_eq!(missing.display.name, "Primary");
        assert!(missing.fell_back_from_missing_pin);

        // Explicit override wins over mode.
        let overridden = select_target_display(
            &displays,
            DisplayMode::Primary,
            None,
            None,
            Some("2"),
        )
        .unwrap();
        assert_eq!(overridden.display.name, "Left");
        assert!(overridden.used_override);
    }

    #[test]
    fn display_mode_parses_aliases_and_rejects_unknown_values() {
        assert_eq!(DisplayMode::parse("primary").unwrap(), DisplayMode::Primary);
        assert_eq!(DisplayMode::parse("cursor").unwrap(), DisplayMode::Cursor);
        assert_eq!(
            DisplayMode::parse("follow-cursor").unwrap(),
            DisplayMode::Cursor
        );
        assert_eq!(
            DisplayMode::parse("specific").unwrap(),
            DisplayMode::Specific
        );
        assert!(DisplayMode::parse("everywhere").is_err());
    }
}
