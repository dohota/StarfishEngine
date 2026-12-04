pub use engine_app as app;
pub use engine_ecs as ecs;
pub use engine_transform as transform;

#[cfg(feature = "desktop")]
pub use engine_platform as platform;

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
}