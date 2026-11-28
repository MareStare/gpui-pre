//! The app can keep windows off GPU adapters whose driver crashes the process.
//!
//! A driver can crash the process in the try of an adapter: in the surface test or in
//! the device request. No error comes back, so the renderer cannot skip the adapter on
//! its own. The gate sees each adapter before its try. The app can write down the
//! adapter before the try, find the record at its next start, and refuse the adapter.

use std::sync::OnceLock;

/// Decides which adapters the windows try.
pub trait AdapterGate: Send + Sync + 'static {
    /// Tells whether a window may try the adapter. The renderer calls it right before
    /// the try, in the order of the adapters. `named` is true when `WGPU_ADAPTER_NAME`
    /// names the adapter.
    fn admit(&self, info: &wgpu::AdapterInfo, named: bool) -> bool;

    /// The try of an admitted adapter failed with an error. The process lives on.
    fn failed(&self, info: &wgpu::AdapterInfo);
}

static GATE: OnceLock<Box<dyn AdapterGate>> = OnceLock::new();

/// Sets the gate of the process. Call it before the first window opens. A second call
/// fails and gives the gate back.
pub fn set_adapter_gate(gate: Box<dyn AdapterGate>) -> Result<(), Box<dyn AdapterGate>> {
    GATE.set(gate)
}

/// The gate of the process, if the app set one.
pub(crate) fn adapter_gate() -> Option<&'static dyn AdapterGate> {
    GATE.get().map(|gate| &**gate)
}
