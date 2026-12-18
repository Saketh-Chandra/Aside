use tauri::{LogicalSize, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::appearance::Stage;

/// Logical overlay size from `tauri.conf.json` (`width` / `height`).
pub const OVERLAY_LOGICAL_WIDTH: f64 = 480.0;
pub const OVERLAY_LOGICAL_HEIGHT: f64 = 420.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Placement {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
}

/// Shrink `outer` so it fits in `work`, preserving aspect ratio.
///
/// `outer` and `work` are the same pixels. A size that is already inside is unchanged.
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

/// Position `outer` on `stage` and keep the whole rectangle inside `work`.
///
/// Callers must pass the window's actual outer size in the same pixels as `work`
/// (both are physical screen pixels, which is what `set_position` uses). Estimating
/// that size as logical 480×420 times the monitor scale does not match the window
/// on a high-DPI or small display: the extra height pins the origin to the top,
/// and a size larger than the work area clamps to the top-left while the Character
/// is drawn on the right of the canvas.
fn placement_for(stage: Stage, work: WorkArea, outer: PhysicalSize<u32>) -> Placement {
    let size = fit_inside(work, outer);
    Placement {
        position: overlay_origin(stage, work, size),
        size,
    }
}

fn window_outer_size(window: &WebviewWindow, scale_factor: f64) -> PhysicalSize<u32> {
    match window.outer_size() {
        Ok(size) if size.width > 0 && size.height > 0 => size,
        _ => LogicalSize::new(OVERLAY_LOGICAL_WIDTH, OVERLAY_LOGICAL_HEIGHT)
            .to_physical(scale_factor),
    }
}

pub fn place_on_stage(window: &WebviewWindow, stage: Stage) -> tauri::Result<()> {
    let Some(monitor) = window.primary_monitor()?.or_else(|| {
        window
            .available_monitors()
            .ok()
            .and_then(|monitors| monitors.into_iter().next())
    }) else {
        return Ok(());
    };

    let work_area = monitor.work_area();
    let work = WorkArea {
        x: work_area.position.x,
        y: work_area.position.y,
        width: work_area.size.width,
        height: work_area.size.height,
    };
    // `outer_size` and `work_area` are both physical screen pixels. Position
    // that real size; do not subtract logical × scale from the work area.
    let measured = window_outer_size(window, monitor.scale_factor());
    let placement = placement_for(stage, work, measured);
    if placement.size != measured {
        window.set_size(placement.size)?;
    }
    window.set_position(placement.position)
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

    fn rect_inside(work: WorkArea, placement: Placement) -> bool {
        let right = placement.position.x + placement.size.width as i32;
        let bottom = placement.position.y + placement.size.height as i32;
        placement.position.x >= work.x
            && placement.position.y >= work.y
            && right <= work.x + work.width as i32
            && bottom <= work.y + work.height as i32
    }

    #[test]
    fn fitting_outer_size_docks_like_overlay_origin() {
        for stage in Stage::ALL {
            let placement = placement_for(stage, PRIMARY, OVERLAY);
            assert_eq!(placement.size, OVERLAY);
            assert_eq!(placement.position, overlay_origin(stage, PRIMARY, OVERLAY));
            assert!(rect_inside(PRIMARY, placement));
        }
    }

    #[test]
    fn right_stage_positions_the_outer_size_not_the_scaled_logical_size() {
        // 2× logical 480×420 is 960×840, taller than this work area, so the old
        // estimate pins the window to the top. The window's real outer size is
        // still 480×420. Stage::Right has to use that size, flush right and
        // vertically centered, with the whole window inside the work area.
        let work = WorkArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 680,
        };
        let scaled =
            LogicalSize::new(OVERLAY_LOGICAL_WIDTH, OVERLAY_LOGICAL_HEIGHT).to_physical::<u32>(2.0);
        assert!(scaled.height as i32 > work.height as i32);
        assert_eq!(overlay_origin(Stage::Right, work, scaled).y, work.y);

        let actual = PhysicalSize::new(480, 420);
        let placement = placement_for(Stage::Right, work, actual);
        assert_eq!(placement.size, actual);
        assert_eq!(
            placement.position,
            PhysicalPosition::new(1280 - 480, (680 - 420) / 2)
        );
        assert!(placement.position.y > work.y);
        assert!(rect_inside(work, placement));
    }

    #[test]
    fn stage_right_shrinks_an_outer_size_larger_than_the_work_area() {
        // Clamping the origin to the top-left leaves the right side of the
        // canvas — where the Character stands — off the work area.
        let work = WorkArea {
            x: 10,
            y: 20,
            width: 500,
            height: 400,
        };
        let outer = PhysicalSize::new(960, 840);
        assert_eq!(
            overlay_origin(Stage::Right, work, outer),
            PhysicalPosition::new(10, 20)
        );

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
        assert_eq!(overlay_origin(Stage::Right, work, outer).y, work.y);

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
}
