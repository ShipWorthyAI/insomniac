//! The cursor and idle time the engine works with.

#[cfg(target_os = "macos")]
pub use insomniac_core::{idle::SystemIdle, mouse::SystemMouse};

#[cfg(not(target_os = "macos"))]
pub use stand_in::{SystemIdle, SystemMouse};

/// An in-memory cursor for other hosts, so the C ABI and the Blood code that calls it can be
/// tested there. No released archive contains it: the app is macOS-only.
#[cfg(not(target_os = "macos"))]
mod stand_in {
    use std::error::Error;

    use insomniac_core::blink::{MouseApi, Point, Rect};
    use insomniac_core::idle::IdleApi;

    pub struct SystemMouse {
        position: Point,
    }

    impl SystemMouse {
        pub fn new() -> Self {
            Self {
                position: Point { x: 50.0, y: 50.0 },
            }
        }
    }

    impl MouseApi for SystemMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn Error>> {
            Ok(self.position)
        }

        fn move_to(&mut self, point: Point) -> Result<(), Box<dyn Error>> {
            self.position = point;
            Ok(())
        }

        fn get_bounds(&self, _point: Point) -> Rect {
            Rect {
                min_x: 0.0,
                min_y: 0.0,
                max_x: 100.0,
                max_y: 100.0,
            }
        }
    }

    pub struct SystemIdle;

    impl SystemIdle {
        pub fn new() -> Self {
            Self
        }
    }

    impl IdleApi for SystemIdle {
        fn seconds_since_last_input(&self) -> f64 {
            f64::INFINITY
        }
    }
}
