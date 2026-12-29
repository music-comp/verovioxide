//! Serialized access to the exclusively owned CXX toolkit.
use std::cell::{Cell, RefCell};
use std::pin::Pin;
use std::sync::Mutex;

use cxx::UniquePtr;
use verovioxide_sys::bridge::ffi::{self, Native};

use crate::{Error, Result};

static NATIVE_LOCK: Mutex<()> = Mutex::new(());
thread_local! {
    static IN_NATIVE: Cell<bool> = const { Cell::new(false) };
    static CONTROL_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct Entry;
impl Entry {
    fn enter() -> Result<Self> {
        if IN_NATIVE.with(|active| active.replace(true)) {
            return Err(Error::NativeAccessError("reentrant native access".into()));
        }
        Ok(Self)
    }
}
impl Drop for Entry {
    fn drop(&mut self) {
        IN_NATIVE.with(|active| active.set(false));
    }
}

fn locked<T>(f: impl FnOnce() -> T) -> Result<T> {
    let _entry = Entry::enter()?;
    let _lock = NATIVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    Ok(f())
}

#[cfg(test)]
pub(crate) fn in_native_scope<T>(f: impl FnOnce() -> T) -> Result<T> {
    locked(f)
}

fn native_error(error: cxx::Exception) -> Error {
    Error::NativeError(error.what().to_owned())
}

pub(crate) fn create(path: Option<&str>) -> Result<UniquePtr<Native>> {
    let native =
        locked(|| unsafe { ffi::make_native(path.is_some(), path.unwrap_or("").as_bytes()) })?
            .map_err(native_error)?;
    if native.is_null() {
        return Err(Error::InitializationError("null native toolkit".into()));
    }
    Ok(native)
}

pub(crate) fn access<T>(
    owner: &RefCell<UniquePtr<Native>>,
    f: impl FnOnce(Pin<&mut Native>) -> std::result::Result<T, cxx::Exception>,
) -> Result<T> {
    locked(|| {
        let mut owner = owner
            .try_borrow_mut()
            .map_err(|_| Error::NativeAccessError("native toolkit already borrowed".into()))?;
        let native = owner
            .as_mut()
            .ok_or_else(|| Error::NativeAccessError("null native toolkit".into()))?;
        f(native).map_err(native_error)
    })?
}

pub(crate) fn destroy(owner: &mut UniquePtr<Native>) {
    // A destructor invoked inside a native scope already holds the lock.
    if IN_NATIVE.with(Cell::get) {
        drop(std::mem::replace(owner, UniquePtr::null()));
    } else {
        let _ = locked(|| drop(std::mem::replace(owner, UniquePtr::null())));
    }
}

pub(crate) fn legacy_control(result: Result<()>) {
    if let Err(error) = result {
        CONTROL_ERROR.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_none() {
                *slot = Some(error.to_string());
            }
        });
    }
}

pub(crate) fn set_log_level(level: i32) -> Result<()> {
    locked(|| unsafe { ffi::set_log_level(level) })?.map_err(native_error)
}
pub(crate) fn set_log_buffer(enabled: bool) -> Result<()> {
    locked(|| unsafe { ffi::set_log_buffer(enabled) })?.map_err(native_error)
}
pub(crate) fn set_default_resource_path(path: &[u8]) -> Result<()> {
    locked(|| unsafe { ffi::set_default_resource_path(path) })?.map_err(native_error)
}
pub(crate) fn default_resource_path() -> Result<String> {
    let bytes = locked(|| unsafe { ffi::default_resource_path() })?.map_err(native_error)?;
    String::from_utf8(bytes).map_err(|_| Error::InvalidUtf8)
}
pub(crate) fn take_control_error() -> Option<String> {
    CONTROL_ERROR.with(|slot| slot.borrow_mut().take())
}
