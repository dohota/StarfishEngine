struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};
@vertex
fn vs_main(@builtin(vertex_index) vertex: u32,
    @location(0) center: vec2<f32>, @location(1) axis_x: vec2<f32>,
    @location(2) axis_y: vec2<f32>, @location(3) color: vec4<f32>) -> Output {
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0,-1.0), vec2<f32>(1.0,-1.0), vec2<f32>(1.0,1.0),
        vec2<f32>(-1.0,-1.0), vec2<f32>(1.0,1.0), vec2<f32>(-1.0,1.0));
    let p = corners[vertex];
    var out: Output;
    out.position = vec4<f32>(center + axis_x*p.x + axis_y*p.y, 0.0, 1.0);
    out.color = color;
    return out;
}
@fragment
fn fs_main(in: Output) -> @location(0) vec4<f32> { return in.color; }
