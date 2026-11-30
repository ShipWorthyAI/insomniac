use rand::{Rng, RngExt};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offset {
    pub dx: i32,
    pub dy: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlinkResult {
    pub original: Point,
    pub target: Point,
    pub offset: Offset,
    pub did_move: bool,
}

pub trait MouseApi {
    fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>>;
    fn move_to(&mut self, point: Point) -> Result<(), Box<dyn std::error::Error>>;
    fn get_bounds(&self, point: Point) -> Rect;
}

pub fn compute_offset<R: Rng + ?Sized>(rng: &mut R) -> Offset {
    let mag_x = rng.random_range(1..=2);
    let mag_y = rng.random_range(1..=2);
    let dx = if rng.random_bool(0.5) { mag_x } else { -mag_x };
    let dy = if rng.random_bool(0.5) { mag_y } else { -mag_y };
    Offset { dx, dy }
}

pub fn apply_offset(point: Point, offset: Offset) -> Point {
    Point {
        x: point.x + f64::from(offset.dx),
        y: point.y + f64::from(offset.dy),
    }
}

pub fn clamp_to_rect(point: Point, rect: Rect) -> Point {
    Point {
        x: point.x.clamp(rect.min_x, rect.max_x),
        y: point.y.clamp(rect.min_y, rect.max_y),
    }
}

pub fn perform<M: MouseApi, R: Rng + ?Sized>(
    api: &mut M,
    rng: &mut R,
    dry_run: bool,
) -> Result<BlinkResult, Box<dyn std::error::Error>> {
    let original = api.get_position()?;
    let offset = compute_offset(rng);
    let bounds = api.get_bounds(original);
    let unclamped = apply_offset(original, offset);
    let target = clamp_to_rect(unclamped, bounds);

    if !dry_run {
        api.move_to(target)?;
        api.move_to(original)?;
    }

    Ok(BlinkResult {
        original,
        target,
        offset,
        did_move: !dry_run,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    const MAIN_DISPLAY_BOUNDS: Rect = Rect {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 1439.0,
        max_y: 1079.0,
    };

    const SECONDARY_DISPLAY_BOUNDS: Rect = Rect {
        min_x: 1440.0,
        min_y: 0.0,
        max_x: 2879.0,
        max_y: 1079.0,
    };

    struct DryRunTestMouse {
        move_calls: usize,
    }

    impl MouseApi for DryRunTestMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
            Ok(Point { x: 50.0, y: 50.0 })
        }

        fn move_to(&mut self, _point: Point) -> Result<(), Box<dyn std::error::Error>> {
            self.move_calls += 1;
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

    struct LiveTestMouse {
        position: Point,
        last_move: Option<Point>,
        move_calls: usize,
    }

    impl MouseApi for LiveTestMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
            Ok(self.position)
        }

        fn move_to(&mut self, point: Point) -> Result<(), Box<dyn std::error::Error>> {
            self.move_calls += 1;
            self.last_move = Some(point);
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

    struct SecondaryTestMouse {
        position: Point,
        last_move: Option<Point>,
        first_local_move: Option<Point>,
        last_local_move: Option<Point>,
        move_calls: usize,
    }

    impl MouseApi for SecondaryTestMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
            Ok(self.position)
        }

        fn move_to(&mut self, point: Point) -> Result<(), Box<dyn std::error::Error>> {
            self.move_calls += 1;
            self.last_move = Some(point);
            let bounds = self.get_bounds(point);
            let local = crate::mouse::global_to_display_local(
                point,
                Point {
                    x: bounds.min_x,
                    y: bounds.min_y,
                },
            );
            if self.move_calls == 1 {
                self.first_local_move = Some(local);
            }
            self.last_local_move = Some(local);
            Ok(())
        }

        fn get_bounds(&self, point: Point) -> Rect {
            if point.x >= SECONDARY_DISPLAY_BOUNDS.min_x {
                SECONDARY_DISPLAY_BOUNDS
            } else {
                MAIN_DISPLAY_BOUNDS
            }
        }
    }

    #[test]
    fn compute_offset_within_range() {
        let mut rng = StdRng::seed_from_u64(12345);
        let offset = compute_offset(&mut rng);
        assert_ne!(offset.dx, 0);
        assert_ne!(offset.dy, 0);
        assert!(offset.dx.abs() <= 2);
        assert!(offset.dy.abs() <= 2);
    }

    #[test]
    fn compute_offset_distribution_properties() {
        let mut rng = StdRng::seed_from_u64(12345);

        let mut saw_dx_pos = false;
        let mut saw_dx_neg = false;
        let mut saw_dy_pos = false;
        let mut saw_dy_neg = false;
        let mut saw_dx_mag_1 = false;
        let mut saw_dx_mag_2 = false;
        let mut saw_dy_mag_1 = false;
        let mut saw_dy_mag_2 = false;

        for _ in 0..1000 {
            let offset = compute_offset(&mut rng);
            let abs_dx = offset.dx.unsigned_abs();
            let abs_dy = offset.dy.unsigned_abs();

            assert_ne!(offset.dx, 0);
            assert_ne!(offset.dy, 0);
            assert!(matches!(abs_dx, 1 | 2));
            assert!(matches!(abs_dy, 1 | 2));

            if offset.dx > 0 {
                saw_dx_pos = true;
            }
            if offset.dx < 0 {
                saw_dx_neg = true;
            }
            if offset.dy > 0 {
                saw_dy_pos = true;
            }
            if offset.dy < 0 {
                saw_dy_neg = true;
            }
            if abs_dx == 1 {
                saw_dx_mag_1 = true;
            }
            if abs_dx == 2 {
                saw_dx_mag_2 = true;
            }
            if abs_dy == 1 {
                saw_dy_mag_1 = true;
            }
            if abs_dy == 2 {
                saw_dy_mag_2 = true;
            }
        }

        assert!(saw_dx_pos);
        assert!(saw_dx_neg);
        assert!(saw_dy_pos);
        assert!(saw_dy_neg);
        assert!(saw_dx_mag_1);
        assert!(saw_dx_mag_2);
        assert!(saw_dy_mag_1);
        assert!(saw_dy_mag_2);
    }

    #[test]
    fn clamp_to_bounds() {
        let rect = Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 10.0,
            max_y: 10.0,
        };
        let point = Point { x: -5.0, y: 15.0 };
        let clamped = clamp_to_rect(point, rect);
        assert_eq!(clamped.x, 0.0);
        assert_eq!(clamped.y, 10.0);
    }

    #[test]
    fn dry_run_skips_cursor_movement() {
        let mut mouse = DryRunTestMouse { move_calls: 0 };
        let mut rng = StdRng::seed_from_u64(12345);

        let result = perform(&mut mouse, &mut rng, true).unwrap();

        assert_eq!(mouse.move_calls, 0);
        assert!(!result.did_move);
        assert_eq!(result.original.x, 50.0);
        assert_eq!(result.original.y, 50.0);
    }

    #[test]
    fn live_blink_moves_cursor_twice_and_restores_position() {
        let start = Point { x: 50.0, y: 50.0 };
        let mut mouse = LiveTestMouse {
            position: start,
            last_move: None,
            move_calls: 0,
        };
        let mut rng = StdRng::seed_from_u64(12345);

        let result = perform(&mut mouse, &mut rng, false).unwrap();

        assert!(result.did_move);
        assert_eq!(mouse.move_calls, 2);
        let last_move = mouse.last_move.unwrap();
        assert_eq!(last_move.x, start.x);
        assert_eq!(last_move.y, start.y);
    }

    #[test]
    fn secondary_display_blinks_within_local_bounds() {
        let mut mouse = SecondaryTestMouse {
            position: Point {
                x: 1500.0,
                y: 500.0,
            },
            last_move: None,
            first_local_move: None,
            last_local_move: None,
            move_calls: 0,
        };
        let mut rng = StdRng::seed_from_u64(12345);

        let result = perform(&mut mouse, &mut rng, false).unwrap();

        assert!(result.target.x >= SECONDARY_DISPLAY_BOUNDS.min_x);
        assert!(result.target.x <= SECONDARY_DISPLAY_BOUNDS.max_x);
        assert!(result.target.y >= SECONDARY_DISPLAY_BOUNDS.min_y);
        assert!(result.target.y <= SECONDARY_DISPLAY_BOUNDS.max_y);
        assert_ne!(result.target.x, MAIN_DISPLAY_BOUNDS.max_x);
        assert_eq!(mouse.move_calls, 2);
        assert_eq!(mouse.last_move.unwrap().x, result.original.x);
        assert_eq!(mouse.last_move.unwrap().y, result.original.y);

        let first_local = mouse.first_local_move.unwrap();
        let last_local = mouse.last_local_move.unwrap();
        // Seed 12345 at global (1500, 500) → offset (-2, -1); origin (1440, 0).
        assert_eq!(first_local.x, 58.0);
        assert_eq!(first_local.y, 499.0);
        assert_eq!(last_local.x, 60.0);
        assert_eq!(last_local.y, 500.0);
    }
}
