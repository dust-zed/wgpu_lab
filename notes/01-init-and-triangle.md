# 01 - wgpu 初始化与基础三角形

## 概念总览

```
┌─────────────────────────────────────────────────────────────┐
│                        初始化流程                            │
│                                                             │
│   Instance → Surface → Adapter → Device/Queue → Configure  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## 1. Instance（实例）

**是什么**: wgpu 的入口点，负责查询系统支持的图形后端。

**类比**: 显卡驱动管理器，去操作系统问"你支持 Vulkan？Metal？DX12？"

```rust
let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
    backends: wgpu::Backends::all(),  // 启用所有后端
    ..Default::default()
});
```

## 2. Surface（表面）

**是什么**: 连接操作系统窗口系统和 GPU 的桥梁。

**类比**: 一块画布，GPU 往上面画画，画完系统把画布贴到窗口上。

```rust
let surface = instance.create_surface(window.clone()).unwrap();
```

**关键点**: Surface 只是个空壳，必须调用 `configure()` 才会分配真正的显存。

## 3. Adapter（适配器）

**是什么**: 物理显卡的抽象/代言人。

**类比**: 一张具体显卡（比如 RTX 3080）。

```rust
let adapter = instance
    .request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),  // 高性能还是省电
        compatible_surface: Some(&surface),  // 必须兼容我们的 surface
        force_fallback_adapter: false,  // 不用软件模拟
    })
    .await
    .unwrap();
```

## 4. Device & Queue（设备 & 队列）

**Device**: 逻辑显卡，用于创建各种资源（纹理、缓冲、着色器）。
**Queue**: 命令队列，GPU 是异步的，命令写好塞进队列，GPU 自己取走执行。

**类比**:
- Device = 工厂（生产资源）
- Queue = 快递站（投递任务）

```rust
let (device, queue) = adapter
    .request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        label: None,
        ..Default::default()
    })
    .await
    .unwrap();
```

## 5. Surface Configuration（表面配置）

**是什么**: 和系统协商画布的格式、大小、同步方式。

```rust
let config = wgpu::SurfaceConfiguration {
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,  // 作为渲染目标
    format: surface_format,  // 颜色格式（如 Bgra8UnormSrgb）
    width: size.width,
    height: size.height,
    present_mode: surface_caps.present_modes[0],  // 垂直同步等
    alpha_mode: surface_caps.alpha_modes[0],
    view_formats: vec![],
    desired_maximum_frame_latency: 2,  // 双缓冲/三缓冲
};
surface.configure(&device, &config);  // 这一步才真正分配显存！
```

---

## 渲染管线（Render Pipeline）

渲染管线定义了如何把 3D 数据变成屏幕上的像素。

```
┌──────────┐    ┌──────────────┐    ┌─────────────┐
│ 顶点数据 │ -> │ 顶点着色器   │ -> │ 光栅化      │
└──────────┘    │ (vs_main)    │    │ (自动)      │
                └──────────────┘    └─────────────┘
                                          │
                                          v
                ┌──────────────┐    ┌─────────────┐
                │ 输出像素颜色 │ <- │ 片元着色器  │
                └──────────────┘    │ (fs_main)   │
                                    └─────────────┘
```

### 创建管线

```rust
let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("Render Pipeline"),
    layout: Some(&render_pipeline_layout),  // 资源绑定布局

    // 顶点着色器阶段
    vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),  // 入口函数名
        buffers: &[],  // 顶点缓冲布局（目前用 vertex_index 内置变量）
    },

    // 片元着色器阶段
    fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        targets: &[Some(wgpu::ColorTargetState {
            format: config.format,  // 输出格式必须和 surface 一致
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
        })],
    }),

    // 图元配置
    primitive: wgpu::PrimitiveState {
        topology: wgpu::PrimitiveTopology::TriangleList,  // 每三个顶点一个三角形
        front_face: wgpu::FrontFace::Ccw,  // 逆时针为正面
        cull_mode: Some(wgpu::Face::Back),  // 剔除背面
        ..Default::default()
    },

    // 多重采样（抗锯齿用）
    multisample: wgpu::MultisampleState {
        count: 1,  // 1 = 不启用多重采样
        ..Default::default()
    },

    depth_stencil: None,  // 暂不需要深度缓冲
});
```

---

## 渲染循环（Render Loop）

每帧执行的流程：

```rust
fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
    // 1. 获取画布（从交换链拿一张空闲纹理）
    let output = self.surface.get_current_texture()?;

    // 2. 创建视图（告诉 GPU 怎么看待这张纹理）
    let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

    // 3. 创建命令录制器
    let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Render Encoder"),
    });

    // 4. 开始渲染通道
    {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(Color { r: 0.1, g: 0.1, b: 0.1, a: 1.0 }),  // 清屏颜色
                    store: wgpu::StoreOp::Store,  // 保存结果
                },
                ..Default::default()
            })],
            ..Default::default()
        });

        // 设置管线并绘制
        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.draw(0..3, 0..1);  // 绘制 3 个顶点，1 个实例
    }  // 离开作用域，渲染通道结束

    // 5. 提交命令
    self.queue.submit(std::iter::once(encoder.finish()));

    // 6. 呈现到屏幕
    output.present();

    Ok(())
}
```

---

## WGSL 着色器

```wgsl
// 顶点输出结构体
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,  // 裁剪空间坐标
    @location(0) color: vec3<f32>,  // 传递给片元着色器的颜色
};

// 顶点着色器
@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;

    // 根据 vertex_index 确定顶点位置（硬编码三角形）
    if (in_vertex_index == 0u) {
        out.clip_position = vec4<f32>(0.0, 0.5, 0.0, 1.0);   // 顶部
        out.color = vec3<f32>(1.0, 0.0, 0.0);  // 红
    } else if (in_vertex_index == 1u) {
        out.clip_position = vec4<f32>(-0.5, -0.5, 0.0, 1.0); // 左下
        out.color = vec3<f32>(0.0, 1.0, 0.0);  // 绿
    } else {
        out.clip_position = vec4<f32>(0.5, -0.5, 0.0, 1.0);  // 右下
        out.color = vec3<f32>(0.0, 0.0, 1.0);  // 蓝
    }

    return out;
}

// 片元着色器
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);  // 直接使用插值后的颜色
}
```

**关键概念**:
- `@builtin(vertex_index)`: 内置变量，GPU 自动传入当前顶点索引
- `@builtin(position)`: 裁剪空间坐标，范围 [-1, 1]
- `@location(0)`: 用户自定义的输入/输出槽位，顶点和片元着色器通过这个传递数据

---

## 要点总结

1. **初始化顺序不能乱**: Instance → Surface → Adapter → Device/Queue → Configure
2. **Surface 必须配置**: `configure()` 才分配显存
3. **GPU 是异步的**: 命令先录制，再提交，GPU 自己执行
4. **渲染通道**: 所有绘制操作必须在 `begin_render_pass` 和作用域结束之间
5. **坐标系统**: 裁剪空间，中心是 (0, 0)，范围 [-1, 1]

---

## 下一步

[02-vertex-buffer.md](./02-vertex-buffer.md) - 学习如何用顶点缓冲传递数据，而不是在着色器里硬编码。
