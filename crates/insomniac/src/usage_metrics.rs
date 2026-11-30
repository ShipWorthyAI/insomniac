use std::io;

use insomniac_core::blink::BlinkResult;
use insomniac_core::log::Logger;
use insomniac_core::metrics::{self, Metrics};

pub fn record_session_start(logger: &Logger) {
    if let Err(err) = metrics::record_session_start() {
        logger.error(&format!("failed to persist session metrics: {err}"));
    }
}

pub fn record_blink_result(logger: &Logger, result: &BlinkResult) {
    let _ = record_blink_result_with(logger, result, metrics::record_blink);
}

fn record_blink_result_with(
    logger: &Logger,
    result: &BlinkResult,
    record_blink: impl FnOnce() -> io::Result<Metrics>,
) -> bool {
    if !result.did_move {
        return false;
    }

    if let Err(err) = record_blink() {
        logger.error(&format!("failed to persist blink metrics: {err}"));
    }
    true
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use insomniac_core::blink::{Offset, Point};

    use super::*;

    fn blink_result(did_move: bool) -> BlinkResult {
        BlinkResult {
            original: Point { x: 5.0, y: 5.0 },
            target: Point { x: 6.0, y: 5.0 },
            offset: Offset { dx: 1, dy: 0 },
            did_move,
        }
    }

    #[test]
    fn live_blink_result_records_metrics() {
        let logger = Logger::new(false, false);
        let calls = Cell::new(0);

        let did_record = record_blink_result_with(&logger, &blink_result(true), || {
            calls.set(calls.get() + 1);
            Ok(Metrics::default())
        });

        assert!(did_record);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn dry_run_blink_result_does_not_record_metrics() {
        let logger = Logger::new(false, false);
        let calls = Cell::new(0);

        let did_record = record_blink_result_with(&logger, &blink_result(false), || {
            calls.set(calls.get() + 1);
            Ok(Metrics::default())
        });

        assert!(!did_record);
        assert_eq!(calls.get(), 0);
    }
}
