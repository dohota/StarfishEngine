pub mod block;
pub mod chunk;
pub mod meshing;
pub mod registry;
pub mod world;

use bevy_app::prelude::*;
use bevy_ecs::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VoxelSet {
    ApplyEdits,
    Mesh,
}
pub struct VoxelPlugin;
impl Plugin for VoxelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<world::ChunkIndex>()
            .init_resource::<world::DirtyChunks>()
            .init_resource::<registry::BlockRegistry>()
            .init_resource::<world::VoxelEditQueue>()
            .init_resource::<world::VoxelBudget>()
            .init_resource::<world::VoxelStats>()
            .configure_sets(PostUpdate, (VoxelSet::ApplyEdits, VoxelSet::Mesh).chain())
            .add_systems(PostUpdate, world::apply_edits.in_set(VoxelSet::ApplyEdits))
            .add_systems(
                PostUpdate,
                meshing::rebuild_dirty_meshes.in_set(VoxelSet::Mesh),
            );
    }
}
pub mod voxelize_backend {
    pub use voxelize_core as core;
    pub use voxelize_mesher as mesher;
}
pub mod prelude {
    pub use crate::block::{BlockId, Voxel};
    pub use crate::chunk::{CHUNK_SIZE, CHUNK_VOLUME, ChunkCoord, ChunkData, ChunkStorage};
    pub use crate::meshing::{ChunkMesh, get_chunk_mesh};
    pub use crate::registry::BlockRegistry;
    pub use crate::world::{
        ChunkIndex, DirtyChunks, VoxelBudget, VoxelEdit, VoxelEditQueue, VoxelReader, VoxelStats,
        get_block, get_voxel, load_chunk, set_block, set_light, set_voxel, split_position,
        unload_chunk,
    };
    pub use crate::{VoxelPlugin, VoxelSet};
}
