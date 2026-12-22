//! Filter module for imagex library.
pub mod cpu;
pub mod gpu;
use crate::Imagex;
pub use cpu::*;
pub use gpu::*;
use log::error;
impl Imagex {
    /// Applies filter to entire image.
    ///
    /// # Arguments
    /// * `params` - Filter parameters
    ///
    /// # Returns
    /// New filtered image
    pub fn apply_filter(&self, params: &FilterParams) -> Imagex {
        if params.is_empty() {
            return self.clone();
        }
        // Try GPU first, fallback to CPU
        if gpu::is_gpu_available() {
            match gpu::apply_filter_gpu(self, params) {
                Ok(result) => {
                    return result;
                }
                Err(e) => {
                    error!("[Filter] GPU processing failed: {}, falling back to CPU", e);
                }
            }
        }
        cpu::apply_filter_cpu(self, params)
    }
    /// Applies filter to image in-place.
    ///
    /// # Arguments
    /// * `params` - Filter parameters
    pub fn apply_filter_in_place(&mut self, params: &FilterParams) {
        if params.is_empty() {
            return;
        }
        // Try GPU first, fallback to CPU
        if gpu::is_gpu_available() {
            match gpu::apply_filter_gpu(self, params) {
                Ok(result) => {
                    *self = result;
                    return;
                }
                Err(e) => {
                    error!("[Filter] GPU processing failed: {}, falling back to CPU", e);
                }
            }
        }
        cpu::apply_filter_in_place_cpu(self, params);
    }
}
