use std::sync::Arc;

use crate::state::State;
use winit::{application::ApplicationHandler, event::WindowEvent, window::Window};
/// 应用程序主体
/// 处理窗口生命周期和事件分发
pub struct App {
    window: Option<Arc<Window>>,
    state: Option<State>,
}

impl App {
    /// 创建一个空的 App （窗口还没准备好）
    pub fn new() -> Self {
        Self {
            window: None,
            state: None,
        }
    }
}

impl ApplicationHandler for App {
    /// 窗口创建回调
    /// 只有系统准备好资源了，才能创建窗口和 wgpu 资源
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_none() {
            // 创建窗口
            let window = Arc::new(
                event_loop
                    .create_window(Window::default_attributes().with_title("wgpu 学习"))
                    .unwrap(),
            );
            self.window = Some(window.clone());

            // 初始化 wgpu state (异步操作用 block_on 阻塞等待)
            let state = pollster::block_on(State::new(window));
            self.state = Some(state);
        }
    }

    /// 事件分发
    /// 类似 Android 的 onTouchEvent、onKeyDown 等
    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(s) => s,
            None => return, // 窗口还没准备好，不处理
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                state.resize(size);
            }
            WindowEvent::RedrawRequested => match state.render() {
                Ok(_) => {}
                Err(wgpu::SurfaceError::Lost) => state.resize(state.size()),
                Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                Err(e) => eprintln!("{:?}", e),
            },
            _ => {}
        }
    }

    /// 事件循环空闲时请求重绘
    /// 这样可以持续渲染动画
    fn about_to_wait(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
