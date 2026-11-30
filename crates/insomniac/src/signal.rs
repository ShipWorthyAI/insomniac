use std::sync::atomic::{AtomicBool, Ordering};

static STOP_FLAG: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallError {
    SignalInstallFailed,
}

extern "C" fn handle_signal(_signum: libc::c_int) {
    STOP_FLAG.store(true, Ordering::SeqCst);
}

pub fn install() -> Result<(), InstallError> {
    STOP_FLAG.store(false, Ordering::SeqCst);
    register_signal(libc::SIGINT)?;
    register_signal(libc::SIGTERM)?;
    Ok(())
}

fn register_signal(signum: libc::c_int) -> Result<(), InstallError> {
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = handle_signal as *const () as libc::sighandler_t;
        libc::sigemptyset(&mut action.sa_mask);
        if libc::sigaction(signum, &action, std::ptr::null_mut()) != 0 {
            return Err(InstallError::SignalInstallFailed);
        }
    }
    Ok(())
}

pub fn stop_requested() -> bool {
    STOP_FLAG.load(Ordering::SeqCst)
}

pub fn request_stop() {
    STOP_FLAG.store(true, Ordering::SeqCst);
}

pub fn reset() {
    STOP_FLAG.store(false, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn with_signal_test_lock<F: FnOnce()>(f: F) {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        f();
    }

    #[test]
    fn signal_flag_defaults_false() {
        with_signal_test_lock(|| {
            reset();
            assert!(!stop_requested());
        });
    }

    #[test]
    fn signal_request_stop() {
        with_signal_test_lock(|| {
            reset();
            request_stop();
            assert!(stop_requested());
        });
    }

    #[test]
    fn signal_reset_clears_stop_request() {
        with_signal_test_lock(|| {
            request_stop();
            reset();
            assert!(!stop_requested());
        });
    }

    #[test]
    fn signal_install_succeeds() {
        with_signal_test_lock(|| {
            install().unwrap();
            assert!(!stop_requested());
        });
    }

    #[test]
    fn signal_install_invalid_signum_returns_error() {
        with_signal_test_lock(|| {
            assert_eq!(register_signal(-1), Err(InstallError::SignalInstallFailed));
        });
    }
}
