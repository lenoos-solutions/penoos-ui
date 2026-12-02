//! Module-swap spike for logic hot reload.
//!
//! The host owns the linear memory and passes it to every module instance
//! as `env.memory`. State lives at an address the host reserves, not in this
//! module's data segments. Instantiating a module re-applies its data
//! segments, so state stored there would be reset on every swap.
//!
//! The `v2` feature builds a module with the same exports and state layout,
//! but a different step size. Swapping `v1` for `v2` must keep the counter.

/// Module version reported through [`version`].
#[cfg(feature = "v2")]
const VERSION: u32 = 2;
#[cfg(not(feature = "v2"))]
const VERSION: u32 = 1;

/// Amount added per call.
#[cfg(feature = "v2")]
const STEP: u32 = 10;
#[cfg(not(feature = "v2"))]
const STEP: u32 = 1;

/// Returns the logic version of this module.
#[unsafe(no_mangle)]
pub extern "C" fn version() -> u32 {
    VERSION
}

/// Adds the step size (1 for v1, 10 for v2) to the `u32` stored at `state` and returns the new value.
///
/// # Safety
///
/// `state` must point to a 4-byte, aligned location in the shared memory
/// that the host reserved for this state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn step(state: *mut u32) -> u32 {
    unsafe {
        let next = (*state).wrapping_add(STEP);
        state.write(next);
        next
    }
}
