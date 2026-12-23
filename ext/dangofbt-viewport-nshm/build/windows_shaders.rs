use std::ffi::{CStr, CString};
use std::fs;
use std::path::Path;

use dangofbt_viewport::shaders::{LINE_SEGMENT_WGSL, RADIAL_GRID_WGSL, RIGID_MESH_WGSL};
use naga::back::hlsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::core::PCSTR;

pub(super) fn build(out_dir: &Path) {
    for (name, wgsl) in [
        ("mesh", RIGID_MESH_WGSL),
        ("line", LINE_SEGMENT_WGSL),
        ("grid", RADIAL_GRID_WGSL),
    ] {
        let module = naga::front::wgsl::parse_str(wgsl)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(wgsl)));
        let info = Validator::new(ValidationFlags::all(), Capabilities::default())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(wgsl)));
        let mut options = hlsl::Options {
            shader_model: hlsl::ShaderModel::V5_0,
            fake_missing_bindings: false,
            ..Default::default()
        };
        for (_, global) in module.global_variables.iter() {
            let Some(binding) = global.binding else {
                continue;
            };
            // Camera and floor use b0 and b1. Texture and sampler each have their own slot 0.
            let mut target = hlsl::BindTarget::default();
            if global.space == naga::AddressSpace::Uniform {
                target.register = binding.group;
            }
            options.binding_map.insert(binding, target);
        }
        options.sampler_buffer_binding_map.insert(
            hlsl::SamplerIndexBufferKey { group: 1 },
            hlsl::BindTarget::default(),
        );

        let mut source = String::new();
        let reflection =
            hlsl::Writer::new(&mut source, &options, &hlsl::PipelineOptions::default())
                .write(&module, &info, None)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        if name == "mesh" {
            bind_mesh_sampler(&mut source);
        }
        for (entry, stage, profile) in [
            ("vs_main", "vs", c"vs_5_0"),
            ("fs_main_srgb_premul", "ps", c"ps_5_0"),
        ] {
            let index = module
                .entry_points
                .iter()
                .position(|ep| ep.name == entry)
                .unwrap_or_else(|| panic!("{name}: missing {entry}"));
            let translated = reflection.entry_point_names[index].as_ref().expect(entry);
            let file = out_dir.join(format!("{name}.{stage}.cso"));
            let code = compile(&source, translated, profile);
            fs::write(&file, bytes(&code)).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        }
    }
}

fn bind_mesh_sampler(source: &mut String) {
    // Naga 30 emits DX12 sampler heaps even for SM5.0. The mesh uses one fixed sampler.
    let start = source
        .find("SamplerState nagaSamplerHeap[")
        .expect("Naga sampler heap");
    let sampler = source
        .find("static const SamplerState base_sampler = ")
        .expect("Naga mesh sampler");
    let end = sampler + source[sampler..].find(';').expect("sampler terminator");
    source.replace_range(start..end, "SamplerState base_sampler : register(s0)");
}

fn compile(source: &str, entry: &str, profile: &CStr) -> ID3DBlob {
    let entry = CString::new(entry).expect("HLSL entry point");
    let mut code = None;
    let mut errors = None;
    // SAFETY: Source and NUL-terminated names live through the call; both outputs are writable.
    let result = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr().cast()),
            PCSTR(profile.as_ptr().cast()),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(error) = result {
        let details = errors.as_ref().map(bytes).unwrap_or_default();
        panic!(
            "{entry:?}: {error}: {}\n{source}",
            String::from_utf8_lossy(details)
        );
    }
    code.expect("D3DCompile returned no bytecode")
}

fn bytes(blob: &ID3DBlob) -> &[u8] {
    // SAFETY: The compiler blob owns this buffer for the lifetime of the borrow.
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}
