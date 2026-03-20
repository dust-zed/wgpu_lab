# QA 02: WGSL 基础语法

## 1. WGSL 基本语法

WGSL 是 WebGPU Shading Language，类似 C 语言：

```wgsl
// 定义结构体
struct VertexInput {
    @location(0) position: vec2<f32>,  // 字段名: 类型
}

// 定义函数
fn 函数名(参数: 类型) -> 返回类型 {
    // 函数体
}
```

### 常用类型

| 类型 | 含义 |
|------|------|
| `f32` | 32位浮点数 |
| `vec2<f32>` | 2个浮点数的向量 |
| `vec3<f32>` | 3个浮点数的向量 |
| `vec4<f32>` | 4个浮点数的向量 |

---

## 2. `@location(N)` 是什么？

**插槽编号**，用于数据传递。Rust 端和 WGSL 端必须对应。

### Rust 端

```rust
wgpu::VertexAttribute {
    shader_location: 0,  // slot 0
    format: wgpu::VertexFormat::Float32x2,
}
```

### WGSL 端

```wgsl
struct VertexInput {
    @location(0) position: vec2<f32>,  // 读取 slot 0
}
```

**两边的数字必须一致！**

---

## 3. Slot 是什么？

**Slot = 绑定点位**，就像插座上的孔。

```
GPU 顶点输入端
┌─────────────────────────────────┐
│  Slot 0    Slot 1    Slot 2    │  ← 多个插槽
│  ┌────┐    ┌────┐    ┌────┐    │
│  │    │    │    │    │    │    │
└──┴────┴────┴────┴────┴────┴────┘
     ↑
     │ 把 Vertex Buffer 插到这里
```

### 代码里的三处对应

**1. 绑定 Buffer 到 Slot**

```rust
render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
//                       ↑
//                       Slot 0
```

**2. 定义 Slot 的数据格式**

```rust
buffers: &[Vertex::desc()],  // 数组索引 0 = Slot 0
```

**3. WGSL 从 Slot 读取**

```wgsl
struct VertexInput {
    @location(0) position: vec2<f32>,  // 从 Slot 0 读取
}
```

### 为什么需要多个 Slot？

可以绑定多个 Vertex Buffer，每个存不同数据：

```rust
// Rust
render_pass.set_vertex_buffer(0, &self.position_buffer);  // Slot 0: 位置
render_pass.set_vertex_buffer(1, &self.color_buffer);     // Slot 1: 颜色
```

```wgsl
// WGSL
struct VertexInput {
    @location(0) position: vec2<f32>,  // Slot 0
    @location(1) color: vec3<f32>,     // Slot 1
}
```

### 总结

| 术语 | 含义 |
|------|------|
| Slot | GPU 顶点输入的绑定槽位（0, 1, 2...） |
| `set_vertex_buffer(0, ...)` | 把 Buffer 绑定到 Slot 0 |
| `@location(0)` | 从 Slot 0 读取数据 |

**Slot 0 → location(0)**，两边数字要对应。

---

## 4. `@builtin(position)` 是什么？

`@builtin` 标记 GPU 内置的特殊变量，`position` 指定是屏幕坐标。

### 常见内置变量

| 写法 | 含义 |
|------|------|
| `@builtin(position)` | 屏幕坐标 |
| `@builtin(vertex_index)` | 顶点索引（第几个顶点） |

### 为什么需要标记？

一个结构体可能有多个字段，GPU 需要知道哪个是屏幕坐标：

```wgsl
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,  // 这个是屏幕坐标！
    @location(0) color: vec3<f32>,                // 普通数据
}
```

---

## 5. 为什么屏幕坐标是 vec4？

```wgsl
out.clip_position = vec4<f32>(in.position, 0.0, 1.0);
//                      ↑          ↑       ↑    ↑
//                    x, y       z=0    w=1
```

| 分量 | 含义 |
|------|------|
| x, y | 屏幕坐标 |
| z | 深度（后续章节） |
| w | 齐次坐标（用于透视除法） |

---

## 6. 顶点着色器 vs 片段着色器

| | 顶点着色器 | 片段着色器 |
|--|-----------|-----------|
| 输入 | Vertex Buffer 数据 | 插值后的数据 |
| 输出 | 屏幕坐标 | 像素颜色 |
| 执行频率 | 每个顶点一次 | 每个像素一次 |

---

## 7. 完整数据流

### 宏观视角：内存 → CPU → 显存

```
┌──────────┐      CPU       ┌──────────┐      GPU       ┌──────────┐
│  内存     │  ──拷贝──->   │   显存    │  ──读取──->   │  着色器  │
│  (RAM)   │               │  (VRAM)   │               │          │
│          │               │           │               │          │
│ vertices │   create_     │  Vertex   │   @location   │  vs_main │
│  数据    │   buffer_init │  Buffer   │     (0)       │          │
└──────────┘      ↑         └──────────┘      ↑         └──────────┘
                  │                          │
               搬运工                      消费者
```

| 阶段 | 位置 | 谁负责 |
|------|------|--------|
| 数据定义 | 内存 (RAM) | Rust 代码 |
| 数据拷贝 | CPU | `create_buffer_init()` |
| 数据存储 | 显存 (VRAM) | Vertex Buffer |
| 数据消费 | GPU | 着色器 |

**CPU 就是搬运工**，把数据从内存搬到显存，然后 GPU 才能用。

### 微观视角：渲染管线内部

```
CPU (Rust)
    │
    │  Vertex { position: [0.0, 0.5] }
    ↓
Vertex Buffer (显存)
    │
    │  @location(0)
    ↓
顶点着色器 (vs_main)
    │
    │  @builtin(position)
    ↓
片段着色器 (fs_main)
    │
    │  @location(0) 输出颜色
    ↓
屏幕像素
```

---

## 8. GPU 如何执行顶点着色器？

**并行执行！** 每个 GPU 核心处理一个顶点，所有核心同时跑 vs_main。

### CPU vs GPU

| | CPU | GPU |
|--|-----|-----|
| 核心数 | 几十个 | 数千个 |
| 执行方式 | 一个接一个 | 同时处理所有 |

### 为什么能并行？

因为 **每个顶点的计算是独立的**：

```wgsl
fn vs_main(in: VertexInput) -> VertexOutput {
    // 处理顶点 A 时，不需要知道顶点 B 的数据
    out.clip_position = vec4<f32>(in.position, 0.0, 1.0);
    return out;
}
```

顶点 A 的结果不依赖顶点 B，所以可以同时算。

### 这就是 SIMD

**SIMD = Single Instruction, Multiple Data**

- 所有核心执行**相同的代码**（vs_main）
- 但输入**不同的数据**（不同的顶点）
- 同时得到**不同的结果**

---

## 9. 顶点数据存在一起，为什么说独立？

需要区分 **存储** 和 **计算** 两个阶段。

### 存储：数据确实在一起

```
Vertex Buffer（一块连续显存）
┌────────────────────────────────────────┐
│ 顶点0 │ 顶点1 │ 顶点2 │ 顶点3 │ ...  │
│[x,y]  │[x,y]  │[x,y]  │[x,y]  │      │
└────────────────────────────────────────┘
        ↑
      数据是连续的，存在同一块显存里
```

### 计算：但每个顶点独立处理

```
         Vertex Buffer
              │
    ┌─────────┼─────────┐
    ↓         ↓         ↓
┌──────┐ ┌──────┐ ┌──────┐
│核心0 │ │核心1 │ │核心2 │  ← GPU 的不同核心
└──────┘ └──────┘ └──────┘
    │         │         │
    ↓         ↓         ↓
  vs_main   vs_main   vs_main   ← 相同代码
    │         │         │
    ↓         ↓         ↓
 顶点0结果  顶点1结果  顶点2结果  ← 独立结果
```

### 比喻

| 概念 | 比喻 |
|------|------|
| Vertex Buffer | 仓库（所有原料放一起） |
| GPU 核心 | 厨师（每人拿一份原料） |
| vs_main | 菜谱（所有人都按同一菜谱做） |
| 独立 | 每个厨师做完自己的菜，不需要等别人 |

### 什么时候顶点之间有关系？

**图元装配阶段**，GPU 把顶点组装成三角形：

```
顶点0 ───┐
         ├──> 三角形1
顶点1 ───┤
         │
顶点2 ───┘
```

这是在**顶点着色器执行完之后**才发生的。
