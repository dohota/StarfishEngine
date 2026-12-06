//! Presentation only: consume the real Voxelize mesh output, never regenerate blocks.
use engine::prelude::*;
use engine::render::{RenderContext, render_surface::RenderSurface, wgpu};
use engine::voxel::prelude::{CHUNK_SIZE, ChunkCoord, ChunkMesh};
use glam::{IVec3, Mat4, Vec3};
use std::collections::{HashMap, HashSet};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

#[derive(Default)]
struct CpuMesh {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

fn palette(id: u32) -> [f32; 3] {
    match id {
        1 => [0.43, 0.45, 0.48], // stone
        2 => [0.38, 0.20, 0.10], // dirt
        3 => [0.18, 0.46, 0.09], // grass
        4 => [0.24, 0.62, 0.78], // glass: opaque debug color for now
        5 => [0.66, 0.60, 0.48], // slab
        _ => [0.8, 0.1, 0.7],
    }
}

fn convert(coord: IVec3, mesh: &ChunkMesh) -> Result<CpuMesh, String> {
    let mut out = CpuMesh {
        vertices: Vec::with_capacity(mesh.vertex_count()),
        indices: Vec::with_capacity(mesh.index_count()),
    };
    let offset = coord.as_vec3() * CHUNK_SIZE as f32;
    for g in &mesh.output.geometries {
        if g.positions.len() % 3 != 0 || g.indices.len() % 3 != 0 {
            return Err("malformed Voxelize geometry".into());
        }
        let n = g.positions.len() / 3;
        let base = u32::try_from(out.vertices.len()).map_err(|_| "too many vertices")?;
        let color = palette(g.voxel);
        for p in g.positions.chunks_exact(3) {
            let pos = Vec3::new(p[0], p[1], p[2]) + offset;
            if !pos.is_finite() {
                return Err("non-finite mesh position".into());
            }
            out.vertices.push(Vertex {
                position: pos.to_array(),
                color,
            });
        }
        for &i in &g.indices {
            let index = u32::try_from(i).map_err(|_| "negative mesh index")?;
            if index as usize >= n {
                return Err("mesh index out of range".into());
            }
            out.indices
                .push(base.checked_add(index).ok_or("mesh index overflow")?);
        }
    }
    Ok(out)
}

/// Reusable staging resource. No persistent duplicate voxel world.
#[derive(Resource, Default)]
pub struct MeshChanges {
    active: HashSet<Entity>,
    uploads: Vec<(Entity, Result<CpuMesh, String>)>,
}

/// Changed<ChunkMesh> observes replacement after neighbour edits, even when the
/// centre chunk's source_revision stays unchanged. No vertex copying on idle updates.
pub fn extract(
    mut changes: ResMut<MeshChanges>,
    active: Query<Entity, (With<ChunkMesh>, With<ChunkCoord>)>,
    changed: Query<(Entity, &ChunkCoord, &ChunkMesh), Changed<ChunkMesh>>,
) {
    changes.active.clear();
    changes.active.extend(active.iter());
    for (entity, coord, mesh) in &changed {
        changes.uploads.push((entity, convert(coord.0, mesh)));
    }
}

struct GpuMesh {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}

pub struct TerrainGpu {
    pipeline: RenderPipeline,
    camera: Buffer,
    bindings: BindGroup,
    meshes: HashMap<Entity, GpuMesh>,
}
impl TerrainGpu {
    const ATTRS: [VertexAttribute; 2] = wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3];
    pub fn new(ctx: &RenderContext, surface: &RenderSurface) -> Self {
        let device = ctx.device();
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("voxel desktop shader"),
            source: ShaderSource::Wgsl(include_str!("terrain.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("voxel desktop pipeline"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &Self::ATTRS,
                })],
            },
            // Double-sided debug rendering to avoid assuming winding for custom faces.
            primitive: PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: surface.depth_format(),
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: surface.sample_count(),
                ..Default::default()
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: surface.color_format(),
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let camera = device.create_buffer(&BufferDescriptor {
            label: Some("voxel camera"),
            size: 64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: Some("voxel camera bindings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            camera,
            bindings,
            meshes: HashMap::new(),
        }
    }
    pub fn sync(
        &mut self,
        ctx: &RenderContext,
        changes: &mut MeshChanges,
    ) -> Result<(), std::io::Error> {
        self.meshes
            .retain(|entity, _| changes.active.contains(entity));
        for (entity, mesh) in changes.uploads.drain(..) {
            if !changes.active.contains(&entity) {
                continue;
            }
            let mesh = mesh.map_err(std::io::Error::other)?;
            if mesh.indices.is_empty() {
                self.meshes.remove(&entity);
                continue;
            }
            let count = u32::try_from(mesh.indices.len())
                .map_err(|_| std::io::Error::other("too many mesh indices"))?;
            let vertex_bytes: &[u8] = bytemuck::cast_slice(&mesh.vertices);
            let index_bytes: &[u8] = bytemuck::cast_slice(&mesh.indices);
            let device = ctx.device();
            if vertex_bytes.len() as u64 > device.limits().max_buffer_size
                || index_bytes.len() as u64 > device.limits().max_buffer_size
            {
                return Err(std::io::Error::other("chunk mesh exceeds GPU buffer limit"));
            }
            let vertices = device.create_buffer(&BufferDescriptor {
                label: Some("chunk vertices"),
                size: vertex_bytes.len() as u64,
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let indices = device.create_buffer(&BufferDescriptor {
                label: Some("chunk indices"),
                size: index_bytes.len() as u64,
                usage: BufferUsages::INDEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            ctx.queue().write_buffer(&vertices, 0, vertex_bytes);
            ctx.queue().write_buffer(&indices, 0, index_bytes);
            println!(
                "Uploaded chunk {:?}: {} vertices, {} triangles",
                entity,
                mesh.vertices.len(),
                count / 3
            );
            self.meshes.insert(
                entity,
                GpuMesh {
                    vertices,
                    indices,
                    count,
                },
            );
        }
        Ok(())
    }
    pub fn draw(
        &self,
        ctx: &RenderContext,
        surface: &mut RenderSurface,
        view_proj: Mat4,
    ) -> Result<(), std::io::Error> {
        let color = surface
            .get_current_color_texture_view()
            .ok_or_else(|| std::io::Error::other("missing color view"))?;
        let depth = surface
            .get_current_depth_texture_view()
            .ok_or_else(|| std::io::Error::other("missing depth view"))?;
        ctx.queue().write_buffer(
            &self.camera,
            0,
            bytemuck::cast_slice(&view_proj.to_cols_array()),
        );
        let mut encoder = ctx
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("voxel desktop encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("voxel terrain pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &color,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            for mesh in self.meshes.values() {
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.count, 0, 0..1);
            }
        }
        surface.submit_single(encoder.finish());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::voxel::prelude::{BlockId, VoxelPlugin, get_chunk_mesh, load_chunk, set_block};
    #[test]
    fn real_mesher_output_becomes_indexed_world_mesh() {
        let mut app = create_app();
        app.add_plugins(VoxelPlugin);
        let coord = IVec3::new(-1, 0, 0);
        load_chunk(app.world_mut(), coord, BlockId::AIR);
        set_block(app.world_mut(), IVec3::new(-2, 7, 19), BlockId::STONE);
        prepare_app(&mut app);
        app.update();
        let mesh = get_chunk_mesh(app.world(), coord).expect("mesh generated");
        let converted = convert(coord, mesh).unwrap();
        assert_eq!(converted.indices.len(), 36);
        assert!(
            converted
                .vertices
                .iter()
                .all(|v| v.position[0] >= -2.0 && v.position[0] <= -1.0)
        );
        assert!(converted.vertices.iter().all(|v| v.position[1] >= 7.0
            && v.position[1] <= 8.0
            && v.position[2] >= 19.0
            && v.position[2] <= 20.0));
    }
    #[test]
    fn extraction_updates_neighbours_and_skips_idle() {
        let mut app = create_app();
        app.add_plugins(VoxelPlugin);
        app.init_resource::<MeshChanges>();
        app.add_systems(PostUpdate, extract.after(engine::voxel::VoxelSet::Mesh));
        let a = load_chunk(app.world_mut(), IVec3::ZERO, BlockId::AIR);
        let b = load_chunk(app.world_mut(), IVec3::X, BlockId::AIR);
        set_block(app.world_mut(), IVec3::new(31, 7, 19), BlockId::STONE);
        set_block(app.world_mut(), IVec3::new(32, 7, 19), BlockId::STONE);
        prepare_app(&mut app);
        app.update();
        assert_eq!(app.world().resource::<MeshChanges>().uploads.len(), 2);
        app.world_mut()
            .resource_mut::<MeshChanges>()
            .uploads
            .clear();
        app.update();
        assert!(app.world().resource::<MeshChanges>().uploads.is_empty());
        let rev = app.world().get::<ChunkMesh>(a).unwrap().source_revision;
        set_block(app.world_mut(), IVec3::new(32, 7, 19), BlockId::AIR);
        app.update();
        let changes = app.world().resource::<MeshChanges>();
        assert!(changes.uploads.iter().any(|(e, _)| *e == a));
        assert!(changes.uploads.iter().any(|(e, _)| *e == b));
        assert_eq!(
            app.world().get::<ChunkMesh>(a).unwrap().source_revision,
            rev
        );
    }
}
