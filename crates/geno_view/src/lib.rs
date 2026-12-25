//! Draws a plant: its cells with the walls they share, the soil cut open, the sky.

pub mod pace;
pub mod png;
pub mod scene;

use glam::{Mat4, Vec3, Vec4};
use scene::Scene;
use wgpu::{Buffer, Device, Queue, RenderPipeline, TextureFormat, TextureUsages, TextureView};

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
/// Side of the shadow map, in texels.
const SHADE: u32 = 3072;
/// Vertical field of view, in radians.
const FIELD: f32 = 0.5;
/// Format of the pictures drawn off screen.
pub const STILL: TextureFormat = TextureFormat::Rgba8Unorm;

type Failure = Box<dyn std::error::Error>;

/// A camera turning around a point.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    /// Opens the plant along the line between its two tips.
    pub cut: bool,
}

impl Camera {
    /// Sees everything between two corners, in a picture of the given width over height.
    pub fn framing(low: Vec3, high: Vec3, aspect: f32) -> Self {
        let size = high - low;
        let wide = size.x.hypot(size.z) / aspect;
        let distance = 0.5 * size.y.max(wide).max(30.0) * 1.2 / (FIELD * 0.5).tan();
        Self {
            target: (low + high) * 0.5,
            distance,
            yaw: 0.45,
            pitch: 0.16,
            cut: false,
        }
    }

    fn away(&self) -> Vec3 {
        let (cp, sp) = (self.pitch.cos(), self.pitch.sin());
        Vec3::new(cp * self.yaw.sin(), sp, cp * self.yaw.cos())
    }

    /// The plane that opens the plant, normal and offset: of all those that hold both tips, the one
    /// that faces the camera best. Zero when the plant is whole.
    fn opening(&self, tips: [Option<Vec3>; 2]) -> Vec4 {
        let away = self.away();
        match (self.cut, tips) {
            (false, _) => Vec4::ZERO,
            (true, [Some(up), Some(down)]) => {
                let axis = (up - down).normalize_or(Vec3::Y);
                let facing = away.reject_from_normalized(axis).normalize_or(away);
                facing.extend(facing.dot(up))
            }
            (true, _) => away.extend(away.dot(self.target)),
        }
    }

    /// Goes part of the way to another framing.
    pub fn follow(&mut self, to: &Self, share: f32) {
        self.target += (to.target - self.target) * share;
        self.distance += (to.distance - self.distance) * share;
    }
}

/// The whole plant and the surface of the soil.
pub fn framing(scene: &Scene, aspect: f32) -> Camera {
    Camera::framing(
        scene.low.min(scene.low.with_y(-56.0)),
        scene.high.max(scene.high.with_y(24.0)),
        aspect,
    )
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    clip: [[f32; 4]; 4],
    unclip: [[f32; 4]; 4],
    sun_clip: [[f32; 4]; 4],
    eye: [f32; 4],
    ahead: [f32; 4],
    sun: [f32; 4],
    cut: [f32; 4],
    face: [f32; 4],
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    cells: RenderPipeline,
    shadow: RenderPipeline,
    soil: RenderPipeline,
    views: [Buffer; 2],
    shade: TextureView,
    test: wgpu::Sampler,
}

/// A texture to draw into.
pub fn target(
    device: &Device,
    size: (u32, u32),
    format: TextureFormat,
    usage: TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0.max(1),
            height: size.1.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

/// The graphics card, without a window.
pub fn card() -> Result<(Device, Queue), Failure> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))?;
    open(&adapter)
}

/// Opens a card with room for large plants.
pub fn open(adapter: &wgpu::Adapter) -> Result<(Device, Queue), Failure> {
    Ok(pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits {
                max_storage_buffer_binding_size: 1 << 28,
                max_buffer_size: 1 << 28,
                ..Default::default()
            },
            ..Default::default()
        },
    ))?)
}

impl Renderer {
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let load = |name: &str, text: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            })
        };
        let plant = load("plant", include_str!("../shaders/plant.wgsl"));
        let earth = load("soil", include_str!("../shaders/soil.wgsl"));
        let pipeline =
            |module: &wgpu::ShaderModule, vertex: &str, fragment: &str, colour: bool, deep: bool| {
                let blend = (!deep).then_some(wgpu::BlendState::ALPHA_BLENDING);
                let into = [Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })];
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(fragment),
                    layout: None,
                    vertex: wgpu::VertexState {
                        module,
                        entry_point: Some(vertex),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: deep.then(|| wgpu::DepthStencilState {
                        format: DEPTH,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(wgpu::CompareFunction::Less),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: if colour { &into } else { &[] },
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };
        let block = || {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("view"),
                size: size_of::<View>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let map = target(
            &device,
            (SHADE, SHADE),
            DEPTH,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        );
        Self {
            cells: pipeline(&plant, "body", "paint", true, true),
            shadow: pipeline(&plant, "body", "shadow", false, true),
            soil: pipeline(&earth, "cover", "compose", true, false),
            views: [block(), block()],
            shade: map.create_view(&Default::default()),
            test: device.create_sampler(&wgpu::SamplerDescriptor {
                compare: Some(wgpu::CompareFunction::LessEqual),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            device,
            queue,
        }
    }

    pub fn device(&self) -> &Device {
        &self.device
    }
    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    fn views(&self, scene: &Scene, camera: &Camera, size: (u32, u32)) -> [View; 2] {
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        let away = camera.away();
        let eye = camera.target + away * camera.distance;
        let near = (camera.distance * 0.02).max(0.5);
        let clip = Mat4::perspective_rh(FIELD, aspect, near, camera.distance * 12.0)
            * Mat4::look_at_rh(eye, camera.target, Vec3::Y);
        let flat = Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::Z);
        // The sun stays up on the left of the picture.
        let sun = (flat * 0.55 - Vec3::Y.cross(flat) * 0.6 + Vec3::Y * 0.95).normalize();
        // The shadow map covers the plant above the soil and the shadow it throws.
        let (low, high) = (
            scene.low.with_y(scene.low.y.max(-6.0)),
            scene.high.with_y(scene.high.y.max(2.0)),
        );
        let middle = (low + high) * 0.5;
        let round = (high - low).length() * 0.62 + 6.0;
        let sun_clip = Mat4::orthographic_rh(-round, round, -round, round, 0.0, 4.0 * round)
            * Mat4::look_at_rh(middle + sun * 2.0 * round, middle, Vec3::Y);
        let view = View {
            clip: clip.to_cols_array_2d(),
            unclip: clip.inverse().to_cols_array_2d(),
            sun_clip: sun_clip.to_cols_array_2d(),
            eye: eye.extend(0.0).to_array(),
            ahead: [0.0, 0.0, 0.0, FIELD / size.1.max(1) as f32],
            sun: sun.extend(0.0).to_array(),
            cut: camera.opening(scene.tips).to_array(),
            face: flat.extend(-3.0).to_array(),
        };
        let shade = View {
            clip: view.sun_clip,
            eye: [0.0, 0.0, 0.0, 1.0],
            ahead: (-sun).extend(0.0).to_array(),
            cut: [0.0; 4],
            ..view
        };
        [view, shade]
    }

    /// Draws the scene into `colour`, `size` pixels wide and high. One picture at a time: the camera of
    /// the picture being drawn sits on the card.
    pub fn draw(&mut self, scene: &Scene, camera: &Camera, colour: &TextureView, size: (u32, u32)) {
        use wgpu::util::{BufferInitDescriptor, DeviceExt};
        let views = self.views(scene, camera, size);
        for (buffer, view) in self.views.iter().zip(&views) {
            self.queue.write_buffer(buffer, 0, bytemuck::bytes_of(view));
        }
        let store = |bytes: &[u8]| {
            self.device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents: bytes,
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let bodies = store(bytemuck::cast_slice(&scene.bodies));
        let walls = store(bytemuck::cast_slice(&scene.walls));
        let deep = target(
            &self.device,
            size,
            DEPTH,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let group = |pipeline: &RenderPipeline, at: u32, entries: &[wgpu::BindingResource]| {
            let entries: Vec<_> = entries
                .iter()
                .enumerate()
                .map(|(k, r)| wgpu::BindGroupEntry {
                    binding: k as u32,
                    resource: r.clone(),
                })
                .collect();
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(at),
                entries: &entries,
            })
        };
        let shade = wgpu::BindingResource::TextureView(&self.shade);
        let test = wgpu::BindingResource::Sampler(&self.test);
        let body = |k: usize| {
            [
                self.views[k].as_entire_binding(),
                bodies.as_entire_binding(),
                walls.as_entire_binding(),
            ]
        };
        let cast = group(&self.shadow, 0, &body(1));
        let seen = group(&self.cells, 0, &body(0));
        let lit = group(&self.cells, 1, &[shade.clone(), test.clone()]);
        let around = group(&self.soil, 0, &[self.views[0].as_entire_binding()]);
        let behind = group(
            &self.soil,
            1,
            &[shade, test, wgpu::BindingResource::TextureView(&deep)],
        );
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let count = scene.bodies.len() as u32;
        // The shadows, the plant, then the sky and the soil around it.
        let steps: [(Option<wgpu::LoadOp<wgpu::Color>>, Option<&TextureView>); 3] = [
            (None, Some(&self.shade)),
            (Some(wgpu::LoadOp::Clear(wgpu::Color::BLACK)), Some(&deep)),
            (Some(wgpu::LoadOp::Load), None),
        ];
        for (k, (load, depth)) in steps.into_iter().enumerate() {
            let into = [load.map(|load| wgpu::RenderPassColorAttachment {
                view: colour,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: if k == 0 { &[] } else { &into },
                depth_stencil_attachment: depth.map(|view| wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            match k {
                0 => {
                    pass.set_pipeline(&self.shadow);
                    pass.set_bind_group(0, &cast, &[]);
                    pass.draw(0..36, 0..count);
                }
                1 => {
                    pass.set_pipeline(&self.cells);
                    pass.set_bind_group(0, &seen, &[]);
                    pass.set_bind_group(1, &lit, &[]);
                    pass.draw(0..36, 0..count);
                }
                _ => {
                    pass.set_pipeline(&self.soil);
                    pass.set_bind_group(0, &around, &[]);
                    pass.set_bind_group(1, &behind, &[]);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        self.queue.submit([encoder.finish()]);
    }

    /// Draws one picture off screen at twice its size and hands it back reduced: `width * height`
    /// RGBA pixels, rows from the top. The renderer must have been made for `STILL`.
    pub fn still(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, Failure> {
        let (w, h) = (width * 2, height * 2);
        let colour = target(
            &self.device,
            (w, h),
            STILL,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        );
        self.draw(scene, camera, &colour.create_view(&Default::default()), (w, h));
        // Rows of a texture copy are padded to 256 bytes.
        let row = (w * 4).div_ceil(256) * 256;
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("still"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            colour.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            colour.size(),
        );
        let index = self.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            // The receiver only goes away if this function already returned an error.
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: Some(std::time::Duration::from_secs(120)),
        })?;
        receiver.recv()??;
        let big = slice.get_mapped_range()?;
        let at = |x: u32, y: u32, k: u32| u32::from(big[(y * row + x * 4 + k) as usize]);
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                for k in 0..4 {
                    let (x, y) = (2 * x, 2 * y);
                    let sum = at(x, y, k) + at(x + 1, y, k) + at(x, y + 1, k) + at(x + 1, y + 1, k);
                    out.push(((sum + 2) / 4) as u8);
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHY: a plane through the middle of the plant missed the stem as soon as the plant leaned.
    #[test]
    fn the_cut_goes_through_both_tips_however_the_plant_leans() {
        for (up, down) in [
            (Vec3::new(40.0, 170.0, 25.0), Vec3::new(3.0, -210.0, -8.0)),
            (Vec3::new(-28.0, -10.0, 4.0), Vec3::new(19.0, -14.0, -2.0)),
        ] {
            for yaw in [0.0, 0.45, 2.0, 4.5] {
                let mut camera = Camera::framing(down.min(up), down.max(up), 0.75);
                (camera.yaw, camera.cut) = (yaw, true);
                let plane = camera.opening([Some(up), Some(down)]);
                for tip in [up, down] {
                    let gap = plane.truncate().dot(tip) - plane.w;
                    assert!(gap.abs() < 1e-2, "the plane passes {gap} away from a tip");
                }
                assert!(plane.truncate().dot(camera.away()) > 0.0, "it opens the far side");
            }
        }
    }
}
