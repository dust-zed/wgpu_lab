# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目定位

wgpu 学习项目，目标是掌握跨平台渲染（Android + Desktop）和视频编码。

## 常用命令

```bash
cargo run        # 运行
cargo check      # 快速检查编译
```

## 教学模式

这是一个学习项目，Claude 应该以 step-by-step 的方式帮助用户学习：

1. **每次只教一个概念**：不要一次性引入太多新东西
2. **先解释再动手**：写代码前先用中文解释概念和原理
3. **代码注释详细**：在代码中添加中文注释解释每一步
4. **确保可运行**：每个学习阶段完成后代码必须能编译运行
5. **指导而非代写**：告诉用户写什么、为什么这样写，让用户自己动手

## 学习路径

按章节推进，每章对应 `notes/` 目录下的一个笔记文件：

| 章节 | 笔记文件 | 内容 |
|------|----------|------|
| 01 | `notes/01-init-and-triangle.md` | wgpu 初始化流程、渲染管线、基础三角形 |
| 02 | `notes/02-vertex-buffer.md` | 顶点缓冲、索引缓冲 |
| 03 | `notes/03-uniform-and-transform.md` | Uniform 缓冲、变换矩阵、相机 |
| 04 | `notes/04-texture.md` | 纹理创建、采样器 |
| 05 | `notes/05-depth-buffer.md` | 深度缓冲 |
| 06 | `notes/06-offscreen-rendering.md` | 离屏渲染、render to texture |
| 07 | `notes/07-video-encoding.md` | 视频编码基础 |

每完成一章，更新进度并创建对应笔记。

## 代码风格

- 注释用中文
- 保持现有的详细注释风格
