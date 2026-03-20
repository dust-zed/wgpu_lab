# QA 01: Pipeline、Surface 与 Render Pass

## 1. Pipeline vs Pipeline Layout 的区别？

### 简单比喻

| 概念 | 比喻 | 作用 |
|------|------|------|
| **Pipeline Layout** | 插座面板 | 定义需要"插"哪些外部资源 |
| **Render Pipeline** | 完整的电器 | 包含着色器 + 插座面板 + 各种开关设置 |

### Pipeline Layout（管线布局）

它是一个**声明**，告诉 GPU：

> "我的着色器需要绑定这些资源：第 0 号槽位是个 Uniform Buffer，第 1 号槽位是个纹理..."

```rust
let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    bind_group_layouts: &[/* 这里声明资源布局 */],
    // 目前是空的，因为三角形不需要外部资源
});
```

### Render Pipeline（渲染管线）

它是**完整的渲染配置**，包含：

1. **着色器代码**（vertex shader + fragment shader）
2. **管线布局**（用哪个 Pipeline Layout）
3. **渲染状态**（混合模式、图元类型、深度测试等）

```rust
device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    layout: Some(&layout),  // 引用上面的 layout
    vertex: ...,            // 顶点着色器
    fragment: ...,          // 片段着色器
    primitive: ...,         // 图元设置
    // ...
});
```

### 为什么分开？

**多个 Pipeline 可以共享同一个 Layout**。

比如你有 10 种材质（不同的着色器），但它们都用相同的 Uniform Buffer 结构。那你只需要 1 个 Pipeline Layout，10 个 Render Pipeline 都引用它。

---

## 2. Surface 为什么需要 Texture？

### Surface 的本质

**Surface 不是画布，它是"显示通道"**——连接窗口系统和 GPU 的桥梁。

```
┌─────────────┐
│   屏幕      │  ← 用户看到的
└─────────────┘
      ↑
   present()   ← 把画好的贴上去
      ↑
┌─────────────┐
│  Texture    │  ← 真正的画布（显存）
└─────────────┘
      ↑
   你在上面画画
      ↑
┌─────────────┐
│  Surface    │  ← 管理"交换链"（多块画布轮流用）
└─────────────┘
```

### 为什么需要 get_current_texture()？

因为**双重/三重缓冲**：

1. GPU 正在画第 N 帧（Texture A）
2. 屏幕正在显示第 N-1 帧（Texture B）
3. 两者不能冲突，所以需要多块 Texture 轮流使用

`get_current_texture()` 的意思：**"给我一块现在没人在用的画布"**

### 为什么需要 present()？

画完了不等于显示。`present()` 告诉系统：**"我画完了，把这块 Texture 贴到屏幕上"**

---

## 3. Render Pass 是什么？

### GPU 的工作方式

GPU **不能直接接受命令**。你必须：

1. 先**录制**所有命令
2. 然后**批量提交**给 GPU

### Render Pass = 一次完整的绘画过程

```rust
// 开始录制
let mut render_pass = encoder.begin_render_pass(...);

    // 在 Pass 里录制绘制指令
    render_pass.set_pipeline(...);
    render_pass.draw(...);

// Pass 结束（离开作用域），录制完成

// 提交给 GPU
queue.submit(...)
```

### 比喻

| 概念 | 比喻 |
|------|------|
| CommandEncoder | 录音机 |
| Render Pass | 一首歌 |
| draw() | 唱一句 |
| queue.submit() | 播放录音 |
| GPU | 听众（异步执行） |

### 为什么这样设计？

GPU 是**异步**的，CPU 录制命令的同时，GPU 可能在处理上一帧。这样 CPU 和 GPU 可以并行工作，效率最高。

### Render Pass 的作用

Render Pass 定义了**这次绘画的输出目标**（color_attachment）：

```rust
color_attachments: &[Some(wgpu::RenderPassColorAttachment {
    view: &view,        // 画到哪块 Texture 上
    ops: wgpu::Operations {
        load: Clear,    // 开始前：清屏
        store: Store,   // 结束后：保存
    },
})],
```

---

## 总结

| 概念 | 一句话 |
|------|--------|
| Pipeline Layout | 声明着色器需要哪些外部资源 |
| Render Pipeline | 完整的渲染配置（着色器 + 布局 + 状态） |
| Surface | 显示通道，管理交换链 |
| Texture | 真正的画布（像素存储） |
| get_current_texture() | 拿一块可用的画布 |
| present() | 把画布贴到屏幕上 |
| Render Pass | 一次绘画过程的录制 |
