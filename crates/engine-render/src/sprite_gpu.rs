//! GPU-only consumer of the ECS render snapshot. No game state lives here.
use engine_render2d::{RenderFrame, SpriteInstance};
use starfish_render::{RenderContext, render_surface::RenderSurface};
use wgpu::*;

pub struct SpriteGpu {
    pipeline: RenderPipeline,
    buffer: Buffer,
    capacity: u64,
}
impl SpriteGpu {
    const ATTRS: [VertexAttribute; 4] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4];
    fn buffer(device: &Device, capacity: u64) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some("sprite instances"),
            size: capacity,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
    pub fn new(ctx: &RenderContext, surface: &RenderSurface) -> Self {
        let device = ctx.device();
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("sprite shader"),
            source: ShaderSource::Wgsl(include_str!("sprite.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("sprite pipeline"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<SpriteInstance>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &Self::ATTRS,
                })],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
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
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let capacity = 44 * 1024;
        Self {
            pipeline,
            buffer: Self::buffer(device, capacity),
            capacity,
        }
    }
    /// Called only after a successful begin_frame. Records a single sprite pass.
    pub fn draw(
        &mut self,
        ctx: &RenderContext,
        surface: &mut RenderSurface,
        frame: &RenderFrame,
    ) -> Result<(), std::io::Error> {
        let instances = frame.instances();
        if instances.is_empty() {
            return Ok(());
        }
        let count = u32::try_from(instances.len())
            .map_err(|_| std::io::Error::other("too many sprite instances"))?;
        let bytes: &[u8] = bytemuck::cast_slice(instances);
        let required = bytes.len() as u64;
        let device = ctx.device();
        let max = device.limits().max_buffer_size;
        if required > max {
            return Err(std::io::Error::other(
                "sprite buffer exceeds device limit; split batches",
            ));
        }
        if required > self.capacity {
            self.capacity = required
                .checked_next_power_of_two()
                .unwrap_or(required)
                .min(max);
            self.buffer = Self::buffer(device, self.capacity);
        }
        let view = surface
            .get_current_color_texture_view()
            .ok_or_else(|| std::io::Error::other("no acquired surface view"))?;
        ctx.queue().write_buffer(&self.buffer, 0, bytes);
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("sprite encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("sprite pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.buffer.slice(..required));
            pass.draw(0..6, 0..count);
        }
        // Starfish orders this after its clear pass and submits it at present().
        surface.submit_single(encoder.finish());
        Ok(())
    }
}
