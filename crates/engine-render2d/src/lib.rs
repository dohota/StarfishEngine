//! ECS-only 2D presentation: no window, device, texture or GPU dependency.
use bevy_app::{App, Plugin};
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use bevy_transform::prelude::*;
use bytemuck::{Pod, Zeroable};
pub use glam;
use glam::{Vec2, Vec3};

/// Solid-color rectangular sprite, centered at its entity's transform.
/// Sizes are world units; RGBA uses straight alpha, linear RGB.
#[derive(Component, Debug, Clone, Copy)]
#[require(Transform)]
pub struct Sprite {
    pub size: Vec2,
    pub color: [f32; 4],
    pub layer: i32,
    pub visible: bool,
}
impl Sprite {
    pub fn new(size: Vec2, color: [f32; 4]) -> Self {
        Self {
            size,
            color,
            layer: 0,
            visible: true,
        }
    }
}
/// Exactly one active camera is supported. Translation and zoom only in v1.
/// World +Y is up; height is the vertical span in world units.
#[derive(Component, Debug, Clone, Copy)]
#[require(Transform)]
pub struct Camera2d {
    pub height: f32,
    pub active: bool,
}
impl Default for Camera2d {
    fn default() -> Self {
        Self {
            height: 720.0,
            active: true,
        }
    }
}
#[derive(Resource, Debug, Clone, Copy)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
        }
    }
}
/// CPU/GPU transfer format: 44 bytes, no implicit padding. Layer is CPU-only.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SpriteInstance {
    pub center: [f32; 2],
    pub axis_x: [f32; 2],
    pub axis_y: [f32; 2],
    pub color: [f32; 4],
    pub layer: i32,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct ExtractStats {
    pub candidates: usize,
    pub visible: usize,
    pub active_cameras: usize,
}
#[derive(Resource, Default)]
pub struct RenderFrame {
    instances: Vec<SpriteInstance>,
    pub stats: ExtractStats,
}
impl RenderFrame {
    pub fn instances(&self) -> &[SpriteInstance] {
        &self.instances
    }
}

/// Run only after App::update (and transform propagation), only when rendering.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractSprites;
pub struct SpritePlugin;
impl Plugin for SpritePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Viewport>()
            .init_resource::<RenderFrame>()
            .add_systems(ExtractSprites, extract_sprites);
    }
}
fn extract_sprites(
    viewport: Res<Viewport>,
    cameras: Query<(&Camera2d, &GlobalTransform)>,
    sprites: Query<(&Sprite, &GlobalTransform)>,
    mut frame: ResMut<RenderFrame>,
) {
    // clear retains allocated capacity for the next frame.
    frame.instances.clear();
    frame.stats = ExtractStats::default();
    let mut active = cameras.iter().filter(|(c, _)| c.active);
    let Some((camera, camera_transform)) = active.next() else {
        return;
    };
    frame.stats.active_cameras = 1 + active.count();
    if frame.stats.active_cameras != 1
        || viewport.width == 0
        || viewport.height == 0
        || !camera.height.is_finite()
        || camera.height <= 0.0
    {
        return;
    }
    let center = camera_transform.translation().truncate();
    if !center.is_finite() {
        return;
    }
    let half_y = camera.height * 0.5;
    let half_x = half_y * viewport.width as f32 / viewport.height as f32;
    if !half_x.is_finite() || half_x <= 0.0 || half_y <= 0.0 {
        return;
    }
    let clip_scale = Vec2::new(1.0 / half_x, 1.0 / half_y);
    let mut first_layer = None;
    let mut mixed_layers = false;
    for (sprite, transform) in &sprites {
        frame.stats.candidates += 1;
        if !sprite.visible
            || !sprite.size.is_finite()
            || sprite.size.min_element() <= 0.0
            || sprite.color[3] <= 0.0
        {
            continue;
        }
        let affine = transform.affine();
        let pos = (transform.translation().truncate() - center) * clip_scale;
        let x = affine
            .transform_vector3(Vec3::X * (sprite.size.x * 0.5))
            .truncate()
            * clip_scale;
        let y = affine
            .transform_vector3(Vec3::Y * (sprite.size.y * 0.5))
            .truncate()
            * clip_scale;
        if !pos.is_finite() || !x.is_finite() || !y.is_finite() {
            continue;
        }
        // Conservative AABB of the rotated/scaled quad in clip space.
        let extent = x.abs() + y.abs();
        if pos.x - extent.x > 1.0
            || pos.x + extent.x < -1.0
            || pos.y - extent.y > 1.0
            || pos.y + extent.y < -1.0
        {
            continue;
        }
        let layer = *first_layer.get_or_insert(sprite.layer);
        mixed_layers |= layer != sprite.layer;
        frame.instances.push(SpriteInstance {
            center: pos.to_array(),
            axis_x: x.to_array(),
            axis_y: y.to_array(),
            color: sprite.color,
            layer: sprite.layer,
        });
    }
    // Higher layers drawn later. Within one layer, overlap ordering is unspecified.
    if mixed_layers {
        frame.instances.sort_unstable_by_key(|i| i.layer);
    }
    frame.stats.visible = frame.instances.len();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_transform::TransformPlugin;
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((TransformPlugin, SpritePlugin));
        app.insert_resource(Viewport {
            width: 100,
            height: 100,
        });
        app.finish();
        app.cleanup();
        app
    }
    #[test]
    fn culls_and_orders_visible_sprites() {
        let mut a = app();
        a.world_mut().spawn((
            Camera2d {
                height: 100.,
                active: true,
            },
            Transform::default(),
        ));
        for (x, layer) in [(0., 3), (1000., 1), (40., -1)] {
            let mut s = Sprite::new(Vec2::splat(10.), [1.; 4]);
            s.layer = layer;
            a.world_mut().spawn((s, Transform::from_xyz(x, 0., 0.)));
        }
        a.update();
        a.world_mut().run_schedule(ExtractSprites);
        let f = a.world().resource::<RenderFrame>();
        assert_eq!(f.stats.candidates, 3);
        assert_eq!(f.stats.visible, 2);
        assert_eq!(f.instances()[0].layer, -1);
        assert_eq!(f.instances()[1].center, [0., 0.]);
    }
    #[test]
    fn camera_translation_and_zoom() {
        let mut a = app();
        let c = a
            .world_mut()
            .spawn((
                Camera2d {
                    height: 100.,
                    active: true,
                },
                Transform::from_xyz(100., 0., 0.),
            ))
            .id();
        a.world_mut().spawn((
            Sprite::new(Vec2::splat(10.), [1.; 4]),
            Transform::from_xyz(120., 0., 0.),
        ));
        a.update();
        a.world_mut().run_schedule(ExtractSprites);
        assert!((a.world().resource::<RenderFrame>().instances()[0].center[0] - 0.4).abs() < 1e-5);
        a.world_mut().get_mut::<Camera2d>(c).unwrap().height = 200.;
        a.update();
        a.world_mut().run_schedule(ExtractSprites);
        assert!((a.world().resource::<RenderFrame>().instances()[0].center[0] - 0.2).abs() < 1e-5);
        a.world_mut().despawn(c);
        a.update();
        a.world_mut().run_schedule(ExtractSprites);
        assert!(a.world().resource::<RenderFrame>().instances().is_empty());
    }
    #[test]
    fn instance_layout() {
        assert_eq!(std::mem::size_of::<SpriteInstance>(), 44);
    }
}
