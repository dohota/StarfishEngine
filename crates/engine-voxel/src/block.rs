use block_mesh::{MergeVoxel, Voxel as BlockMeshVoxel, VoxelVisibility};
use voxelize_core::{BlockRotation, BlockUtils};

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BlockId(pub u16);

impl BlockId {
    pub const AIR: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const DIRT: Self = Self(2);
    pub const GRASS: Self = Self(3);
    pub const GLASS: Self = Self(4);
    pub const SLAB: Self = Self(5);
    pub fn is_air(self) -> bool {
        self == Self::AIR
    }
}

/// Legacy block-mesh benchmark only: all non-air IDs are treated as cubes.
impl BlockMeshVoxel for BlockId {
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
    fn merge_value(&self) -> Self {
        *self
    }
}

/// The authoritative stored voxel. All state encoding is delegated to Voxelize Core.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Voxel(u32);
impl Voxel {
    pub fn new(id: BlockId) -> Self {
        Self(BlockUtils::insert_id(0, u32::from(id.0)))
    }
    pub fn raw(self) -> u32 {
        self.0
    }
    pub fn id(self) -> BlockId {
        BlockId(BlockUtils::extract_id(self.0) as u16)
    }
    pub fn rotation(self) -> BlockRotation {
        BlockUtils::extract_rotation(self.0)
    }
    pub fn stage(self) -> u32 {
        BlockUtils::extract_stage(self.0)
    }
    pub fn with_rotation(self, rotation: &BlockRotation) -> Self {
        Self(BlockUtils::insert_rotation(self.0, rotation))
    }
    pub fn with_stage(self, stage: u32) -> Self {
        assert!(stage <= 15, "stage must fit four bits");
        Self(BlockUtils::insert_stage(self.0, stage))
    }
    pub fn with_waterlogged(self, waterlogged: bool, level: u32) -> Self {
        assert!(level <= 7, "waterlog level must fit three bits");
        Self(BlockUtils::insert_waterlog_level(
            BlockUtils::insert_waterlogged(self.0, waterlogged),
            if waterlogged { level } else { 0 },
        ))
    }
    pub fn is_air(self) -> bool {
        self.id().is_air()
    }
}
impl From<BlockId> for Voxel {
    fn from(id: BlockId) -> Self {
        Self::new(id)
    }
}
