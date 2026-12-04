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

/// The backends that the windows try in one instance, with the options of the instance.
#[derive(Clone, Debug)]
pub struct BackendGroup {
    pub backends: wgpu::Backends,
    pub options: wgpu::BackendOptions,
}

impl std::fmt::Display for BackendGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.backends)?;
        if self.backends.contains(wgpu::Backends::DX12) {
            write!(f, " with {:?}", self.options.dx12.shader_compiler)?;
        }
        Ok(())
    }
}

/// A group for each set of `backends` with `options`. DXC needs shader model 6.0, and
/// wgpu hides a DX12 adapter without it from an instance that compiles with DXC. So
/// a DX12 group that compiles with FXC follows each one that compiles with DXC.
pub(crate) fn with_fxc_after_dxc(
    backends: Vec<wgpu::Backends>,
    options: &wgpu::BackendOptions,
) -> Vec<BackendGroup> {
    let fxc = wgpu::BackendOptions {
        dx12: wgpu::Dx12BackendOptions {
            shader_compiler: wgpu::Dx12Compiler::Fxc,
            ..options.dx12.clone()
        },
        ..options.clone()
    };
    let dxc = !matches!(options.dx12.shader_compiler, wgpu::Dx12Compiler::Fxc);
    backends
        .into_iter()
        .flat_map(|backends| {
            let group = BackendGroup {
                backends,
                options: options.clone(),
            };
            let fallback = (dxc && backends.contains(wgpu::Backends::DX12)).then(|| BackendGroup {
                backends,
                options: fxc.clone(),
            });
            std::iter::once(group).chain(fallback)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::with_fxc_after_dxc;
    use wgpu::{BackendOptions, Backends, Dx12BackendOptions, Dx12Compiler};

    fn compiling_with(shader_compiler: Dx12Compiler) -> BackendOptions {
        BackendOptions {
            dx12: Dx12BackendOptions {
                shader_compiler,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_dx12_group_with_fxc_follows_each_one_with_dxc() {
        let dxc = compiling_with(Dx12Compiler::DynamicDxc {
            dxc_path: "dxcompiler.dll".into(),
        });
        let groups = with_fxc_after_dxc(vec![Backends::DX12, Backends::VULKAN], &dxc);
        let backends: Vec<_> = groups.iter().map(|group| group.backends).collect();
        assert_eq!(backends, [Backends::DX12, Backends::DX12, Backends::VULKAN]);
        assert!(matches!(
            groups[0].options.dx12.shader_compiler,
            Dx12Compiler::DynamicDxc { .. }
        ));
        assert!(matches!(
            groups[1].options.dx12.shader_compiler,
            Dx12Compiler::Fxc
        ));

        let fxc = compiling_with(Dx12Compiler::Fxc);
        assert_eq!(with_fxc_after_dxc(vec![Backends::DX12], &fxc).len(), 1);
    }
}
