use std::collections::HashMap;

use bevy_ecs::prelude::*;
use glam::IVec3;

use crate::{
    block::BlockId,
    chunk::{CHUNK_SIZE, ChunkCoord, ChunkData},
};

#[derive(Resource, Default)]
pub struct ChunkIndex {
    chunks: HashMap<IVec3, Entity>,
}

impl ChunkIndex {
    pub fn entity(&self, coord: IVec3) -> Option<Entity> {
        self.chunks.get(&coord).copied()
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }
}

pub fn split_position(position: IVec3) -> (IVec3, [usize; 3]) {
    let size = CHUNK_SIZE as i32;

    let chunk = IVec3::new(
        position.x.div_euclid(size),
        position.y.div_euclid(size),
        position.z.div_euclid(size),
    );

    let local = [
        position.x.rem_euclid(size) as usize,
        position.y.rem_euclid(size) as usize,
        position.z.rem_euclid(size) as usize,
    ];

    (chunk, local)
}

pub fn load_chunk(world: &mut World, coord: IVec3, fill: BlockId) -> Entity {
    if let Some(entity) = world.resource::<ChunkIndex>().entity(coord) {
        return entity;
    }

    let entity = world.spawn((ChunkCoord(coord), ChunkData::new(fill))).id();

    world
        .resource_mut::<ChunkIndex>()
        .chunks
        .insert(coord, entity);

    entity
}

pub fn get_block(world: &World, position: IVec3) -> Option<BlockId> {
    let (coord, local) = split_position(position);

    let entity = world.resource::<ChunkIndex>().entity(coord)?;

    world.get::<ChunkData>(entity)?.get(local)
}

pub fn set_block(world: &mut World, position: IVec3, block: BlockId) -> bool {
    let (coord, local) = split_position(position);

    let Some(entity) = world.resource::<ChunkIndex>().entity(coord) else {
        return false;
    };

    let Some(mut chunk) = world.get_mut::<ChunkData>(entity) else {
        return false;
    };

    chunk.set(local, block)
}
