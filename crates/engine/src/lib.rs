pub use engine_app as app;
pub use engine_ecs as ecs;
pub use engine_transform as transform;

pub use engine_input as input;
#[cfg(feature = "desktop")]
pub use engine_platform as platform;
pub use engine_render2d as render2d;

#[cfg(feature = "desktop")]
pub use engine_render as render;

#[cfg(feature = "desktop")]
pub mod desktop;

pub mod prelude {
    pub use engine_app::prelude::*;
    pub use engine_ecs::prelude::*;
    pub use engine_transform::prelude::*;

    #[cfg(feature = "desktop")]
    pub use engine_render::ClearColor;

    pub use engine_input::{InputPlugin, InputState, Key, MouseButton};

    pub use engine_render2d::{
        Camera2d, ExtractSprites, RenderFrame, Sprite, SpritePlugin, Viewport,
    };
}

#[cfg(feature = "voxel")]
pub use engine_voxel as voxel;

#[cfg(feature = "voxel")]
pub use engine_voxel::prelude::*;
