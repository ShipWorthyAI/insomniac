//! macOS cursor APIs via Core Graphics.
//!
//! Moving the cursor requires the process to run in an interactive graphical
//! session. Under macOS privacy controls (Accessibility / Input Monitoring),
//! the system may block cursor warping until the user grants permission in
//! **System Settings → Privacy & Security**.
//!
//! Cursor position is read through the shared `insomniac_cg` C shim
//! (`CGEventCreate(NULL)`), via the shared C shim in `csrc/`.

use core_graphics::display::{CGDisplay, CGPoint};
use std::ffi::c_void;
use std::ptr::NonNull;

use crate::blink::{MouseApi, Point, Rect};

#[repr(C)]
struct InsomniacCGPoint {
    x: f64,
    y: f64,
}

type InsomniacCGEventRef = *mut c_void;

const INSOMNIAC_CG_ERROR_SUCCESS: i32 = 0;

#[link(name = "insomniac_cg", kind = "static")]
unsafe extern "C" {
    fn insomniac_cg_event_create() -> InsomniacCGEventRef;
    fn insomniac_cg_release(event: InsomniacCGEventRef);
    fn insomniac_cg_event_get_location(event: InsomniacCGEventRef) -> InsomniacCGPoint;
    fn insomniac_cg_display_move_cursor(point: InsomniacCGPoint) -> i32;
}

struct CgEventGuard(InsomniacCGEventRef);

impl Drop for CgEventGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                insomniac_cg_release(self.0);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseError {
    CGEventCreateFailed,
    CursorMoveFailed,
}

impl std::fmt::Display for MouseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CGEventCreateFailed => write!(f, "CGEventCreateFailed"),
            Self::CursorMoveFailed => write!(f, "CursorMoveFailed"),
        }
    }
}

impl std::error::Error for MouseError {}

pub struct SystemMouse;

impl SystemMouse {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SystemMouse {
    fn default() -> Self {
        Self::new()
    }
}

impl MouseApi for SystemMouse {
    fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
        get_cursor_position().map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    fn move_to(&mut self, point: Point) -> Result<(), Box<dyn std::error::Error>> {
        move_cursor_to(point).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    fn get_bounds(&self, point: Point) -> Rect {
        get_display_bounds_at(point)
    }
}

/// Reads the cursor via `insomniac_cg_event_create()` (`CGEventCreate(NULL)`).
pub fn get_cursor_position() -> Result<Point, MouseError> {
    unsafe {
        let event = insomniac_cg_event_create();
        let Some(event) = NonNull::new(event) else {
            return Err(MouseError::CGEventCreateFailed);
        };
        let _guard = CgEventGuard(event.as_ptr());
        let location = insomniac_cg_event_get_location(event.as_ptr());
        Ok(Point {
            x: location.x,
            y: location.y,
        })
    }
}

pub fn global_to_display_local(global: Point, display_origin: Point) -> Point {
    Point {
        x: global.x - display_origin.x,
        y: global.y - display_origin.y,
    }
}

/// Moves the cursor via `insomniac_cg_display_move_cursor` (display-local
/// conversion and `CGDisplayMoveCursorToPoint` live in the C shim).
pub fn move_cursor_to(point: Point) -> Result<(), MouseError> {
    let result = unsafe {
        insomniac_cg_display_move_cursor(InsomniacCGPoint {
            x: point.x,
            y: point.y,
        })
    };
    if result == INSOMNIAC_CG_ERROR_SUCCESS {
        Ok(())
    } else {
        Err(MouseError::CursorMoveFailed)
    }
}

pub fn get_display_bounds_at(point: Point) -> Rect {
    let cg_point = CGPoint::new(point.x, point.y);
    rect_from_cg_rect(display_for_point(cg_point).bounds())
}

fn display_for_point(point: CGPoint) -> CGDisplay {
    match CGDisplay::displays_with_point(point, 16) {
        Ok((displays, count)) if count > 0 => CGDisplay::new(displays[0]),
        _ => CGDisplay::main(),
    }
}

fn rect_from_cg_rect(bounds: core_graphics::display::CGRect) -> Rect {
    Rect {
        min_x: bounds.origin.x,
        min_y: bounds.origin.y,
        max_x: bounds.origin.x + bounds.size.width - 1.0,
        max_y: bounds.origin.y + bounds.size.height - 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_conversion() {
        let rect = rect_from_cg_rect(core_graphics::display::CGRect::new(
            &core_graphics::display::CGPoint::new(10.0, 20.0),
            &core_graphics::display::CGSize::new(100.0, 50.0),
        ));
        assert_eq!(rect.min_x, 10.0);
        assert_eq!(rect.min_y, 20.0);
        assert_eq!(rect.max_x, 109.0);
        assert_eq!(rect.max_y, 69.0);
    }

    #[test]
    fn global_to_display_local_for_secondary_display() {
        let global = Point {
            x: 1502.0,
            y: 502.0,
        };
        let origin = Point { x: 1440.0, y: 0.0 };
        let local = global_to_display_local(global, origin);
        assert_eq!(local.x, 62.0);
        assert_eq!(local.y, 502.0);
    }

    fn live_cursor_tests_enabled() -> bool {
        std::env::var("INSOMNIAC_LIVE_CURSOR")
            .ok()
            .is_some_and(|value| value == "1")
    }

    /// Documents the production read path: cursor reads use the shared C shim
    /// (`insomniac_cg_event_create` → `CGEventCreate(NULL)`), not an explicit
    /// `CGEventSource`.
    ///
    /// Opt-in only: set `INSOMNIAC_LIVE_CURSOR=1` to exercise the live CG shim.
    #[test]
    fn cursor_read_uses_null_source_c_shim() {
        if !live_cursor_tests_enabled() {
            return;
        }

        let position = get_cursor_position().expect("NULL-source shim read");
        assert!(position.x.is_finite());
        assert!(position.y.is_finite());
    }

    /// Structural guard: production cursor moves route through the shared C shim.
    #[test]
    fn move_path_uses_cg_shim_symbol() {
        let source = include_str!("mouse.rs");
        let move_fn = source
            .split("pub fn move_cursor_to")
            .nth(1)
            .and_then(|tail| tail.split("pub fn ").next())
            .expect("move_cursor_to function");
        assert!(
            move_fn.contains("insomniac_cg_display_move_cursor"),
            "move_cursor_to must call insomniac_cg_display_move_cursor"
        );
    }

    /// Opt-in only: set `INSOMNIAC_LIVE_CURSOR=1` to nudge and restore the cursor.
    #[test]
    fn cursor_move_uses_c_shim_without_accessibility_prompt() {
        if !live_cursor_tests_enabled() {
            return;
        }

        let original = get_cursor_position().expect("read cursor before move");
        let nudged = Point {
            x: original.x + 1.0,
            y: original.y + 1.0,
        };
        move_cursor_to(nudged).expect("shim move");
        let after = get_cursor_position().expect("read cursor after move");
        assert!(
            (after.x - nudged.x).abs() < 2.0 && (after.y - nudged.y).abs() < 2.0,
            "expected cursor near {nudged:?}, got {after:?}"
        );
        move_cursor_to(original).expect("restore cursor");
    }
}
