use std::{marker::PhantomData, num::NonZeroU32};

use super::MonoObject;
use crate::{MonoError, Result, api, bindings::MonoBindings};

/// An owned strong GC handle, released when dropped on its creating thread.
///
/// Keep the thread attached and the object's domain alive until this handle is dropped.
#[must_use]
pub struct MonoGcHandle {
    handle: NonZeroU32,
    bindings: &'static MonoBindings,
    _thread: PhantomData<*mut ()>,
}

impl MonoGcHandle {
    pub(crate) fn new(object: MonoObject, pinned: bool) -> Result<Self> {
        let bindings = api()?;
        let handle = NonZeroU32::new(bindings.gchandle_new(object.as_ptr(), pinned))
            .ok_or(MonoError::GcHandleCreationFailed)?;
        Ok(Self {
            handle,
            bindings,
            _thread: PhantomData,
        })
    }

    /// Returns the current object address, accounting for GC relocation.
    #[must_use]
    pub fn target(&self) -> Option<MonoObject> {
        MonoObject::from_ptr(self.bindings.gchandle_get_target(self.handle.get()))
    }
}

impl Drop for MonoGcHandle {
    fn drop(&mut self) {
        self.bindings.gchandle_free(self.handle.get());
    }
}
