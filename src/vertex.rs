// 代表一个顶点
// 目前只需要位置 （x, y）, 后续章节会增加颜色、纹理坐标等
#[repr(C)] // 保证内存布局是 C 风格的 （字段按声明顺序排列，无填充）
#[derive(Clone, Copy, Debug, bytemuck::Zeroable, bytemuck::Pod)]
pub struct Vertex {
    position: [f32; 2], // x, y 坐标
}

impl Vertex {
    // 告诉 wgpu 如何读取这个结构体
    pub fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress, // 每个顶点占多少字节（步长）
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            }],
        }
    }
}

// 三角形的三个顶点
pub const VERTICES: &[Vertex] = &[
    Vertex {
        position: [0.0, 0.5],
    }, // 顶部
    Vertex {
        position: [-0.5, -0.5],
    }, // 左下
    Vertex {
        position: [0.5, -0.5],
    }, // 右下
];

// 正方形的 4 个顶点
pub const VERTICES_SQUARE: &[Vertex] = &[
    Vertex {
        position: [-0.5, 0.5],
    }, // v0: 左上
    Vertex {
        position: [0.5, 0.5],
    }, // v1: 右上
    Vertex {
        position: [-0.5, -0.5],
    }, // v2: 左下
    Vertex {
        position: [0.5, -0.5],
    }, // v3: 右下
];

pub const INDICES_SQUARE: &[u16] = &[
    0, 2, 1, // 三角形 1： v0 -> v2 -> v1
    2, 3, 1, // 三角形 2： v2 -> v3 -> v1
];
