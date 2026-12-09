// SPDX-License-Identifier: GPL-2.0-only
// Oblikovati viewport diagnostic surface shading pass.

struct DiagnosticUniforms {
    eye_dir: vec4<f32>,
    stripe_cycles: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var<uniform> params: DiagnosticUniforms;

@fragment
fn fs_main(@location(0) world_normal: vec3<f32>) -> @location(0) vec4<f32> {
    let n = normalize(world_normal);
    let r = reflect(-normalize(params.eye_dir.xyz), n);
    let band = fract(r.y * params.stripe_cycles);
    let shade = select(0.12, 0.92, band < 0.5);
    return vec4<f32>(shade, shade, shade, 1.0);
}
