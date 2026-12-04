//! CPU-only extraction microbenchmark; excludes ECS update, transform propagation and GPU.
use bevy_app::App;
use bevy_transform::{TransformPlugin, prelude::Transform};
use engine_render2d::{Camera2d, ExtractSprites, RenderFrame, Sprite, SpritePlugin, glam::Vec2};
use std::time::Instant;
fn main() {
    let n = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(100_000);
    let mut app = App::new();
    app.add_plugins((TransformPlugin, SpritePlugin));
    app.world_mut().spawn((
        Camera2d {
            height: 1000.,
            active: true,
        },
        Transform::default(),
    ));
    app.world_mut().spawn_batch((0..n).map(|i| {
        let x = (i % 1000) as f32 - 500.;
        let y = ((i / 1000) % 1000) as f32 - 500.;
        (
            Sprite::new(Vec2::ONE, [1.; 4]),
            Transform::from_xyz(x, y, 0.),
        )
    }));
    app.finish();
    app.cleanup();
    app.update();
    for _ in 0..20 {
        app.world_mut().run_schedule(ExtractSprites);
    }
    let mut times = Vec::with_capacity(200);
    for _ in 0..200 {
        let start = Instant::now();
        app.world_mut().run_schedule(ExtractSprites);
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    times.sort_by(f64::total_cmp);
    let frame = app.world().resource::<RenderFrame>();
    println!(
        "candidates={} visible={} bytes={} median={:.3} ms p95={:.3} ms",
        frame.stats.candidates,
        frame.stats.visible,
        std::mem::size_of_val(frame.instances()),
        times[100],
        times[189]
    );
}
