//! Desktop integration demo. The terrain is owned exclusively by engine_voxel.
mod gpu;

use engine::platform::{Event, Window, input_bridge::apply_input_event, next_frame};
use engine::prelude::*;
use engine::render::{Color, RenderEntry};
use engine::voxel::prelude::*;
use glam::{IVec3, Mat4, Quat, Vec3, Vec4};

#[derive(Component)]
struct FlyCamera {
    yaw: f32,
    pitch: f32,
}

#[derive(Resource)]
struct SelectedBlock(BlockId);

fn seed_world(world: &mut World) {
    // Four finite, adjacent 32^3 chunks, including negative coordinates.
    for z in -1..=0 {
        for x in -1..=0 {
            load_chunk(world, IVec3::new(x, 0, z), BlockId::AIR);
        }
    }
    for z in -32i32..32 {
        for x in -32i32..32 {
            let height = if x.abs() <= 10 && z.abs() <= 10 {
                5
            } else {
                (5.0 + 2.4 * (x as f32 * 0.19).sin() + 1.8 * (z as f32 * 0.16).cos()).round() as i32
            }
            .clamp(1, 10);
            for y in 0..height {
                let id = if y == height - 1 {
                    BlockId::GRASS
                } else if y >= height - 3 {
                    BlockId::DIRT
                } else {
                    BlockId::STONE
                };
                set_block(world, IVec3::new(x, y, z), id);
            }
        }
    }
    // A stone house spanning the x=0 and z=0 chunk seams.
    for z in -4..=4 {
        for x in -5..=5 {
            for y in 5..=8 {
                if x == -5 || x == 5 || z == -4 || z == 4 {
                    if z == 4 && x == 0 && y < 7 {
                        continue;
                    }
                    set_block(world, IVec3::new(x, y, z), BlockId::STONE);
                }
            }
            set_block(world, IVec3::new(x, 9, z), BlockId::SLAB);
        }
    }
}

fn view_projection(t: &Transform, viewport: &Viewport) -> Mat4 {
    let aspect = viewport.width.max(1) as f32 / viewport.height.max(1) as f32;
    let view = Mat4::from_rotation_translation(t.rotation, t.translation).inverse();
    Mat4::perspective_rh(65.0_f32.to_radians(), aspect, 0.1, 250.0) * view
}

fn fly(
    input: Res<InputState>,
    time: Res<Time>,
    mut cameras: Query<(&mut FlyCamera, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut camera, mut transform) in &mut cameras {
        camera.yaw -= input.axis(Key::Left, Key::Right) * 1.7 * dt;
        camera.pitch = (camera.pitch + input.axis(Key::Down, Key::Up) * 1.7 * dt).clamp(-1.5, 1.5);
        transform.rotation =
            Quat::from_rotation_y(camera.yaw) * Quat::from_rotation_x(camera.pitch);
        let forward = Quat::from_rotation_y(camera.yaw) * Vec3::NEG_Z;
        let right = Quat::from_rotation_y(camera.yaw) * Vec3::X;
        let direction = forward * input.axis(Key::S, Key::W)
            + right * input.axis(Key::A, Key::D)
            + Vec3::Y * input.axis(Key::Q, Key::E);
        transform.translation += direction.normalize_or_zero() * 12.0 * dt;
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Hit {
    block: IVec3,
    previous_air: Option<IVec3>,
}

/// Grid DDA, deliberately stops at unloaded space. Full-cell picking, including slabs.
fn raycast(
    mut read: impl FnMut(IVec3) -> Option<BlockId>,
    origin: Vec3,
    direction: Vec3,
    range: f32,
) -> Option<Hit> {
    let dir = direction.try_normalize()?;
    let o = origin.to_array();
    let d = dir.to_array();
    let mut cell = origin.floor().as_ivec3();
    let c = cell.to_array();
    let step: [i32; 3] = std::array::from_fn(|i| {
        if d[i] > 0.0 {
            1
        } else if d[i] < 0.0 {
            -1
        } else {
            0
        }
    });
    let delta: [f32; 3] = std::array::from_fn(|i| {
        if step[i] == 0 {
            f32::INFINITY
        } else {
            1.0 / d[i].abs()
        }
    });
    let mut next: [f32; 3] = std::array::from_fn(|i| {
        if step[i] == 0 {
            f32::INFINITY
        } else {
            ((c[i] as f32 + if step[i] > 0 { 1.0 } else { 0.0 }) - o[i]) / d[i]
        }
    });
    let mut previous_air = None;
    loop {
        if !read(cell)?.is_air() {
            return Some(Hit {
                block: cell,
                previous_air,
            });
        }
        previous_air = Some(cell);
        // On ties choose a deterministic axis, so the placement cell stays face-adjacent.
        let axis = if next[0] <= next[1] && next[0] <= next[2] {
            0
        } else if next[1] <= next[2] {
            1
        } else {
            2
        };
        if next[axis] > range {
            return None;
        }
        match axis {
            0 => cell.x += step[0],
            1 => cell.y += step[1],
            _ => cell.z += step[2],
        }
        next[axis] += delta[axis];
    }
}

fn edit(
    input: Res<InputState>,
    viewport: Res<Viewport>,
    cameras: Query<&Transform, With<FlyCamera>>,
    voxels: VoxelReader,
    mut edits: ResMut<VoxelEditQueue>,
    mut selected: ResMut<SelectedBlock>,
) {
    if input.just_pressed(Key::Space) {
        selected.0 = match selected.0 {
            BlockId::STONE => BlockId::DIRT,
            BlockId::DIRT => BlockId::GRASS,
            BlockId::GRASS => BlockId::SLAB,
            _ => BlockId::STONE,
        };
        println!("Selected: {:?}", selected.0);
    }
    let remove = input.mouse_just_pressed(MouseButton::Left);
    let place = input.mouse_just_pressed(MouseButton::Right);
    if (!remove && !place) || viewport.width == 0 || viewport.height == 0 {
        return;
    }
    let Ok(t) = cameras.single() else {
        return;
    };
    let [x, y] = input
        .cursor
        .unwrap_or([viewport.width as f64 * 0.5, viewport.height as f64 * 0.5]);
    if x < 0.0 || y < 0.0 || x >= viewport.width as f64 || y >= viewport.height as f64 {
        return;
    }
    let nx = (2.0 * x / viewport.width as f64 - 1.0) as f32;
    let ny = (1.0 - 2.0 * y / viewport.height as f64) as f32;
    let p = view_projection(t, &viewport).inverse() * Vec4::new(nx, ny, 1.0, 1.0);
    let direction = p.truncate() / p.w - t.translation;
    if let Some(hit) = raycast(|p| voxels.block(p), t.translation, direction, 40.0) {
        if remove {
            edits.push(VoxelEdit {
                position: hit.block,
                voxel: BlockId::AIR.into(),
            });
        } else if let Some(pos) = hit.previous_air {
            edits.push(VoxelEdit {
                position: pos,
                voxel: selected.0.into(),
            });
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let window = Window::builder()
        .title("StarfishEngine - Voxel Desktop")
        .size((1280, 720))
        .build()
        .expect("window creation failed");
    let (context, _access, mut surface) =
        RenderEntry::async_new(&window, Default::default(), Default::default()).await?;
    let mut gpu = gpu::TerrainGpu::new(&context, &surface);
    let mut app = create_app();
    app.add_plugins((InputPlugin, VoxelPlugin));
    app.init_resource::<gpu::MeshChanges>();
    app.insert_resource(Viewport {
        width: 1280,
        height: 720,
    });
    app.insert_resource(SelectedBlock(BlockId::STONE));
    app.world_mut().spawn((
        FlyCamera {
            yaw: 0.60,
            pitch: -0.53,
        },
        Transform::from_xyz(22.0, 22.0, 29.0),
    ));
    seed_world(app.world_mut());
    app.add_systems(Update, (fly, edit).chain());
    // The mesh system updates CPU geometry first; extraction observes changed meshes.
    app.add_systems(PostUpdate, gpu::extract.after(VoxelSet::Mesh));
    prepare_app(&mut app);
    println!(
        "WASD fly horizontally; Q/E down/up; arrows look; mouse L/R remove/place; Space selects block; Esc exits."
    );
    let mut drawable = true;
    loop {
        let mut resize = None;
        {
            let mut input = app.world_mut().resource_mut::<InputState>();
            input.begin_frame();
            while let Some(event) = window.poll_event() {
                apply_input_event(&mut input, &event);
                match event {
                    Event::CloseRequested => return Ok(()),
                    Event::Resized { width, height } => resize = Some((width, height)),
                    _ => {}
                }
            }
            if input.just_pressed(Key::Escape) {
                return Ok(());
            }
        }
        if let Some((w, h)) = resize {
            drawable = w > 0 && h > 0;
            if drawable {
                surface.resize(w, h);
            }
        }
        let (width, height) = if drawable { surface.size() } else { (0, 0) };
        *app.world_mut().resource_mut::<Viewport>() = Viewport { width, height };
        app.update();
        if app.should_exit().is_some() {
            return Ok(());
        }
        // Always consume staged changes, even when the window is occluded.
        gpu.sync(
            &context,
            &mut app.world_mut().resource_mut::<gpu::MeshChanges>(),
        )?;
        if drawable
            && surface.begin_frame(
                Color {
                    r: 0.34,
                    g: 0.56,
                    b: 0.81,
                    a: 1.0,
                },
                1.0,
            )
        {
            let mut query = app
                .world_mut()
                .query_filtered::<&Transform, With<FlyCamera>>();
            let t = query.single(app.world())?;
            gpu.draw(
                &context,
                &mut surface,
                view_projection(t, app.world().resource::<Viewport>()),
            )?;
            surface.present();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        next_frame().await;
    }
}

fn main() {
    engine::platform::block_on(run()).expect("Voxel desktop failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_grid_and_face_adjacent_placement() {
        let stone = IVec3::new(-2, 0, 0);
        let hit = raycast(
            |p| {
                Some(if p == stone {
                    BlockId::STONE
                } else {
                    BlockId::AIR
                })
            },
            Vec3::new(0.5, 0.5, 0.5),
            Vec3::NEG_X,
            5.0,
        )
        .unwrap();
        assert_eq!(hit.block, stone);
        assert_eq!(hit.previous_air, Some(IVec3::new(-1, 0, 0)));
    }
    #[test]
    fn unloaded_is_not_air() {
        assert!(
            raycast(
                |p| if p.x == 0 { Some(BlockId::AIR) } else { None },
                Vec3::splat(0.5),
                Vec3::X,
                5.0
            )
            .is_none()
        );
    }
}
