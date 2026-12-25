//! Drives the exported functions the way the menubar app does, against real files.
//!
//! `insomniac-core` finds its files through `HOME`, which is process-wide, so everything that
//! touches it is in one test.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use insomniac_ffi::*;

static WAKES: AtomicUsize = AtomicUsize::new(0);

extern "C" fn count_wake() {
    WAKES.fetch_add(1, Ordering::SeqCst);
}

fn last_error() -> String {
    let mut buffer = [0; 512];
    // SAFETY: the buffer is writable for its whole length.
    let len = unsafe { insomniac_ffi_last_error(buffer.as_mut_ptr(), buffer.len()) };
    String::from_utf8(buffer[..len].to_vec()).expect("errors are UTF-8")
}

fn next_event() -> (InsomniacEvent, String) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let mut event = InsomniacEvent::default();
        let mut message = [0; 512];
        // SAFETY: both outputs are writable for the sizes given.
        if unsafe { insomniac_ffi_next_event(&mut event, message.as_mut_ptr(), message.len()) } == 1
        {
            let text = message[..event.message_len as usize].to_vec();
            return (event, String::from_utf8(text).expect("messages are UTF-8"));
        }
        assert!(Instant::now() < deadline, "no event arrived");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn read_file(path: &Path) -> String {
    std::fs::read_to_string(path).expect("the file should exist")
}

struct TempHome(PathBuf);

impl TempHome {
    fn new() -> Self {
        let home = std::env::temp_dir().join(format!("insomniac-ffi-{}", std::process::id()));
        std::fs::create_dir_all(home.join("Library/Application Support/insomniac"))
            .expect("the temp home should be writable");
        // SAFETY: this binary has one test, and no other thread exists yet.
        unsafe { std::env::set_var("HOME", &home) };
        Self(home)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0
            .join("Library/Application Support/insomniac")
            .join(name)
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_app_can_run_a_session_through_the_c_abi() {
    let home = TempHome::new();
    let mut settings = InsomniacSettings::default();
    let mut metrics = InsomniacMetrics::default();
    insomniac_ffi_init(Some(count_wake));

    // A config the CLI wrote, with settings the menu doesn't show.
    std::fs::write(
        home.file("config.json"),
        r#"{ "interval": 5, "dry_run": true, "schedule_weekdays": "mon,tue" }"#,
    )
    .unwrap();
    // SAFETY: every pointer below is to a live local.
    unsafe {
        assert_eq!(insomniac_ffi_config_load(&mut settings), OK);
        assert_eq!(
            settings,
            InsomniacSettings {
                interval_minutes: 5,
                dry_run: 1,
                verbose: 0,
                allow_display_sleep: 1,
            }
        );

        settings.interval_minutes = 10;
        assert_eq!(insomniac_ffi_config_save(&settings), OK);
        let saved = read_file(&home.file("config.json"));
        assert!(saved.contains("\"interval\": 10"), "{saved}");
        assert!(
            saved.contains("\"schedule_weekdays\": \"mon,tue\""),
            "{saved}"
        );

        settings.interval_minutes = 0;
        assert_eq!(insomniac_ffi_config_save(&settings), FAILED);
        assert_eq!(last_error(), "InvalidInterval");
        let mut interval_ns = 0;
        assert_eq!(insomniac_ffi_engine_interval_ns(&mut interval_ns), FAILED);
        assert_eq!(last_error(), "InvalidInterval");
        assert!(read_file(&home.file("config.json")).contains("\"interval\": 10"));

        settings.interval_minutes = 10;
        assert_eq!(insomniac_ffi_config_save(&settings), OK);
        assert_eq!(insomniac_ffi_engine_interval_ns(&mut interval_ns), OK);
        assert_eq!(interval_ns, 10 * 60 * 1_000_000_000);
    }

    // Counts written by another process survive.
    std::fs::write(
        home.file("metrics.json"),
        r#"{"schema_version":1,"total_blinks":8,"session_count":3}"#,
    )
    .unwrap();
    // SAFETY: as above.
    unsafe {
        assert_eq!(insomniac_ffi_metrics_load(&mut metrics), OK);
        assert_eq!((metrics.total_blinks, metrics.session_count), (8, 3));
        assert_eq!(insomniac_ffi_metrics_record_session(&mut metrics), OK);
        assert_eq!((metrics.total_blinks, metrics.session_count), (8, 4));
        std::fs::write(
            home.file("metrics.json"),
            r#"{"schema_version":1,"total_blinks":20,"session_count":6}"#,
        )
        .unwrap();
        assert_eq!(insomniac_ffi_metrics_record_blink(&mut metrics), OK);
        assert_eq!((metrics.total_blinks, metrics.session_count), (21, 6));
        assert_eq!(metrics.average_blinks_per_session, 3.5);
    }

    assert_eq!(insomniac_ffi_status_write(), FAILED);
    assert_eq!(insomniac_ffi_engine_is_running(), 0);
    assert_eq!(insomniac_ffi_engine_start(41), OK);
    assert_eq!(insomniac_ffi_engine_is_running(), 1);
    assert_eq!(insomniac_ffi_engine_start(42), FAILED);
    assert_eq!(last_error(), "engine is already running");
    assert_eq!(insomniac_ffi_status_write(), OK);
    let status = read_file(&home.file("status.json"));
    assert!(status.contains("\"interval_minutes\": 10"), "{status}");
    assert!(
        status.contains(&format!("\"pid\": {}", std::process::id())),
        "{status}"
    );
    let (first, _) = next_event();
    assert_eq!((first.generation, first.kind), (41, EVENT_DRY_RUN));
    insomniac_ffi_engine_stop();
    assert_eq!(insomniac_ffi_engine_is_running(), 0);
    let (last, _) = next_event();
    assert_eq!((last.generation, last.kind), (41, EVENT_STOPPED));
    assert_eq!(WAKES.load(Ordering::SeqCst), 2);
    assert_eq!(insomniac_ffi_status_clear(), OK);
    assert!(!home.file("status.json").exists());

    // A panic on any Rust thread reaches the app as an event.
    let _ = std::thread::spawn(|| panic!("worker bug")).join();
    let (panicked, message) = next_event();
    assert_eq!((panicked.generation, panicked.kind), (0, EVENT_PANICKED));
    assert!(message.starts_with("panic at "), "{message}");
    assert!(message.ends_with(": worker bug"), "{message}");

    // A config that doesn't parse leaves the defaults in effect.
    std::fs::write(home.file("config.json"), "{").unwrap();
    // SAFETY: as above.
    unsafe {
        assert_eq!(insomniac_ffi_config_load(&mut settings), FAILED);
    }
    assert!(
        last_error().starts_with("Failed to load config from /"),
        "{}",
        last_error()
    );
    assert_eq!(settings.interval_minutes, 3);
}
