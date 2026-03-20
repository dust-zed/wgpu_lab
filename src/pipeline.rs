/// 创建渲染管线
///
/// 渲染管线告诉 GPU：
/// 1. 用哪个着色器
/// 2. 画什么图元（三角形，线条等）
/// 3. 输出到什么格式的纹理
pub fn create_render_pipeline(
    device: &wgpu::Device,
    surface_format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    // 1. 加载着色器
    //  include_str! 在编译时把文件内容读成字符串，打包二进制
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });

    // 2. 创建管线布局
    // 告诉 GPU 我们需要绑定哪些资源（纹理、uniform buffer 等）
    // 目前简单画三角形，不需要额外资源，所以是空的
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Render Pipeline Layout"),
        bind_group_layouts: &[],
        immediate_size: 0,
    });

    // 3. 创建渲染管线
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Render Pipeline"),
        layout: Some(&layout),
        // 顶点着色器配置
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"), // 着色器入口函数名
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[crate::vertex::Vertex::desc()], // 顶点布局
        },
        // 片元着色器配置 （决定像素颜色）
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: surface_format, // 必须和 Surface 格式一致
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        // 图元配置：怎么把顶点组装成图形
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList, // 每三个顶点一个三角形
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,  // 逆时针为正面
            cull_mode: Some(wgpu::Face::Back), // 剔除背面
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None, // 暂时不要深度测试
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}
