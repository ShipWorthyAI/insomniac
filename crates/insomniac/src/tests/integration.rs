use crate::blink::{self, Point, Rect};
use crate::config;
use insomniac_core::blink::Offset;
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::{IntegrationMouse, merge_config_from_file_and_cli};

#[test]
fn integration_flow() {
    let cfg = merge_config_from_file_and_cli(
        "interval: 4\ndry_run: false\nverbose: false",
        config::Format::Yaml,
        &["--interval", "2", "--dry-run"],
    );
    let mut mouse = IntegrationMouse {
        position: Point { x: 5.0, y: 5.0 },
        move_calls: 0,
        bounds: Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        },
    };
    let mut rng = StdRng::seed_from_u64(12345);

    let result = blink::perform(&mut mouse, &mut rng, cfg.dry_run).unwrap();
    assert_eq!(cfg.interval_minutes, 2);
    assert!(cfg.dry_run);
    assert_eq!(mouse.move_calls, 0);
    assert!(!result.did_move);
    assert_ne!(result.offset, Offset { dx: 0, dy: 0 });
}
