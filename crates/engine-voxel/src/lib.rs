pub mod block;
pub mod chunk;
pub mod meshing;
pub mod world;

use bevy_app::prelude::*;

pub struct VoxelPlugin;

impl Plugin for VoxelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<world::ChunkIndex>();
    }
}

#[cfg(feature = "voxelize-backend")]
pub mod voxelize_backend {
    pub use voxelize_core as core;
    pub use voxelize_mesher as mesher;
}

pub mod prelude {
    pub use crate::VoxelPlugin;

    pub use crate::block::BlockId;

    pub use crate::chunk::{CHUNK_SIZE, CHUNK_VOLUME, ChunkCoord, ChunkData, ChunkStorage};

    pub use crate::world::{ChunkIndex, get_block, load_chunk, set_block, split_position};
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use bevy_app::App;
    use glam::IVec3;

    #[test]
    fn uniform_chunk() {
        let chunk = ChunkData::new(BlockId::STONE);

        assert!(chunk.is_uniform());
        assert_eq!(chunk.get([0, 0, 0]), Some(BlockId::STONE));
        assert_eq!(chunk.get([31, 31, 31]), Some(BlockId::STONE));
    }

    #[test]
    fn expand_on_edit() {
        let mut chunk = ChunkData::new(BlockId::AIR);

        assert!(chunk.is_uniform());

        assert!(chunk.set([5, 10, 15], BlockId::STONE));

        assert!(!chunk.is_uniform());

        assert_eq!(chunk.get([5, 10, 15]), Some(BlockId::STONE));

        assert_eq!(chunk.get([0, 0, 0]), Some(BlockId::AIR));

        assert_eq!(chunk.revision(), 1);

        assert!(!chunk.set([5, 10, 15], BlockId::STONE));

        assert_eq!(chunk.revision(), 1);
    }

    #[test]
    fn negative_coordinates() {
        let (chunk, local) = split_position(IVec3::new(-1, -32, -33));

        assert_eq!(chunk, IVec3::new(-1, -1, -2));

        assert_eq!(local, [31, 0, 31]);
    }

    #[test]
    fn ecs_world_edit() {
        let mut app = App::new();

        app.add_plugins(VoxelPlugin);

        let world = app.world_mut();

        let coord = IVec3::ZERO;

        let first = load_chunk(world, coord, BlockId::AIR);

        let second = load_chunk(world, coord, BlockId::AIR);

        assert_eq!(first, second);

        let position = IVec3::new(10, 12, 15);

        assert!(set_block(world, position, BlockId::STONE));

        assert_eq!(get_block(world, position), Some(BlockId::STONE));

        assert_eq!(world.resource::<ChunkIndex>().len(), 1);

        assert_eq!(get_block(world, IVec3::new(100, 0, 0)), None);
    }

    #[test]
    fn greedy_solid_chunk() {
        use block_mesh::GreedyQuadsBuffer;
        use block_mesh::ndshape::ConstShape;

        use crate::meshing::*;

        let mut voxels = vec![BlockId::AIR; PADDED_VOLUME];

        for z in 1..33 {
            for y in 1..33 {
                for x in 1..33 {
                    let index = PaddedShape::linearize([x, y, z]);

                    voxels[index as usize] = BlockId::STONE;
                }
            }
        }

        let mut scratch = GreedyQuadsBuffer::new(PADDED_VOLUME);

        let quads = mesh_padded_chunk(&voxels, &mut scratch);

        assert_eq!(quads, 6);
    }
}
