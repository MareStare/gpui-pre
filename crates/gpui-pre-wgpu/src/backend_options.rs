//! The app can set the backend options of each wgpu instance of the windows, such as
//! the shader compiler of DX12.

use std::sync::OnceLock;

static OPTIONS: OnceLock<fn() -> wgpu::BackendOptions> = OnceLock::new();

/// Sets the function that gives the backend options of the process. The renderer calls
/// it each time it makes an instance. Call it before the first window opens. A second
/// call fails and gives the function back.
pub fn set_backend_options(
    options: fn() -> wgpu::BackendOptions,
) -> Result<(), fn() -> wgpu::BackendOptions> {
    OPTIONS.set(options)
}

/// The backend options of the process: the ones of the app, else the ones of the
/// `WGPU_*` variables of the environment.
pub(crate) fn backend_options() -> wgpu::BackendOptions {
    OPTIONS
        .get()
        .map_or_else(wgpu::BackendOptions::from_env_or_default, |options| {
            options()
        })
}
