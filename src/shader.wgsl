// --- 1. Vertex Shader ---
// 它的工作： 确定形状。告诉 GPU 顶点在哪里。
// Android 类比： 像是自定义 View 的 onMeasure/layout,确定位置。
struct VertexOutput {
    // @builtin(position) 是固定写法，告诉 GPU：这个字段代表屏幕坐标
    @builtin(position) clip_position: vec4<f32>,
};

// 顶点输入： 从 Vertex Buffer 读取
// @loction(0) 对应 Rust 里 Vertex::desc() 的 shader_location: 0
struct VertexInput {
    @location(0) position: vec2<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    // 直接使用从 Buffer 读来的 position
    var out: VertexOutput;
    out.clip_position = vec4<f32>(in.position, 0.0, 1.0);
    return out;
}

// --- Frament Shader (片元着色器)---
// 它的工作：填色。告诉 GPU 每个像素点是什么颜色。
// Android 类比：像是自定义 View 的 onDraw,负责上色。
@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.5, 0.0, 1.0);
}
