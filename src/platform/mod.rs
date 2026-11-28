//! Platform abstraction layer for window management and application loop

use anyhow::Result;
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowAttributes},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::renderer::Renderer;

pub struct Application {
    event_loop: Option<EventLoop<()>>,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    running: bool,
}

impl Application {
    pub fn new() -> Result<Self> {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Poll);

        Ok(Self {
            event_loop: Some(event_loop),
            window: None,
            renderer: None,
            running: false,
        })
    }

    pub fn run(mut self) -> Result<()> {
        let event_loop = self.event_loop.take().unwrap();
        self.running = true;

        let mut app_handler = AppHandler::new(&mut self);
        event_loop.run_app(&mut app_handler)?;

        Ok(())
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let window_attributes = WindowAttributes::default()
            .with_title("rbx-engine - Roblox Engine in Rust")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720))
            .with_resizable(true);

        let window = Arc::new(event_loop.create_window(window_attributes)?);
        self.window = Some(window.clone());

        // Initialize renderer with the window
        let renderer = Renderer::new(window.clone())?;
        self.renderer = Some(renderer);

        Ok(())
    }

    fn handle_window_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.running = false;
            }
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(KeyCode::Escape), state: ElementState::Pressed, .. }, .. } => {
                self.running = false;
            }
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    if let Err(e) = renderer.render() {
                        tracing::error!("Render error: {}", e);
                    }
                }
                // Request next frame
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

struct AppHandler<'a> {
    app: &'a mut Application,
    initialized: bool,
}

impl<'a> AppHandler<'a> {
    fn new(app: &'a mut Application) -> Self {
        Self { app, initialized: false }
    }
}

impl ApplicationHandler for AppHandler<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.initialized {
            if let Err(e) = self.app.create_window(event_loop) {
                tracing::error!("Failed to create window: {}", e);
                event_loop.exit();
                return;
            }
            self.initialized = true;

            // Request initial redraw
            if let Some(window) = &self.app.window {
                window.request_redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: winit::window::WindowId, event: WindowEvent) {
        self.app.handle_window_event(event);

        if !self.app.running {
            event_loop.exit();
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // Continuous rendering - request redraw if running
        if self.app.running {
            if let Some(window) = &self.app.window {
                window.request_redraw();
            }
        }
    }
}

// Trait to get raw window handle for DirectX 12
pub trait WindowHandle {
    fn get_hwnd(&self) -> *mut std::ffi::c_void;
}

impl WindowHandle for Window {
    fn get_hwnd(&self) -> *mut std::ffi::c_void {
        let handle = match self.window_handle() {
            Ok(h) => h.as_raw(),
            Err(_) => return std::ptr::null_mut(),
        };

        match handle {
            RawWindowHandle::Win32(handle) => handle.hwnd.get() as *mut std::ffi::c_void,
            _ => std::ptr::null_mut(),
        }
    }
}