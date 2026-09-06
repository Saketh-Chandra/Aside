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
    let overlay = LogicalSize::new(OVERLAY_LOGICAL_WIDTH, OVERLAY_LOGICAL_HEIGHT)
        .to_physical(monitor.scale_factor());
    window.set_position(overlay_origin(stage, work, overlay))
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
}
