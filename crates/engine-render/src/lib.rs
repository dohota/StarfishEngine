pub use starfish_render::*;

pub use starfish_render::render_entry::RenderEntry;

pub use wgpu;
pub use wgpu::Color;
pub mod sprite_gpu;
use bevy_ecs::prelude::*;

#[derive(Resource, Debug, Clone, Copy)]
pub struct ClearColor(pub Color);

impl Default for ClearColor {
    fn default() -> Self {
        Self(Color {
            r: 0.1,
            g: 0.1,
            b: 0.15,
            a: 1.0,
        })
    }
}
