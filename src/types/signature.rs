use super::{MonoType, mono_handle};
use crate::{Result, api};

mono_handle!(MonoSignature);

impl MonoSignature {
    /// Returns the number of declared parameters, excluding the instance argument.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn parameter_count(self) -> Result<u32> {
        Ok(api()?.signature_get_param_count(self.as_ptr()))
    }

    /// Returns whether this signature has an instance argument.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn is_instance(self) -> Result<bool> {
        Ok(api()?.signature_is_instance(self.as_ptr()))
    }

    /// Returns the return type of this signature, if available.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn return_type(self) -> Result<Option<MonoType>> {
        let ptr = api()?.signature_get_return_type(self.as_ptr());
        Ok(MonoType::from_ptr(ptr))
    }

    /// Iterates over the declared parameter types in order, excluding the instance argument.
    ///
    /// # Errors
    ///
    /// Returns [`crate::MonoError::Uninitialized`] if the Mono API has not been initialized.
    pub fn parameters(self) -> Result<impl Iterator<Item = MonoType>> {
        let bindings = api()?;
        let mut iterator = std::ptr::null_mut();
        Ok(std::iter::from_fn(move || {
            MonoType::from_ptr(bindings.signature_get_params(self.as_ptr(), &mut iterator))
        })
        .fuse())
    }
}
