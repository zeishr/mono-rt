use super::{MonoClass, MonoDomain, MonoObject, TypeKind, mono_handle};
use crate::{Result, api};

mono_handle!(MonoType);

impl MonoType {
    /// Returns the [`MonoClass`] represented by this type descriptor.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn class(self) -> Result<Option<MonoClass>> {
        let ptr = api()?.class_from_mono_type(self.as_ptr());
        Ok(MonoClass::from_ptr(ptr))
    }

    /// Returns whether this is a managed reference type.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn is_reference(self) -> Result<bool> {
        Ok(api()?.type_is_reference(self.as_ptr()))
    }

    /// Returns a [`MonoObject`] wrapping this type descriptor in the given domain.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn object(self, domain: MonoDomain) -> Result<Option<MonoObject>> {
        let ptr = api()?.type_get_object(domain.as_ptr(), self.as_ptr());
        Ok(MonoObject::from_ptr(ptr))
    }

    /// Returns the [`TypeKind`] discriminant identifying what kind of type this is.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn kind(self) -> Result<TypeKind> {
        let raw = api()?.type_get_type(self.as_ptr());
        Ok(TypeKind::from(raw))
    }
}
