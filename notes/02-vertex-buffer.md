# 第02章：顶点缓冲（Vertex Buffer）

## 概念

### 为什么需要 Vertex Buffer？

之前顶点坐标硬编码在着色器里，无法动态改变。

**Vertex Buffer** = 显存里的一块内存，专门存储顶点数据。

| 对比 | 硬编码 | Vertex Buffer |
|------|--------|---------------|
| 能改吗？ | 不能 | 能 |
| 数据量 | 只能几个 | 成千上万 |
| 类比 | 立即数 | 内存 |

### 数据流

```
CPU (Rust)                 GPU (显存)
┌──────────────┐           ┌──────────────┐
│ vertices:    │  ──写入──> │ Vertex Buffer│
│   [v0, v1,   │           │              │
│    v2, ...]  │           │              │
└──────────────┘           └──────────────┘
                                  │
                                  ↓ 读取
                           ┌──────────────┐
                           │ 顶点着色器    │
                           └──────────────┘
```

## 实现步骤

### 1. 定义顶点结构体

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 2],  // x, y 坐标
}

impl Vertex {
    fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,  // 对应着色器 @location(0)
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}
```

关键点：
- `#[repr(C)]`：保证内存布局是 C 风格
- `bytemuck::Pod`：让结构体可以直接转成字节
- `array_stride`：每个顶点占多少字节
- `shader_location`：对应着色器里的 `@location(N)`

### 2. 创建顶点数据

```rust
const VERTICES: &[Vertex] = &[
    Vertex { position: [0.0, 0.5] },   // 顶部
    Vertex { position: [-0.5, -0.5] }, // 左下
    Vertex { position: [0.5, -0.5] },  // 右下
];
```

### 3. 创建 Vertex Buffer

```rust
let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
    label: Some("Vertex Buffer"),
    contents: bytemuck::cast_slice(VERTICES),
    usage: wgpu::BufferUsages::VERTEX,
});
```

### 4. 修改渲染管线

```rust
vertex: wgpu::VertexState {
    // ...
    buffers: &[Vertex::desc()],  // 告诉 GPU 如何读取顶点
},
```

### 5. 修改着色器

```wgsl
struct VertexInput {
    @location(0) position: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = vec4<f32>(in.position, 0.0, 1.0);
    return out;
}
```

### 6. 绑定 Buffer 并绘制

```rust
render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
render_pass.draw(0..3, 0..1);
```

## 依赖

```toml
[dependencies]
bytemuck = { version = "1", features = ["derive"] }
```

## 文件结构

```
src/
├── main.rs        # 入口
├── app.rs         # App 结构体
├── state.rs       # State + Vertex 定义
├── pipeline.rs    # 渲染管线
└── shader.wgsl    # 着色器
```

---

## 索引缓冲 (Index Buffer)

### 为什么需要索引缓冲？

画正方形需要 2 个三角形 = 6 个顶点，但实际上正方形只有 4 个角。

**问题**：顶点重复，浪费显存。

| 不用索引 | 用索引 |
|---------|--------|
| 6 个顶点 | 4 个顶点 + 6 个索引 |
| 有重复 | 无重复 |

### 概念

**Index Buffer** = 一个索引数组，告诉 GPU "用哪些顶点、按什么顺序画"。

```
Vertex Buffer（4个顶点）      Index Buffer（6个索引）
┌─────────────────┐         ┌─────────────────┐
│ v0: 左上        │         │ 0, 2, 1,        │  ← 三角形1
│ v1: 右上        │  <───   │ 2, 3, 1         │  ← 三角形2
│ v2: 左下        │         │                 │
│ v3: 右下        │         └─────────────────┘
└─────────────────┘
```

### 实现

**1. 定义顶点（4个，不重复）**

```rust
pub const VERTICES_SQUARE: &[Vertex] = &[
    Vertex { position: [-0.5, 0.5] },  // v0: 左上
    Vertex { position: [0.5, 0.5] },   // v1: 右上
    Vertex { position: [-0.5, -0.5] }, // v2: 左下
    Vertex { position: [0.5, -0.5] },  // v3: 右下
];
```

**2. 定义索引（指定顺序）**

```rust
pub const INDICES_SQUARE: &[u16] = &[
    0, 2, 1, // 三角形1: v0 → v2 → v1
    2, 3, 1, // 三角形2: v2 → v3 → v1
];
```

**3. 创建 Index Buffer**

```rust
let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
    label: Some("Index Buffer"),
    contents: bytemuck::cast_slice(INDICES_SQUARE),
    usage: wgpu::BufferUsages::INDEX,
});
```

**4. 绑定并绘制**

```rust
// 绑定索引缓冲，指定索引格式
render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
// 用索引绘制
render_pass.draw_indexed(0..6, 0, 0..1);  // 6 个索引 = 2 个三角形
```

### draw vs draw_indexed

| 方法 | 用途 |
|------|------|
| `draw(0..3, 0..1)` | 直接按顶点顺序画 |
| `draw_indexed(0..6, 0, 0..1)` | 按索引顺序画 |

### 索引格式

| 格式 | 范围 | 适用场景 |
|------|------|---------|
| `Uint16` | 0 ~ 65535 | 大多数情况够用 |
| `Uint32` | 0 ~ 42亿 | 超大模型 |
