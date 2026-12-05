use bevy_app::App;
use engine_voxel::prelude::*;
use glam::IVec3;
use voxelize_core::{BlockRotation, LightUtils};

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(VoxelPlugin);
    app
}
fn drain(app: &mut App) {
    for _ in 0..64 {
        app.update();
        let world = app.world();
        if world.resource::<DirtyChunks>().is_empty()
            && world.resource::<VoxelEditQueue>().is_empty()
        {
            return;
        }
    }
    panic!("voxel work did not drain");
}
#[test]
fn original_storage_and_negative_coords() {
    let mut chunk = ChunkData::new(BlockId::AIR);
    assert!(chunk.is_uniform());
    assert!(chunk.set([5, 10, 15], BlockId::STONE));
    assert!(!chunk.is_uniform());
    assert_eq!(chunk.get([5, 10, 15]), Some(BlockId::STONE));
    assert_eq!(chunk.get([0, 0, 0]), Some(BlockId::AIR));
    assert_eq!(chunk.get([32, 0, 0]), None);
    assert!(!chunk.set([5, 10, 15], BlockId::STONE));
    assert_eq!(chunk.revision(), 1);
    assert_eq!(
        split_position(IVec3::new(-1, -32, -33)),
        (IVec3::new(-1, -1, -2), [31, 0, 31])
    );
}
#[test]
fn voxelize_core_roundtrip_in_ecs() {
    let mut app = app();
    let p = IVec3::new(-1, 5, 7);
    load_chunk(app.world_mut(), IVec3::new(-1, 0, 0), BlockId::AIR);
    let voxel = Voxel::new(BlockId::SLAB)
        .with_rotation(&BlockRotation::NY(0.0))
        .with_stage(3);
    assert!(set_voxel(app.world_mut(), p, voxel));
    let read = get_voxel(app.world(), p).unwrap();
    assert_eq!(read, voxel);
    assert_eq!(read.id(), BlockId::SLAB);
    assert_eq!(read.rotation(), BlockRotation::NY(0.0));
    assert_eq!(read.stage(), 3);
    assert_eq!(get_block(app.world(), p), Some(BlockId::SLAB));
    assert_eq!(get_block(app.world(), IVec3::new(33, 0, 0)), None);
    assert!(!set_block(app.world_mut(), p, BlockId(65535)));
    assert_eq!(get_voxel(app.world(), p), Some(voxel));
}
#[test]
fn single_voxel_geometry_and_local_axes() {
    let mut app = app();
    let coord = IVec3::new(-2, 3, 1);
    let local = IVec3::new(1, 7, 19);
    let e = load_chunk(app.world_mut(), coord, BlockId::AIR);
    assert!(set_block(
        app.world_mut(),
        coord * 32 + local,
        BlockId::STONE
    ));
    drain(&mut app);
    let mesh = get_chunk_mesh(app.world(), coord).unwrap();
    assert_eq!(mesh.index_count(), 36);
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for g in &mesh.output.geometries {
        assert_eq!(g.positions.len() % 3, 0);
        for i in &g.indices {
            assert!(*i >= 0 && (*i as usize) < g.positions.len() / 3);
        }
        for p in g.positions.chunks_exact(3) {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
    }
    assert_eq!(lo, [1., 7., 19.]);
    assert_eq!(hi, [2., 8., 20.]);
    assert_eq!(
        app.world().get::<ChunkData>(e).unwrap().revision(),
        mesh.source_revision
    );
}
#[test]
fn seams_all_three_axes_and_unload() {
    // Each pair touches across a chunk boundary. No shared internal quad should remain.
    for (axis, local) in [
        (IVec3::X, IVec3::new(31, 10, 12)),
        (IVec3::Y, IVec3::new(10, 31, 12)),
        (IVec3::Z, IVec3::new(10, 12, 31)),
    ] {
        let mut app = app();
        let a = -axis;
        let b = IVec3::ZERO;
        let pa = a * 32 + local;
        let pb = pa + axis;
        load_chunk(app.world_mut(), a, BlockId::AIR);
        set_block(app.world_mut(), pa, BlockId::STONE);
        drain(&mut app);
        assert_eq!(get_chunk_mesh(app.world(), a).unwrap().index_count(), 36);
        load_chunk(app.world_mut(), b, BlockId::AIR);
        set_block(app.world_mut(), pb, BlockId::STONE);
        assert!(get_chunk_mesh(app.world(), a).is_none());
        drain(&mut app);
        assert_eq!(get_chunk_mesh(app.world(), a).unwrap().index_count(), 30);
        assert_eq!(get_chunk_mesh(app.world(), b).unwrap().index_count(), 30);
        assert!(unload_chunk(app.world_mut(), b));
        drain(&mut app);
        assert_eq!(get_chunk_mesh(app.world(), a).unwrap().index_count(), 36);
        assert_eq!(get_block(app.world(), pb), None);
    }
}
#[test]
fn queue_budget_dirty_dedup_and_idle() {
    let mut app = app();
    let c = IVec3::ZERO;
    load_chunk(app.world_mut(), c, BlockId::AIR);
    drain(&mut app);
    let before = app.world().resource::<VoxelStats>().rebuilt_meshes;
    for i in 0..10 {
        app.world_mut()
            .resource_mut::<VoxelEditQueue>()
            .push(VoxelEdit {
                position: IVec3::new(i + 1, 4, 5),
                voxel: BlockId::STONE.into(),
            });
    }
    drain(&mut app);
    assert_eq!(app.world().resource::<VoxelStats>().applied_edits, 10);
    assert_eq!(
        app.world().resource::<VoxelStats>().rebuilt_meshes,
        before + 1
    );
    app.update();
    assert_eq!(
        app.world().resource::<VoxelStats>().rebuilt_meshes,
        before + 1
    );
    app.world_mut()
        .resource_mut::<VoxelBudget>()
        .edits_per_update = 1;
    for i in 0..2 {
        app.world_mut()
            .resource_mut::<VoxelEditQueue>()
            .push(VoxelEdit {
                position: IVec3::new(i + 1, 4, 5),
                voxel: BlockId::AIR.into(),
            });
    }
    app.update();
    assert_eq!(app.world().resource::<VoxelEditQueue>().len(), 1);
    drain(&mut app);
}
#[test]
fn light_encoding_and_real_mesh_rebuild() {
    let mut app = app();
    let e = load_chunk(app.world_mut(), IVec3::ZERO, BlockId::AIR);
    set_block(app.world_mut(), IVec3::new(3, 3, 3), BlockId::STONE);
    drain(&mut app);
    let packed = LightUtils::insert_red_light(LightUtils::insert_sunlight(0, 8), 11);
    let before = app.world().resource::<VoxelStats>().rebuilt_meshes;
    assert!(set_light(app.world_mut(), IVec3::new(3, 4, 3), packed));
    assert_eq!(
        app.world().get::<ChunkData>(e).unwrap().light([3, 4, 3]),
        Some(packed)
    );
    assert_eq!(LightUtils::extract_sunlight(packed), 8);
    assert_eq!(LightUtils::extract_red_light(packed), 11);
    drain(&mut app);
    assert_eq!(
        app.world().resource::<VoxelStats>().rebuilt_meshes,
        before + 1
    );
    assert!(
        get_chunk_mesh(app.world(), IVec3::ZERO)
            .unwrap()
            .index_count()
            > 0
    );
}
#[test]
fn slab_is_not_a_full_cube() {
    let mut app = app();
    load_chunk(app.world_mut(), IVec3::ZERO, BlockId::AIR);
    set_block(app.world_mut(), IVec3::new(10, 10, 10), BlockId::SLAB);
    drain(&mut app);
    let mesh = get_chunk_mesh(app.world(), IVec3::ZERO).unwrap();
    let ymax = mesh
        .output
        .geometries
        .iter()
        .flat_map(|g| g.positions.chunks_exact(3).map(|p| p[1]))
        .fold(f32::NEG_INFINITY, f32::max);
    assert!((ymax - 10.5).abs() < 0.002, "slab ymax={ymax}");
}
#[test]
fn legacy_block_mesh_still_works() {
    use block_mesh::{GreedyQuadsBuffer, ndshape::ConstShape};
    use engine_voxel::meshing::*;
    let mut voxels = vec![BlockId::AIR; PADDED_VOLUME];
    for z in 1..33 {
        for y in 1..33 {
            for x in 1..33 {
                voxels[PaddedShape::linearize([x, y, z]) as usize] = BlockId::STONE;
            }
        }
    }
    let mut scratch = GreedyQuadsBuffer::new(PADDED_VOLUME);
    assert_eq!(mesh_padded_chunk(&voxels, &mut scratch), 6);
}
