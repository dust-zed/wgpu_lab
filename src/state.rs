use crate::pipeline;
use std::sync::Arc;
use wgpu::{Color, util::DeviceExt};
use winit::window::Window;

// --- 定义 State 结构体
// 所以图形资源都由这个结构体持有，防止被自动释放
pub struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    // window 必须在最后，因为 surface 引用了 window，Rust 要求 window 活得比 surface 久
    window: Arc<Window>,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    num_indices: u32, // 索引数量
}

impl State {
    /// 初始化所有 wgpu 资源
    pub async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();

        // === 1. Instance ===
        // wgpu的入口，负责查询系统支持的图形后端 （Vulkan、Metal、 DX12）
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        // === 2. Surface ===
        // 连接操作系统窗口和 GPU 的桥梁
        let surface = instance.create_surface(window.clone()).unwrap();

        // === 3. Adapter ===
        // 物理显卡的代言人，用来查询显卡能力
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        // === 4. Device & Queue ===
        // Device: 逻辑指令， 创建纹理、缓冲、着色器都找它
        //  Queue：指令队列，GPU 异步执行，命令写好后塞进队列
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                label: None,
                ..Default::default()
            })
            .await
            .unwrap();

        // === Surface 配置 ===
        // 协商： 颜色空间、垂直同步， 尺寸等
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // 创建 Vertex Buffer
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(crate::vertex::VERTICES_SQUARE), // 把顶点数据转成字节
            usage: wgpu::BufferUsages::VERTEX,                              // 标记用途
        });

        // 创建 Index Buffer
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(crate::vertex::INDICES_SQUARE),
            usage: wgpu::BufferUsages::INDEX,
        });

        // === 6. 创建渲染管线 ===
        let render_pipeline = pipeline::create_render_pipeline(&device, config.format);

        Self {
            window,
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            num_indices: 6,
        }
    }

    /// 窗口大小改变时重新配置 Surface
    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// 渲染每一帧
    /// 每帧执行 60 次（取决于屏幕刷新率）
    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        // 1. 获取画布 （从 Surface 拿一张可用的纹理）
        let output = self.surface.get_current_texture()?;

        // 2. 创建视图 （告诉 GPU 把这块显存当颜色纹理看）
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // 3. 创建 指令录制器
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // 4. 开启渲染通道， 录制绘制指令
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // 画之前：清屏为深蓝色
                        load: wgpu::LoadOp::Clear(Color {
                            r: 0.1,
                            g: 0.1,
                            b: 0.1,
                            a: 1.0,
                        }),
                        // 画之后： 保存结果
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..6, 0, 0..1); // 画6个顶点（2 个三角形）
        } // 离开作用域，渲染通道结束

        // 5. 提交指令给 GPU
        self.queue.submit(std::iter::once(encoder.finish()));

        // 6. 显示到屏幕
        output.present();

        Ok(())
    }

    pub fn size(&self) -> winit::dpi::PhysicalSize<u32> {
        self.size
    }
}
