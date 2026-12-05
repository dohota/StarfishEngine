use bevy_ecs::prelude::*;
use glam::IVec3;

use crate::block::BlockId;

pub const CHUNK_SIZE: usize = 32;

pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkCoord(pub IVec3);

#[derive(Debug, Clone)]
pub enum ChunkStorage {
    Uniform(BlockId),
    Dense(Box<[BlockId]>),
}

#[derive(Component, Debug, Clone)]
pub struct ChunkData {
    storage: ChunkStorage,
    revision: u64,
}

impl ChunkData {
    pub fn new(fill: BlockId) -> Self {
        Self {
            storage: ChunkStorage::Uniform(fill),
            revision: 0,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    #[inline]
    fn index(local: [usize; 3]) -> Option<usize> {
        let [x, y, z] = local;

        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return None;
        }

        Some(x + y * CHUNK_SIZE + z * CHUNK_SIZE * CHUNK_SIZE)
    }

    #[inline]
    pub fn get(&self, local: [usize; 3]) -> Option<BlockId> {
        let index = Self::index(local)?;

        Some(match &self.storage {
            ChunkStorage::Uniform(block) => *block,
            ChunkStorage::Dense(blocks) => blocks[index],
        })
    }

    pub fn set(&mut self, local: [usize; 3], block: BlockId) -> bool {
        let Some(index) = Self::index(local) else {
            return false;
        };

        if self.get(local) == Some(block) {
            return false;
        }

        if let ChunkStorage::Uniform(fill) = &self.storage {
            self.storage = ChunkStorage::Dense(vec![*fill; CHUNK_VOLUME].into_boxed_slice());
        }

        if let ChunkStorage::Dense(blocks) = &mut self.storage {
            blocks[index] = block;
        }

        self.revision += 1;

        true
    }

    pub fn is_uniform(&self) -> bool {
        matches!(&self.storage, ChunkStorage::Uniform(_))
    }
}
