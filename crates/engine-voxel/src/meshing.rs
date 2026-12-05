use block_mesh::{GreedyQuadsBuffer, RIGHT_HANDED_Y_UP_CONFIG, greedy_quads};

use block_mesh::ndshape::ConstShape3u32;

use crate::block::BlockId;

pub type PaddedShape = ConstShape3u32<34, 34, 34>;

pub const PADDED_VOLUME: usize = 34 * 34 * 34;

pub fn mesh_padded_chunk(voxels: &[BlockId], scratch: &mut GreedyQuadsBuffer) -> usize {
    assert_eq!(voxels.len(), PADDED_VOLUME);

    greedy_quads(
        voxels,
        &PaddedShape {},
        [0; 3],
        [33; 3],
        &RIGHT_HANDED_Y_UP_CONFIG.faces,
        scratch,
    );

    scratch.quads.num_quads()
}
