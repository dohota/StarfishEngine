pub use bevy_transform::*;

pub mod prelude {
    pub use bevy_transform::TransformPlugin;
    pub use bevy_transform::prelude::*;
}

//未来角色、建筑、摄像机、动画、物理系统，都可以共享 Transform，而不是每个模块各自定义一套空间坐标
