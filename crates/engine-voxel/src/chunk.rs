use crate::block::{BlockId, Voxel};
use bevy_ecs::prelude::*;
use glam::IVec3;
use voxelize_core::LightUtils;

pub const CHUNK_SIZE: usize = 32;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkCoord(pub IVec3);
#[derive(Debug, Clone)]
pub enum ChunkStorage {
    Uniform(Voxel),
    Dense(Box<[Voxel]>),
}
#[derive(Component, Debug, Clone)]
pub struct ChunkData {
    storage: ChunkStorage,
    // None means uniform placeholder daylight. Real propagation is a later system.
    lights: Option<Box<[u32]>>,
    revision: u64,
}
pub fn default_light() -> u32 {
    LightUtils::insert_sunlight(0, 15)
}
impl ChunkData {
    pub fn new(fill: BlockId) -> Self {
        Self::filled(fill.into())
    }
    pub fn filled(fill: Voxel) -> Self {
        Self {
            storage: ChunkStorage::Uniform(fill),
            lights: None,
            revision: 0,
        }
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    #[inline]
    fn index([x, y, z]: [usize; 3]) -> Option<usize> {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return None;
        }
        Some(x + CHUNK_SIZE * (y + CHUNK_SIZE * z))
    }
    #[inline]
    pub fn voxel(&self, local: [usize; 3]) -> Option<Voxel> {
        let i = Self::index(local)?;
        Some(match &self.storage {
            ChunkStorage::Uniform(v) => *v,
            ChunkStorage::Dense(v) => v[i],
        })
    }
    pub fn get(&self, local: [usize; 3]) -> Option<BlockId> {
        self.voxel(local).map(Voxel::id)
    }
    /// For standalone chunk construction. In an ECS world use world::set_block/set_voxel
    /// or VoxelEditQueue so dirty neighbours are invalidated.
    pub fn set(&mut self, local: [usize; 3], block: BlockId) -> bool {
        self.set_voxel(local, block.into())
    }
    pub fn set_voxel(&mut self, local: [usize; 3], voxel: Voxel) -> bool {
        let Some(i) = Self::index(local) else {
            return false;
        };
        if self.voxel(local) == Some(voxel) {
            return false;
        }
        if let ChunkStorage::Uniform(fill) = &self.storage {
            self.storage = ChunkStorage::Dense(vec![*fill; CHUNK_VOLUME].into_boxed_slice());
        }
        if let ChunkStorage::Dense(data) = &mut self.storage {
            data[i] = voxel;
        }
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub fn is_uniform(&self) -> bool {
        matches!(&self.storage, ChunkStorage::Uniform(_))
    }
    pub fn is_uniform_air(&self) -> bool {
        matches!(&self.storage, ChunkStorage::Uniform(v) if v.is_air())
    }
    #[inline]
    pub fn light(&self, local: [usize; 3]) -> Option<u32> {
        let i = Self::index(local)?;
        Some(self.lights.as_ref().map_or_else(default_light, |v| v[i]))
    }
    pub(crate) fn set_light(&mut self, local: [usize; 3], packed: u32) -> bool {
        let Some(i) = Self::index(local) else {
            return false;
        };
        if self.light(local) == Some(packed) {
            return false;
        }
        let lights = self
            .lights
            .get_or_insert_with(|| vec![default_light(); CHUNK_VOLUME].into_boxed_slice());
        lights[i] = packed;
        self.revision = self.revision.wrapping_add(1);
        true
    }
}
