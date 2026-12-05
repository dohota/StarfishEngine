use crate::block::BlockId;
use bevy_ecs::prelude::*;
use voxelize_core::{AABB, BlockFace, CornerData, UV};
use voxelize_mesher::{Block, Registry};

/// One authoritative geometry registry. Game metadata can be keyed by BlockId later.
#[derive(Resource)]
pub struct BlockRegistry(Registry);
impl BlockRegistry {
    pub fn mesher(&self) -> &Registry {
        &self.0
    }
    pub fn contains(&self, id: BlockId) -> bool {
        self.0.has_type(u32::from(id.0))
    }
}
impl Default for BlockRegistry {
    fn default() -> Self {
        let mut registry = Registry::new(
            [
                (BlockId::AIR, "air", 0.0, false),
                (BlockId::STONE, "stone", 1.0, true),
                (BlockId::DIRT, "dirt", 1.0, true),
                (BlockId::GRASS, "grass", 1.0, true),
                (BlockId::GLASS, "glass", 1.0, false),
                (BlockId::SLAB, "slab", 0.5, false),
            ]
            .into_iter()
            .map(|(id, name, height, opaque)| {
                (u32::from(id.0), make_block(id, name, height, opaque))
            })
            .collect(),
        );
        registry.build_cache();
        Self(registry)
    }
}
fn make_block(id: BlockId, name: &str, h: f32, opaque: bool) -> Block {
    let empty = id.is_air();
    let faces = if empty {
        Vec::new()
    } else {
        // Four corners in a triangle-strip-compatible order, with outward normals.
        let definitions = [
            (
                "px",
                [1, 0, 0],
                [[1., h, 1.], [1., 0., 1.], [1., h, 0.], [1., 0., 0.]],
            ),
            (
                "nx",
                [-1, 0, 0],
                [[0., h, 0.], [0., 0., 0.], [0., h, 1.], [0., 0., 1.]],
            ),
            (
                "py",
                [0, 1, 0],
                [[0., h, 1.], [1., h, 1.], [0., h, 0.], [1., h, 0.]],
            ),
            (
                "ny",
                [0, -1, 0],
                [[1., 0., 1.], [0., 0., 1.], [1., 0., 0.], [0., 0., 0.]],
            ),
            (
                "pz",
                [0, 0, 1],
                [[0., 0., 1.], [1., 0., 1.], [0., h, 1.], [1., h, 1.]],
            ),
            (
                "nz",
                [0, 0, -1],
                [[1., 0., 0.], [0., 0., 0.], [1., h, 0.], [0., h, 0.]],
            ),
        ];
        definitions
            .into_iter()
            .map(|(face, dir, positions)| {
                let uv = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
                let mut f = BlockFace::new(
                    face.into(),
                    false,
                    false,
                    dir,
                    std::array::from_fn(|i| CornerData {
                        pos: positions[i],
                        uv: uv[i],
                    }),
                );
                f.range = UV {
                    start_u: 0.,
                    end_u: 1.,
                    start_v: 0.,
                    end_v: 1.,
                };
                f
            })
            .collect()
    };
    Block {
        id: u32::from(id.0),
        name: name.into(),
        name_lower: name.into(),
        rotatable: id == BlockId::SLAB,
        y_rotatable: false,
        is_empty: empty,
        is_fluid: false,
        is_waterloggable: false,
        is_waterlogging_fluid: false,
        is_opaque: opaque,
        is_see_through: !opaque,
        is_transparent: [!opaque; 6],
        transparent_standalone: false,
        occludes_fluid: opaque,
        is_plant: false,
        stack_group: 0,
        faces,
        aabbs: if empty {
            vec![]
        } else {
            vec![AABB {
                min_x: 0.,
                min_y: 0.,
                min_z: 0.,
                max_x: 1.,
                max_y: h,
                max_z: 1.,
            }]
        },
        dynamic_patterns: None,
    }
}
