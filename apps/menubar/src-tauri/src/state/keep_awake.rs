use std::fmt;
use std::sync::Mutex;

use insomniac_core::config::Config;

const ASSERTION_NAME: &str = "Insomniac Active";
const SYSTEM_IDLE_ASSERTION_TYPE: &str = "PreventUserIdleSystemSleep";
const DISPLAY_IDLE_ASSERTION_TYPE: &str = "PreventUserIdleDisplaySleep";

pub(super) struct SystemIdleKeepAwake<A = IokitPowerAssertions>
where
    A: PowerAssertionApi,
{
    inner: KeepAwake<A>,
}

impl<A> SystemIdleKeepAwake<A>
where
    A: PowerAssertionApi,
{
    fn new(api: A) -> Self {
        Self {
            inner: KeepAwake::new(api),
        }
    }

    #[cfg(test)]
    pub(super) fn new_for_test(api: A) -> Self {
        Self::new(api)
    }
}

pub(super) fn system() -> SystemIdleKeepAwake {
    SystemIdleKeepAwake::new(IokitPowerAssertions)
}

pub(super) fn start_for_config<A>(
    keep_awake: &Mutex<SystemIdleKeepAwake<A>>,
    cfg: &Config,
) -> Result<(), String>
where
    A: PowerAssertionApi,
{
    keep_awake
        .lock()
        .map_err(|_| "keep_awake lock poisoned".to_string())?
        .inner
        .start(cfg.dry_run, cfg.allow_display_sleep)
        .map_err(|err| err.to_string())
}

pub(super) fn stop<A>(keep_awake: &Mutex<SystemIdleKeepAwake<A>>)
where
    A: PowerAssertionApi,
{
    match keep_awake.lock() {
        Ok(mut guard) => guard.inner.stop(),
        Err(_) => log::error!("failed to release keep-awake assertion: keep_awake lock poisoned"),
    }
}

struct KeepAwake<A>
where
    A: PowerAssertionApi,
{
    api: A,
    assertion: Option<PowerAssertion<A>>,
}

impl<A> KeepAwake<A>
where
    A: PowerAssertionApi,
{
    fn new(api: A) -> Self {
        Self {
            api,
            assertion: None,
        }
    }

    fn start(
        &mut self,
        dry_run: bool,
        allow_display_sleep: bool,
    ) -> Result<(), PowerAssertionError> {
        self.stop();
        if dry_run {
            return Ok(());
        }

        let assertion_type = if allow_display_sleep {
            SYSTEM_IDLE_ASSERTION_TYPE
        } else {
            DISPLAY_IDLE_ASSERTION_TYPE
        };
        match PowerAssertion::acquire(self.api.clone(), assertion_type, ASSERTION_NAME) {
            Ok(assertion) => {
                self.assertion = Some(assertion);
                Ok(())
            }
            Err(err) => {
                log::error!("failed to acquire keep-awake assertion: {err}");
                Err(err)
            }
        }
    }

    fn stop(&mut self) {
        self.assertion = None;
    }
}

struct PowerAssertion<A>
where
    A: PowerAssertionApi,
{
    api: A,
    id: Option<PowerAssertionId>,
}

impl<A> PowerAssertion<A>
where
    A: PowerAssertionApi,
{
    fn acquire(api: A, assertion_type: &str, name: &str) -> Result<Self, PowerAssertionError> {
        let id = api.acquire(assertion_type, name)?;
        Ok(Self { api, id: Some(id) })
    }
}

impl<A> Drop for PowerAssertion<A>
where
    A: PowerAssertionApi,
{
    fn drop(&mut self) {
        if let Some(id) = self.id.take()
            && let Err(err) = self.api.release(id)
        {
            log::error!("failed to release keep-awake assertion: {err}");
        }
    }
}

pub(super) trait PowerAssertionApi: Clone {
    fn acquire(
        &self,
        assertion_type: &str,
        name: &str,
    ) -> Result<PowerAssertionId, PowerAssertionError>;
    fn release(&self, id: PowerAssertionId) -> Result<(), PowerAssertionError>;
}

#[derive(Clone, Copy)]
pub(super) struct IokitPowerAssertions;

impl PowerAssertionApi for IokitPowerAssertions {
    fn acquire(
        &self,
        assertion_type: &str,
        name: &str,
    ) -> Result<PowerAssertionId, PowerAssertionError> {
        iokit::acquire(assertion_type, name)
    }

    fn release(&self, id: PowerAssertionId) -> Result<(), PowerAssertionError> {
        iokit::release(id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PowerAssertionId(pub(super) u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PowerAssertionError {
    operation: PowerAssertionOperation,
    code: i32,
}

impl PowerAssertionError {
    const fn new(operation: PowerAssertionOperation, code: i32) -> Self {
        Self { operation, code }
    }
}

impl fmt::Display for PowerAssertionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.operation {
            PowerAssertionOperation::Acquire => write!(
                f,
                "keep-awake assertion acquire failed with IOReturn {}",
                self.code
            ),
            PowerAssertionOperation::Release => write!(
                f,
                "keep-awake assertion release failed with IOReturn {}",
                self.code
            ),
        }
    }
}

impl std::error::Error for PowerAssertionError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PowerAssertionOperation {
    Acquire,
    Release,
}

mod iokit {
    use core_foundation::base::TCFType;
    use core_foundation::string::{CFString, CFStringRef};

    use super::{PowerAssertionError, PowerAssertionId, PowerAssertionOperation};

    type IOReturn = i32;
    type IOPMAssertionID = u32;
    type IOPMAssertionLevel = u32;

    const K_IO_RETURN_SUCCESS: IOReturn = 0;
    const K_IOPM_ASSERTION_LEVEL_ON: IOPMAssertionLevel = 255;

    pub(super) fn acquire(
        assertion_type: &str,
        name: &str,
    ) -> Result<PowerAssertionId, PowerAssertionError> {
        let assertion_type = CFString::new(assertion_type);
        let assertion_name = CFString::new(name);
        let mut assertion_id = 0;

        // SAFETY: Category 8 - FFI boundary UB.
        // The IOKit function receives two live CFStringRefs owned by local CFString
        // values, the required level constant, and a valid out pointer for the
        // returned assertion id. IOKit writes only that out pointer before return.
        let result = unsafe {
            IOPMAssertionCreateWithName(
                assertion_type.as_concrete_TypeRef(),
                K_IOPM_ASSERTION_LEVEL_ON,
                assertion_name.as_concrete_TypeRef(),
                &mut assertion_id,
            )
        };

        if result == K_IO_RETURN_SUCCESS {
            Ok(PowerAssertionId(assertion_id))
        } else {
            Err(PowerAssertionError::new(
                PowerAssertionOperation::Acquire,
                result,
            ))
        }
    }

    pub(super) fn release(id: PowerAssertionId) -> Result<(), PowerAssertionError> {
        // SAFETY: Category 8 - FFI boundary UB.
        // The assertion id came from a successful IOPMAssertionCreateWithName call
        // and this RAII guard releases it at most once by taking the Option first.
        let result = unsafe { IOPMAssertionRelease(id.0) };
        if result == K_IO_RETURN_SUCCESS {
            Ok(())
        } else {
            Err(PowerAssertionError::new(
                PowerAssertionOperation::Release,
                result,
            ))
        }
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: CFStringRef,
            assertion_level: IOPMAssertionLevel,
            assertion_name: CFStringRef,
            assertion_id: *mut IOPMAssertionID,
        ) -> IOReturn;

        fn IOPMAssertionRelease(assertion_id: IOPMAssertionID) -> IOReturn;
    }
}

#[cfg(test)]
mod tests;
