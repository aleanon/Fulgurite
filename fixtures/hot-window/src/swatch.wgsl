struct U { gain: vec4<f32> }
@group(0) @binding(1) var<uniform> u: U;
@fragment fn fs_main(in: FulguriteVarying) -> @location(0) vec4<f32> {
    let c = vec3(0.86, 0.12, 0.16); // EDIT colour
    return vec4(c * u.gain.rgb, 1.0);
}
