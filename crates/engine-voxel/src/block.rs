use block_mesh::{MergeVoxel, Voxel, VoxelVisibility};

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BlockId(pub u16);

impl BlockId {
    pub const AIR: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const DIRT: Self = Self(2);
    pub const GRASS: Self = Self(3);

    #[inline]
    pub fn is_air(self) -> bool {
        self == Self::AIR
    }
}

impl Voxel for BlockId {
    #[inline]
    fn get_visibility(&self) -> VoxelVisibility {
        if self.is_air() {
            VoxelVisibility::Empty
        } else {
            VoxelVisibility::Opaque
        }
    }
}

impl MergeVoxel for BlockId {
    type MergeValue = Self;

    #[inline]
    fn merge_value(&self) -> Self {
        *self
    }
}
