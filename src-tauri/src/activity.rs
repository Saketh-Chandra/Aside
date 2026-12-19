//! Time since the last keyboard or mouse input.
//!
//! Aside reads only that elapsed time. It never reads keys or positions, and
//! it does not store the value. When the platform cannot tell, this returns
//! nothing: Away is never true, and take-a-break runs on the clock.

use std::time::Duration;

/// Time since the last keyboard or mouse input, or nothing when the platform
/// cannot tell.
pub fn time_since_last_input() -> Option<Duration> {
    platform_time_since_last_input()
}

/// Elapsed milliseconds from two `GetTickCount` samples, including the 49-day wrap.
pub fn elapsed_from_ticks(now: u32, last: u32) -> Duration {
    Duration::from_millis(u64::from(now.wrapping_sub(last)))
}

#[cfg(windows)]
fn platform_time_since_last_input() -> Option<Duration> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let ok = unsafe { GetLastInputInfo(&mut info) };
    if ok == 0 {
        return None;
    }
    let now = unsafe { GetTickCount() };
    Some(elapsed_from_ticks(now, info.dwTime))
}

#[cfg(target_os = "macos")]
fn platform_time_since_last_input() -> Option<Duration> {
    // Combined session, any input event. Seconds since that event.
    const COMBINED_SESSION_STATE: u32 = 0;
    const ANY_INPUT_EVENT: u32 = 0xFFFF_FFFF;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state_id: u32, event_type: u32) -> f64;
    }

    let seconds =
        unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT) };
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    Some(Duration::from_secs_f64(seconds))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn platform_time_since_last_input() -> Option<Duration> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_elapsed_handles_the_49_day_wrap() {
        assert_eq!(
            elapsed_from_ticks(1_000, 400),
            Duration::from_millis(600)
        );
        assert_eq!(
            elapsed_from_ticks(10, u32::MAX - 5),
            Duration::from_millis(16)
        );
        assert_eq!(elapsed_from_ticks(50, 50), Duration::ZERO);
    }

    #[cfg(windows)]
    #[test]
    fn windows_reports_time_since_last_input() {
        let elapsed = time_since_last_input().expect("Windows reports last input");
        assert!(elapsed < Duration::from_secs(60 * 60 * 24 * 50));
    }
}
