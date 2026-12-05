use bevy_app::App;
use engine_voxel::prelude::*;
use glam::IVec3;
use voxelize_core::BlockRotation;

fn drain(app: &mut App) {
    for _ in 0..128 {
        app.update();
        let w = app.world();
        if w.resource::<DirtyChunks>().is_empty() && w.resource::<VoxelEditQueue>().is_empty() {
            return;
        }
    }
    panic!("voxel work did not drain");
}
fn report(app: &App, label: &str) {
    let w = app.world();
    println!("\n{label}");
    for x in [-1, 0] {
        let c = IVec3::new(x, 0, 0);
        if let Some(m) = get_chunk_mesh(w, c) {
            println!(
                "Chunk {c:?}: {} vertices, {} triangles, revision {}, connectivity {:#x}",
                m.vertex_count(),
                m.triangle_count(),
                m.source_revision,
                m.output.connectivity
            );
        }
    }
    let s = w.resource::<VoxelStats>();
    println!(
        "chunks={}, edits={}, meshes rebuilt={}",
        w.resource::<ChunkIndex>().len(),
        s.applied_edits,
        s.rebuilt_meshes
    );
}
fn main() {
    let mut app = App::new();
    app.add_plugins(VoxelPlugin);
    for x in [-1, 0] {
        load_chunk(app.world_mut(), IVec3::new(x, 0, 0), BlockId::AIR);
    }
    // Queue edits exactly as a future ECS player/system would. No manual mesh calls.
    for z in 0..8 {
        for x in -8..8 {
            app.world_mut()
                .resource_mut::<VoxelEditQueue>()
                .push(VoxelEdit {
                    position: IVec3::new(x, 0, z),
                    voxel: BlockId::GRASS.into(),
                });
        }
    }
    for x in -3..=3 {
        app.world_mut()
            .resource_mut::<VoxelEditQueue>()
            .push(VoxelEdit {
                position: IVec3::new(x, 1, 3),
                voxel: BlockId::STONE.into(),
            });
    }
    let p = IVec3::new(2, 1, 5);
    let v = Voxel::new(BlockId::SLAB)
        .with_rotation(&BlockRotation::NY(0.))
        .with_stage(2);
    app.world_mut()
        .resource_mut::<VoxelEditQueue>()
        .push(VoxelEdit {
            position: p,
            voxel: v,
        });
    drain(&mut app);
    assert_eq!(get_voxel(app.world(), p), Some(v));
    report(&app, "Voxelize Core + Mesher: initial world");
    let before = app.world().resource::<VoxelStats>().rebuilt_meshes;
    app.world_mut()
        .resource_mut::<VoxelEditQueue>()
        .push(VoxelEdit {
            position: IVec3::new(-1, 1, 3),
            voxel: BlockId::AIR.into(),
        });
    drain(&mut app);
    assert_eq!(
        get_block(app.world(), IVec3::new(-1, 1, 3)),
        Some(BlockId::AIR)
    );
    assert_eq!(
        app.world().resource::<VoxelStats>().rebuilt_meshes,
        before + 2
    );
    report(
        &app,
        "After boundary edit: both chunks rebuilt automatically",
    );
    app.update();
    assert_eq!(
        app.world().resource::<VoxelStats>().rebuilt_meshes,
        before + 2
    );
    println!("Idle update: no unnecessary meshing. All demo assertions passed.");
}
