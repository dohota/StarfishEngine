use crate::{
    block::{BlockId, Voxel},
    chunk::{CHUNK_SIZE, ChunkCoord, ChunkData},
    registry::BlockRegistry,
};
use bevy_ecs::prelude::*;
use glam::IVec3;
use std::collections::{HashMap, HashSet, VecDeque};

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
#[derive(Resource, Default)]
pub struct DirtyChunks {
    queue: VecDeque<IVec3>,
    pending: HashSet<IVec3>,
}
impl DirtyChunks {
    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn contains(&self, coord: IVec3) -> bool {
        self.pending.contains(&coord)
    }
    fn push(&mut self, coord: IVec3) {
        if self.pending.insert(coord) {
            self.queue.push_back(coord);
        }
    }
    pub(crate) fn pop(&mut self) -> Option<IVec3> {
        while let Some(c) = self.queue.pop_front() {
            if self.pending.remove(&c) {
                return Some(c);
            }
        }
        None
    }
    fn remove(&mut self, coord: IVec3) {
        self.pending.remove(&coord);
        // Unloading is not the hot per-voxel path. Remove any obsolete queue entries.
        self.queue.retain(|c| *c != coord);
    }
}
pub fn split_position(position: IVec3) -> (IVec3, [usize; 3]) {
    let n = CHUNK_SIZE as i32;
    (
        IVec3::new(
            position.x.div_euclid(n),
            position.y.div_euclid(n),
            position.z.div_euclid(n),
        ),
        [
            position.x.rem_euclid(n) as usize,
            position.y.rem_euclid(n) as usize,
            position.z.rem_euclid(n) as usize,
        ],
    )
}
fn mark_loaded(world: &mut World, coord: IVec3) {
    if world.resource::<ChunkIndex>().entity(coord).is_some() {
        world.resource_mut::<DirtyChunks>().push(coord);
    }
}
fn mark_neighborhood(world: &mut World, coord: IVec3) {
    for z in -1..=1 {
        for y in -1..=1 {
            for x in -1..=1 {
                mark_loaded(world, coord + IVec3::new(x, y, z));
            }
        }
    }
}
fn mark_edit(world: &mut World, coord: IVec3, local: [usize; 3]) {
    // Face, edge and corner neighbours matter for ambient occlusion as well as faces.
    let bounds = local.map(|v| {
        (
            if v == 0 { -1 } else { 0 },
            if v == CHUNK_SIZE - 1 { 1 } else { 0 },
        )
    });
    for z in bounds[2].0..=bounds[2].1 {
        for y in bounds[1].0..=bounds[1].1 {
            for x in bounds[0].0..=bounds[0].1 {
                mark_loaded(world, coord + IVec3::new(x, y, z));
            }
        }
    }
}
pub fn load_chunk(world: &mut World, coord: IVec3, fill: BlockId) -> Entity {
    assert!(
        world.resource::<BlockRegistry>().contains(fill),
        "unregistered block ID"
    );
    if let Some(e) = world.resource::<ChunkIndex>().entity(coord) {
        return e;
    }
    let e = world.spawn((ChunkCoord(coord), ChunkData::new(fill))).id();
    world.resource_mut::<ChunkIndex>().chunks.insert(coord, e);
    mark_neighborhood(world, coord);
    e
}
/// Does not save terrain. A persistence system must save before calling this.
pub fn unload_chunk(world: &mut World, coord: IVec3) -> bool {
    let Some(e) = world.resource_mut::<ChunkIndex>().chunks.remove(&coord) else {
        return false;
    };
    world.resource_mut::<DirtyChunks>().remove(coord);
    let _ = world.despawn(e);
    mark_neighborhood(world, coord);
    true
}
pub fn get_voxel(world: &World, pos: IVec3) -> Option<Voxel> {
    let (c, p) = split_position(pos);
    let e = world.resource::<ChunkIndex>().entity(c)?;
    world.get::<ChunkData>(e)?.voxel(p)
}
pub fn get_block(world: &World, pos: IVec3) -> Option<BlockId> {
    get_voxel(world, pos).map(Voxel::id)
}
pub fn set_block(world: &mut World, pos: IVec3, id: BlockId) -> bool {
    set_voxel(world, pos, id.into())
}
pub fn set_voxel(world: &mut World, pos: IVec3, v: Voxel) -> bool {
    if !world.resource::<BlockRegistry>().contains(v.id()) {
        return false;
    }
    let (c, p) = split_position(pos);
    let Some(e) = world.resource::<ChunkIndex>().entity(c) else {
        return false;
    };
    let Some(mut data) = world.get_mut::<ChunkData>(e) else {
        return false;
    };
    if !data.set_voxel(p, v) {
        return false;
    }
    mark_edit(world, c, p);
    true
}
pub fn set_light(world: &mut World, pos: IVec3, packed: u32) -> bool {
    let (c, p) = split_position(pos);
    let Some(e) = world.resource::<ChunkIndex>().entity(c) else {
        return false;
    };
    let Some(mut data) = world.get_mut::<ChunkData>(e) else {
        return false;
    };
    if !data.set_light(p, packed) {
        return false;
    }
    mark_edit(world, c, p);
    true
}
#[derive(Debug, Clone, Copy)]
pub struct VoxelEdit {
    pub position: IVec3,
    pub voxel: Voxel,
}
#[derive(Resource, Default)]
pub struct VoxelEditQueue {
    queue: VecDeque<VoxelEdit>,
}
impl VoxelEditQueue {
    pub fn push(&mut self, edit: VoxelEdit) {
        self.queue.push_back(edit);
    }
    pub fn len(&self) -> usize {
        self.queue.len()
    }
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}
#[derive(Resource)]
pub struct VoxelBudget {
    pub edits_per_update: usize,
    pub meshes_per_update: usize,
}
impl Default for VoxelBudget {
    fn default() -> Self {
        Self {
            edits_per_update: 4096,
            meshes_per_update: 2,
        }
    }
}
#[derive(Resource, Default)]
pub struct VoxelStats {
    pub applied_edits: u64,
    pub unchanged_or_rejected_edits: u64,
    pub rebuilt_meshes: u64,
}
pub(crate) fn apply_edits(world: &mut World) {
    let limit = world.resource::<VoxelBudget>().edits_per_update;
    for _ in 0..limit {
        let Some(edit) = world.resource_mut::<VoxelEditQueue>().queue.pop_front() else {
            break;
        };
        let changed = set_voxel(world, edit.position, edit.voxel);
        let mut stats = world.resource_mut::<VoxelStats>();
        if changed {
            stats.applied_edits += 1;
        } else {
            stats.unchanged_or_rejected_edits += 1;
        }
    }
}

/// Read-only ECS system parameter. Multiple non-conflicting systems can use it.
#[derive(bevy_ecs::system::SystemParam)]
pub struct VoxelReader<'w, 's> {
    index: Res<'w, ChunkIndex>,
    chunks: Query<'w, 's, &'static ChunkData>,
}
impl VoxelReader<'_, '_> {
    pub fn voxel(&self, pos: IVec3) -> Option<Voxel> {
        let (coord, local) = split_position(pos);
        self.chunks
            .get(self.index.entity(coord)?)
            .ok()?
            .voxel(local)
    }
    pub fn block(&self, pos: IVec3) -> Option<BlockId> {
        self.voxel(pos).map(Voxel::id)
    }
    pub fn light(&self, pos: IVec3) -> Option<u32> {
        let (coord, local) = split_position(pos);
        self.chunks
            .get(self.index.entity(coord)?)
            .ok()?
            .light(local)
    }
}
