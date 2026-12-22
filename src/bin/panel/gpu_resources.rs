//! GPU handles may outlive an auxiliary window. The window, surface, vertex
//! buffers, font atlas and all editable state remain owned by each PanelState.
use super::{PanelWindowKind, SHADER, TEXT_SHADER, gpu_init, render};
use render::{PanelVertex, TextVertex};
use std::{
    error::Error,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use winit::{dpi::PhysicalSize, window::Window};

#[cfg(target_os = "linux")]
#[path = "x11_surface.rs"]
mod x11_surface;

pub(super) struct Resources {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    format: wgpu::TextureFormat,
    lost: Arc<AtomicBool>,
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) shape_pipeline: wgpu::RenderPipeline,
    pub(super) text_pipeline: wgpu::RenderPipeline,
}

pub(super) struct WindowGpu {
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) gpu: Arc<Resources>,
}

fn create_surface(
    instance: &wgpu::Instance,
    window: Arc<Window>,
) -> Result<wgpu::Surface<'static>, wgpu::CreateSurfaceError> {
    #[cfg(target_os = "linux")]
    if let Some(surface) = x11_surface::create(instance, &window) {
        if std::env::var_os("SUZAKU_PANEL_SURFACE_DIAGNOSTICS").is_some() {
            eprintln!("Suzaku presentation: dedicated XCB connection");
        }
        return Ok(surface);
    }
    instance.create_surface(window)
}

fn preferred_format(caps: &wgpu::SurfaceCapabilities) -> Option<wgpu::TextureFormat> {
    caps.formats
        .iter()
        .copied()
        .find(wgpu::TextureFormat::is_srgb)
        .or_else(|| caps.formats.first().copied())
}

fn compatible(caps: &wgpu::SurfaceCapabilities, format: wgpu::TextureFormat) -> bool {
    // Preserve Linux's hardware-alpha search if this surface would be opaque.
    preferred_format(caps) == Some(format)
        && !caps.present_modes.is_empty()
        && (!cfg!(target_os = "linux")
            || render::surface_supports_alpha(render::surface_alpha_mode(&caps.alpha_modes)))
}

impl WindowGpu {
    pub(super) async fn create(
        window: Arc<Window>,
        size: PhysicalSize<u32>,
        kind: PanelWindowKind,
        parent: Option<&Arc<Resources>>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut gpu_init = gpu_init::Initialization::new(kind);
        let parent = parent.filter(|gpu| !gpu.lost.load(Ordering::Acquire));
        let instance = parent.map(|gpu| gpu.instance.clone()).unwrap_or_default();
        let surface = gpu_init
            .stage("create-surface")
            .finish(create_surface(&instance, window))?;

        let shared = parent.and_then(|gpu| {
            let caps = gpu.shared_capabilities(&surface)?;
            Some((Arc::clone(gpu), caps))
        });
        let reused = shared.is_some();
        let (gpu, caps) = match shared {
            Some(shared) => shared,
            None => Resources::request(instance, &surface, &mut gpu_init).await?,
        };
        let format = gpu.format;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: render::surface_alpha_mode(&caps.alpha_modes),
            view_formats: vec![],
        };
        surface.configure(&gpu.device, &config);
        if std::env::var_os("SUZAKU_PANEL_SURFACE_DIAGNOSTICS").is_some() {
            eprintln!(
                "Suzaku {kind:?} surface: {:?} ({:?}); format={format:?}; supported alpha={:?}; selected alpha={:?}; shared={reused}",
                gpu.adapter.get_info().name,
                gpu.adapter.get_info().backend,
                caps.alpha_modes,
                config.alpha_mode,
            );
        }

        Ok(Self {
            surface,
            config,
            gpu,
        })
    }
}

impl Resources {
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn presentation_diagnostics(&self) -> String {
        // Only report renderer metadata on a failed test frame. No editor contents.
        let info = self.adapter.get_info();
        format!(
            "{:?} {:?}, device loss reported={}",
            info.backend,
            info.device_type,
            self.lost.load(Ordering::Acquire)
        )
    }

    pub(super) fn shared_capabilities(
        &self,
        surface: &wgpu::Surface<'_>,
    ) -> Option<wgpu::SurfaceCapabilities> {
        if !self.adapter.is_surface_supported(surface) {
            return None;
        }
        let caps = surface.get_capabilities(&self.adapter);
        (compatible(&caps, self.format) && !self.lost.load(Ordering::Acquire)).then_some(caps)
    }

    async fn request(
        instance: wgpu::Instance,
        surface: &wgpu::Surface<'_>,
        gpu_init: &mut gpu_init::Initialization,
    ) -> Result<(Arc<Self>, wgpu::SurfaceCapabilities), Box<dyn Error>> {
        let adapter_stage = gpu_init.stage("request-adapter");
        let mut adapter = adapter_stage.finish(
            instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(surface),
                    force_fallback_adapter: false,
                })
                .await,
        )?;

        let device_descriptor = wgpu::DeviceDescriptor {
            label: Some("suzaku-panel-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            experimental_features: Default::default(),
            trace: Default::default(),
        };
        let mut caps = surface.get_capabilities(&adapter);
        let current_alpha = render::surface_alpha_mode(&caps.alpha_modes);
        // Hybrid-GPU Linux may prefer opaque discrete GLES over integrated Vulkan
        // with native alpha. Prefer alpha-capable hardware, never software solely
        // for transparent corners, and keep the working adapter on device failure.
        let transparent_adapter =
            if cfg!(target_os = "linux") && !render::surface_supports_alpha(current_alpha) {
                instance
                    .enumerate_adapters(wgpu::Backends::all())
                    .into_iter()
                    .filter(|candidate| candidate.is_surface_supported(surface))
                    .find(|candidate| {
                        render::prefer_transparent_adapter(
                            current_alpha,
                            candidate.get_info().device_type,
                            &surface.get_capabilities(candidate).alpha_modes,
                        )
                    })
            } else {
                None
            };
        let transparent_device = if let Some(candidate) = transparent_adapter {
            match gpu_init
                .request_device(&candidate, &device_descriptor, "alpha-preference")
                .await
            {
                Ok(device) => {
                    adapter = candidate;
                    caps = surface.get_capabilities(&adapter);
                    Some(device)
                }
                Err(_) => None,
            }
        } else {
            None
        };
        let (device, queue) = match transparent_device {
            Some(device) => device,
            None => {
                gpu_init
                    .request_device(&adapter, &device_descriptor, "selected-adapter")
                    .await?
            }
        };

        let format = preferred_format(&caps).ok_or("No format for this panel surface")?;
        // A reported device loss rules out future reuse. A lost surface alone
        // still follows the per-window resize/reconfiguration path.
        let lost = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&lost);
        device.set_device_lost_callback(move |_, _| flag.store(true, Ordering::Release));
        let text_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("suzaku-font-atlas-bind-group-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let shape_pipeline = pipeline(
            &device,
            format,
            "suzaku-panel-pipeline",
            SHADER,
            &[],
            PanelVertex::desc(),
        );
        let text_pipeline = pipeline(
            &device,
            format,
            "suzaku-panel-text-pipeline",
            TEXT_SHADER,
            &[&text_bind_group_layout],
            TextVertex::desc(),
        );
        Ok((
            Arc::new(Self {
                instance,
                adapter,
                format,
                lost,
                device,
                queue,
                shape_pipeline,
                text_pipeline,
            }),
            caps,
        ))
    }
}

fn pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    label: &'static str,
    source: &'static str,
    bind_group_layouts: &[&wgpu::BindGroupLayout],
    vertex: wgpu::VertexBufferLayout<'_>,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts,
        push_constant_ranges: &[],
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[vertex],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{CompositeAlphaMode, PresentMode, SurfaceCapabilities, TextureFormat};

    #[test]
    fn reuse_requires_the_same_preferred_format_and_retains_linux_alpha_selection() {
        let srgb = TextureFormat::Bgra8UnormSrgb;
        let linear = TextureFormat::Bgra8Unorm;
        let mut caps = SurfaceCapabilities {
            formats: vec![linear, srgb],
            present_modes: vec![PresentMode::Fifo],
            alpha_modes: vec![CompositeAlphaMode::PreMultiplied],
            ..Default::default()
        };
        assert!(compatible(&caps, srgb));
        assert!(!compatible(&caps, linear));
        caps.alpha_modes = vec![CompositeAlphaMode::Opaque];
        assert_eq!(compatible(&caps, srgb), !cfg!(target_os = "linux"));
        caps.alpha_modes = vec![CompositeAlphaMode::Inherit];
        assert!(compatible(&caps, srgb));
        caps.present_modes.clear();
        assert!(!compatible(&caps, srgb));
        caps.formats.clear();
        assert_eq!(preferred_format(&caps), None);
    }
}
