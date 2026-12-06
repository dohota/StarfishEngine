struct Camera { view_proj: mat4x4<f32>, };
@group(0) @binding(0) var<uniform> camera: Camera;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) color: vec3<f32>,
};
@vertex
fn vs_main(@location(0) position: vec3<f32>, @location(1) color: vec3<f32>) -> VertexOut {
    var out: VertexOut;
    out.clip = camera.view_proj * vec4<f32>(position, 1.0);
    out.world = position;
    out.color = color;
    return out;
}
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // Debug face shading independent of winding. Real light/AO and textures later.
    let normal = cross(dpdx(in.world), dpdy(in.world));
    let a = abs(normal) / max(length(normal), 0.0000001);
    let shade = dot(a, vec3<f32>(0.70, 1.0, 0.82));
    // Draw a subtle 1-block grid even on merged greedy quads. No per-block draw calls.
    var uv = in.world.xy;
    if a.y > a.x && a.y > a.z { uv = in.world.xz; }
    else if a.x > a.z { uv = in.world.zy; }
    let f = fract(uv);
    let edge = min(f, vec2<f32>(1.0) - f);
    // Pixel footprint derived from world position before any UV-axis choice.
    let fw = fwidth(in.world);
    let aa = max(max(fw.x, fw.y), max(fw.z, 0.001));
    let line = 1.0 - smoothstep(0.008, 0.025 + aa, min(edge.x,edge.y));
    let fade = 1.0 - smoothstep(0.10,0.40,aa);
    return vec4<f32>(in.color * max(shade,0.5) * (1.0 - 0.20 * line * fade), 1.0);
}
