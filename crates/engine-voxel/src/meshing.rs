use crate::{
    block::BlockId,
    chunk::{CHUNK_SIZE, ChunkData, default_light},
    registry::BlockRegistry,
    world::{ChunkIndex, DirtyChunks, VoxelBudget, VoxelStats},
};
use bevy_ecs::prelude::*;
use glam::IVec3;
use voxelize_core::{BlockRotation, BlockUtils, LightColor, LightUtils, VoxelAccess};
use voxelize_mesher::{MeshOutput, compute_section_connectivity, mesh_space_greedy};

// Compatibility with the previous example/benchmark; NOT used by the runtime.
use block_mesh::ndshape::ConstShape3u32;
use block_mesh::{GreedyQuadsBuffer, RIGHT_HANDED_Y_UP_CONFIG, greedy_quads};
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

/// Borrow 27 ECS chunks once. Mesher operates in local coordinates (no large f32
/// world positions, no ECS lookup or HashMap lookup in the inner voxel loop).
struct Neighborhood<'a> {
    chunks: [Option<&'a ChunkData>; 27],
}
impl<'a> Neighborhood<'a> {
    fn new(world: &'a World, center: IVec3) -> Self {
        let index = world.resource::<ChunkIndex>();
        Self {
            chunks: std::array::from_fn(|i| {
                let offset = IVec3::new(
                    (i % 3) as i32 - 1,
                    ((i / 3) % 3) as i32 - 1,
                    (i / 9) as i32 - 1,
                );
                index
                    .entity(center + offset)
                    .and_then(|e| world.get::<ChunkData>(e))
            }),
        }
    }
    #[inline]
    fn locate(&self, x: i32, y: i32, z: i32) -> Option<(&ChunkData, [usize; 3])> {
        let n = CHUNK_SIZE as i32;
        let [cx, cy, cz] = [x, y, z].map(|v| v.div_euclid(n) + 1);
        if !(0..3).contains(&cx) || !(0..3).contains(&cy) || !(0..3).contains(&cz) {
            return None;
        }
        let chunk = self.chunks[(cx + 3 * cy + 9 * cz) as usize]?;
        Some((chunk, [x, y, z].map(|v| v.rem_euclid(n) as usize)))
    }
    #[inline]
    fn packed_light(&self, x: i32, y: i32, z: i32) -> u32 {
        self.locate(x, y, z)
            .and_then(|(c, p)| c.light(p))
            .unwrap_or_else(default_light)
    }
}
impl VoxelAccess for Neighborhood<'_> {
    #[inline]
    fn get_raw_voxel(&self, x: i32, y: i32, z: i32) -> u32 {
        self.locate(x, y, z)
            .and_then(|(c, p)| c.voxel(p))
            .map_or(0, |v| v.raw())
    }
    fn get_voxel(&self, x: i32, y: i32, z: i32) -> u32 {
        BlockUtils::extract_id(self.get_raw_voxel(x, y, z))
    }
    fn get_voxel_rotation(&self, x: i32, y: i32, z: i32) -> BlockRotation {
        BlockUtils::extract_rotation(self.get_raw_voxel(x, y, z))
    }
    fn get_voxel_stage(&self, x: i32, y: i32, z: i32) -> u32 {
        BlockUtils::extract_stage(self.get_raw_voxel(x, y, z))
    }
    fn get_voxel_waterlogged(&self, x: i32, y: i32, z: i32) -> bool {
        BlockUtils::extract_waterlogged(self.get_raw_voxel(x, y, z))
    }
    fn get_voxel_fluid_level(&self, x: i32, y: i32, z: i32) -> u32 {
        BlockUtils::extract_fluid_level(self.get_raw_voxel(x, y, z))
    }
    fn get_sunlight(&self, x: i32, y: i32, z: i32) -> u32 {
        LightUtils::extract_sunlight(self.packed_light(x, y, z))
    }
    fn get_torch_light(&self, x: i32, y: i32, z: i32, color: LightColor) -> u32 {
        let l = self.packed_light(x, y, z);
        match color {
            LightColor::Sunlight => LightUtils::extract_sunlight(l),
            LightColor::Red => LightUtils::extract_red_light(l),
            LightColor::Green => LightUtils::extract_green_light(l),
            LightColor::Blue => LightUtils::extract_blue_light(l),
        }
    }
    //fn get_all_lights(&self,x:i32,y:i32,z:i32)->(u32,u32,u32) { LightUtils::extract_all(self.packed_light(x,y,z)) }
    fn get_all_lights(&self, x: i32, y: i32, z: i32) -> (u32, u32, u32, u32) {
        LightUtils::extract_all(self.packed_light(x, y, z))
    }
    // Coordinates are local to the center chunk. Return a conservative upper bound.
    fn get_max_height(&self, _x: i32, _z: i32) -> u32 {
        (2 * CHUNK_SIZE - 1) as u32
    }
    fn contains(&self, x: i32, y: i32, z: i32) -> bool {
        // Missing chunks are virtual air FOR MESHING ONLY, including AO samples.
        let n = CHUNK_SIZE as i32;
        [x, y, z].into_iter().all(|v| (-n..2 * n).contains(&v))
    }
}
#[derive(Component)]
pub struct ChunkMesh {
    pub source_revision: u64,
    pub output: MeshOutput,
}
impl ChunkMesh {
    pub fn index_count(&self) -> usize {
        self.output.geometries.iter().map(|g| g.indices.len()).sum()
    }
    pub fn vertex_count(&self) -> usize {
        self.output
            .geometries
            .iter()
            .map(|g| g.positions.len() / 3)
            .sum()
    }
    pub fn triangle_count(&self) -> usize {
        self.index_count() / 3
    }
}
/// Only returns a mesh if all dependency edits have been processed.
pub fn get_chunk_mesh(world: &World, coord: IVec3) -> Option<&ChunkMesh> {
    if world.resource::<DirtyChunks>().contains(coord) {
        return None;
    }
    let e = world.resource::<ChunkIndex>().entity(coord)?;
    let mesh = world.get::<ChunkMesh>(e)?;
    (world.get::<ChunkData>(e)?.revision() == mesh.source_revision).then_some(mesh)
}
/// Synchronous, budgeted baseline. No async result can overwrite current terrain.
/// Later replace this system with snapshot tasks + dependency generation checks.
pub(crate) fn rebuild_dirty_meshes(world: &mut World) {
    let limit = world.resource::<VoxelBudget>().meshes_per_update;
    for _ in 0..limit {
        let Some(coord) = world.resource_mut::<DirtyChunks>().pop() else {
            break;
        };
        let Some(entity) = world.resource::<ChunkIndex>().entity(coord) else {
            continue;
        };
        let Some(data) = world.get::<ChunkData>(entity) else {
            continue;
        };
        let revision = data.revision();
        let output = if data.is_uniform_air() {
            MeshOutput {
                geometries: Vec::new(),
                connectivity: voxelize_mesher::CONNECTIVITY_FULL,
            }
        } else {
            let space = Neighborhood::new(world, coord);
            let registry = world.resource::<BlockRegistry>().mesher();
            let min = [0; 3];
            let max = [CHUNK_SIZE as i32; 3];
            // Actual Voxelize calls; max is exclusive. Output uses chunk-local positions.
            MeshOutput {
                geometries: mesh_space_greedy(&min, &max, &space, registry),
                connectivity: compute_section_connectivity(&min, &max, &space, registry),
            }
        };
        world.entity_mut(entity).insert(ChunkMesh {
            source_revision: revision,
            output,
        });
        world.resource_mut::<VoxelStats>().rebuilt_meshes += 1;
    }
}
