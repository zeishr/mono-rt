use std::ffi::CStr;

use super::{MonoDomain, MonoObject, MonoType, MonoVTable, mono_handle};
use crate::{Result, api};

mono_handle!(MonoClassField);

impl MonoClassField {
    /// Returns the byte offset of this field within its declaring class.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn offset(self) -> Result<u32> {
        Ok(api()?.field_get_offset(self.as_ptr()))
    }

    /// Returns the name of this field as reported by the Mono runtime.
    ///
    /// The returned string is copied out of Mono's metadata and is safe to use beyond the
    /// lifetime of the runtime handle.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn name(self) -> Result<String> {
        let ptr = api()?.field_get_name(self.as_ptr());
        if ptr.is_null() {
            return Ok(String::new());
        }
        Ok(unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned())
    }

    /// Returns the [`MonoType`] descriptor for this field.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn mono_type(self) -> Result<Option<MonoType>> {
        let ptr = api()?.field_get_type(self.as_ptr());
        Ok(MonoType::from_ptr(ptr))
    }

    /// Reads the static field value into the `out` buffer via the given vtable.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    ///
    /// # Safety
    ///
    /// `out` must point to valid memory sized for the field type.
    pub unsafe fn static_value(self, vtable: MonoVTable, out: *mut c_void) -> Result<()> {
        api()?.field_static_get_value(vtable.as_ptr(), self.as_ptr(), out);
        Ok(())
    }

    /// Reads the field as an object, boxing value types in the given domain.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    ///
    /// # Safety
    ///
    /// The domain and field must be live on an attached thread. For instance fields,
    /// `object` must be a live instance of the declaring class; pass `None` for static fields.
    pub unsafe fn value_object(
        self,
        domain: MonoDomain,
        object: Option<MonoObject>,
    ) -> Result<Option<MonoObject>> {
        let object = object.map_or(std::ptr::null_mut(), MonoObject::as_ptr);
        let ptr = api()?.field_get_value_object(domain.as_ptr(), self.as_ptr(), object);
        Ok(MonoObject::from_ptr(ptr))
    }

    /// Writes an instance field through Mono's field API.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    ///
    /// # Safety
    ///
    /// `object` must be a live instance of the declaring class on an attached thread.
    /// For value fields, `value` must point to storage with the exact type and layout.
    /// For reference fields, pass the live managed object pointer itself (or null).
    pub unsafe fn set_value(self, object: MonoObject, value: *mut c_void) -> Result<()> {
        api()?.field_set_value(object.as_ptr(), self.as_ptr(), value);
        Ok(())
    }
}
