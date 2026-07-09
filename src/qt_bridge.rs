use crate::background::{CanvasBackground, DottedBackground, LineBackground, SolidBackground};
use crate::brush::{Point, StrokePath};
use crate::brushes::{CircleBrushGpu, CircleBrushStroke, EraseBrushGpu, EraseBrushStroke};
use crate::cursor::{CanvasCursor, InvertedRingCursor, SolidCircleCursor};
use crate::gpu::{GpuCanvasCore, Viewport};
use core::pin::Pin;
#[cfg(feature = "qt")]
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;

#[derive(Clone, Copy)]
enum ActiveTool {
    Circle,
    Erase,
}

#[derive(Clone, Copy)]
enum CursorMode {
    SolidCircle,
    InvertedRing,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CanvasQtVulkanDeviceInfo {
    pub physical_device: u64,
    pub device: u64,
    pub queue_family_index: u32,
    pub queue_index: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CanvasQtViewportTextureInfo {
    pub image: u64,
    pub layout: i32,
    pub width: u32,
    pub height: u32,
    pub generation: i32,
}

struct CanvasBackend {
    canvas: GpuCanvasCore,
    circle_brush: CircleBrushGpu,
    erase_brush: EraseBrushGpu,
    viewport: Viewport,
    background: CanvasBackground,
    cursor: CanvasCursor,
}

struct RenderWorker {
    state: Mutex<RenderState>,
    requested: Condvar,
}

#[derive(Default)]
struct RenderState {
    requested_generation: i32,
    completed_generation: i32,
    latest_texture: Option<CanvasQtViewportTextureInfo>,
}

impl CanvasBackend {
    fn new() -> Result<Self, String> {
        let canvas = pollster::block_on(GpuCanvasCore::new()).map_err(|error| error.to_string())?;
        let circle_brush = CircleBrushGpu::new(canvas.device());
        let erase_brush = EraseBrushGpu::new(canvas.device());

        Ok(Self {
            canvas,
            circle_brush,
            erase_brush,
            viewport: Viewport {
                origin_x: 0,
                origin_y: 0,
                width: 1,
                height: 1,
            },
            background: CanvasBackground::Dotted(DottedBackground {
                background_color: [0.125, 0.129, 0.141, 1.0],
                dot_color: [0.33, 0.35, 0.38, 1.0],
                spacing: 32.0,
                radius: 1.2,
            }),
            cursor: CanvasCursor::Hidden,
        })
    }

    fn render_viewport(&mut self) -> Result<(), String> {
        self.canvas
            .render_viewport(self.viewport, self.background, self.cursor)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn vulkan_device_info(&self) -> Option<CanvasQtVulkanDeviceInfo> {
        use ash::vk::Handle;

        unsafe {
            self.canvas
                .device()
                .as_hal::<wgpu::hal::api::Vulkan, _, _>(|hal_device| {
                    hal_device.map(|device| CanvasQtVulkanDeviceInfo {
                        physical_device: device.raw_physical_device().as_raw(),
                        device: device.raw_device().handle().as_raw(),
                        queue_family_index: device.queue_family_index(),
                        queue_index: device.queue_index(),
                    })
                })
                .flatten()
        }
    }

    fn viewport_texture_info(&self, generation: i32) -> Option<CanvasQtViewportTextureInfo> {
        use ash::vk::Handle;

        let target = self.canvas.viewport_render_target()?;
        let image = unsafe {
            target
                .texture()
                .as_hal::<wgpu::hal::api::Vulkan, _, _>(|hal_texture| {
                    hal_texture.map(|texture| texture.raw_handle().as_raw())
                })
        }?;

        Some(CanvasQtViewportTextureInfo {
            image,
            layout: ash::vk::ImageLayout::GENERAL.as_raw(),
            width: target.width(),
            height: target.height(),
            generation,
        })
    }
}

static CANVAS_BACKEND: OnceLock<Result<Mutex<CanvasBackend>, String>> = OnceLock::new();
static RENDER_WORKER: OnceLock<RenderWorker> = OnceLock::new();
static RENDER_THREAD_STARTED: AtomicBool = AtomicBool::new(false);

fn backend_mutex() -> Result<&'static Mutex<CanvasBackend>, String> {
    match CANVAS_BACKEND.get_or_init(|| CanvasBackend::new().map(Mutex::new)) {
        Ok(backend) => Ok(backend),
        Err(error) => Err(error.clone()),
    }
}

fn with_backend_mut<R>(
    callback: impl FnOnce(&mut CanvasBackend) -> Result<R, String>,
) -> Result<R, String> {
    let backend = backend_mutex()?;
    let mut backend = backend
        .lock()
        .map_err(|_| String::from("canvas backend mutex was poisoned"))?;
    callback(&mut backend)
}

fn render_worker() -> &'static RenderWorker {
    RENDER_WORKER.get_or_init(|| RenderWorker {
        state: Mutex::new(RenderState::default()),
        requested: Condvar::new(),
    })
}

fn ensure_render_thread_started() {
    if RENDER_THREAD_STARTED.swap(true, Ordering::AcqRel) {
        return;
    }

    let _ = thread::Builder::new()
        .name(String::from("canvas viewport renderer"))
        .spawn(render_worker_loop);
}

fn request_viewport_render(generation: i32) {
    let worker = render_worker();
    let Ok(mut state) = worker.state.lock() else {
        return;
    };

    state.requested_generation = generation;
    worker.requested.notify_one();
}

fn completed_viewport_texture_info() -> Option<CanvasQtViewportTextureInfo> {
    let worker = render_worker();
    worker
        .state
        .lock()
        .ok()
        .and_then(|state| state.latest_texture)
}

fn render_worker_loop() {
    loop {
        let generation = {
            let worker = render_worker();
            let Ok(mut state) = worker.state.lock() else {
                return;
            };

            while state.requested_generation == state.completed_generation {
                let Ok(next_state) = worker.requested.wait(state) else {
                    return;
                };
                state = next_state;
            }

            state.requested_generation
        };

        let texture_info = with_backend_mut(|backend| {
            backend.render_viewport()?;
            backend
                .viewport_texture_info(generation)
                .ok_or_else(|| String::from("viewport texture is not available"))
        })
        .ok();

        if let Some(texture_info) = texture_info {
            let worker = render_worker();
            let Ok(mut state) = worker.state.lock() else {
                return;
            };
            state.completed_generation = generation;
            state.latest_texture = Some(texture_info);
        }
    }
}

pub struct CanvasControllerState {
    active_tool: QString,
    background_mode: QString,
    cursor_mode: QString,
    brush_radius: f64,
    viewport_width: i32,
    viewport_height: i32,
    frame_generation: i32,
    last_pressure: f64,
    tool: ActiveTool,
    last_point: Option<Point>,
    last_point_pressure: Option<f64>,
    cursor: CursorMode,
    cursor_position: Option<[f32; 2]>,
}

impl Default for CanvasControllerState {
    fn default() -> Self {
        Self {
            active_tool: QString::from("circle"),
            background_mode: QString::from("dotted"),
            cursor_mode: QString::from("inverted"),
            brush_radius: 16.0,
            viewport_width: 0,
            viewport_height: 0,
            frame_generation: 0,
            last_pressure: 0.0,
            tool: ActiveTool::Circle,
            last_point: None,
            last_point_pressure: None,
            cursor: CursorMode::InvertedRing,
            cursor_position: None,
        }
    }
}

impl CanvasControllerState {
    fn request_viewport_render(&mut self) {
        self.frame_generation = self.frame_generation.wrapping_add(1);
        request_viewport_render(self.frame_generation);
    }

    fn canvas_point(&self, x: f64, y: f64) -> Point {
        let (origin_x, origin_y) =
            with_backend_mut(|backend| Ok((backend.viewport.origin_x, backend.viewport.origin_y)))
                .unwrap_or((0, 0));

        Point {
            x: origin_x as f32 + x as f32,
            y: origin_y as f32 + y as f32,
        }
    }

    fn draw_to(&mut self, point: Point, pressure: f64) -> Result<(), String> {
        let Some(previous) = self.last_point else {
            self.last_point = Some(point);
            self.last_point_pressure = Some(pressure);
            return Ok(());
        };

        let previous_pressure = self.last_point_pressure.unwrap_or(pressure);
        let start_radius = pressure_radius(self.brush_radius as f32, previous_pressure);
        let end_radius = pressure_radius(self.brush_radius as f32, pressure);
        let opacity = pressure_opacity(pressure);
        let tool = self.tool;

        with_backend_mut(|backend| {
            match tool {
                ActiveTool::Circle => {
                    let stroke = CircleBrushStroke {
                        path: StrokePath {
                            start: previous,
                            end: point,
                        },
                        start_radius,
                        end_radius,
                        color: [0.05, 0.35, 1.0, opacity],
                    };
                    backend
                        .canvas
                        .draw_brush(&backend.circle_brush, stroke)
                        .map_err(|error| error.to_string())?;
                }
                ActiveTool::Erase => {
                    let stroke = EraseBrushStroke {
                        path: StrokePath {
                            start: previous,
                            end: point,
                        },
                        start_radius,
                        end_radius,
                        strength: opacity,
                    };
                    backend
                        .canvas
                        .draw_brush(&backend.erase_brush, stroke)
                        .map_err(|error| error.to_string())?;
                }
            }

            Ok(())
        })?;

        self.last_point = Some(point);
        self.last_point_pressure = Some(pressure);
        Ok(())
    }

    fn resize_viewport(&mut self, width: u32, height: u32) -> Result<(), String> {
        self.viewport_width = width as i32;
        self.viewport_height = height as i32;

        with_backend_mut(|backend| {
            backend.viewport.width = width.max(1);
            backend.viewport.height = height.max(1);
            Ok(())
        })?;
        self.request_viewport_render();
        Ok(())
    }

    fn set_background(&mut self, mode: &str, background: CanvasBackground) -> Result<(), String> {
        with_backend_mut(|backend| {
            backend.background = background;
            Ok(())
        })?;
        self.background_mode = QString::from(mode);
        self.request_viewport_render();
        Ok(())
    }

    fn set_cursor_position(&mut self, x: f64, y: f64, visible: bool) -> Result<(), String> {
        self.cursor_position = visible.then_some([x as f32, y as f32]);
        self.sync_render_cursor()
    }

    fn set_cursor_mode(&mut self, mode: CursorMode) -> Result<(), String> {
        self.cursor = mode;
        self.cursor_mode = match mode {
            CursorMode::SolidCircle => QString::from("solid"),
            CursorMode::InvertedRing => QString::from("inverted"),
        };
        self.sync_render_cursor()?;
        self.request_viewport_render();
        Ok(())
    }

    fn sync_render_cursor(&self) -> Result<(), String> {
        let cursor = match self.cursor_position {
            None => CanvasCursor::Hidden,
            Some(center) => match self.cursor {
                CursorMode::SolidCircle => CanvasCursor::SolidCircle(SolidCircleCursor {
                    center,
                    radius: self.brush_radius as f32,
                    color: [0.08, 0.55, 1.0, 0.22],
                }),
                CursorMode::InvertedRing => CanvasCursor::InvertedRing(InvertedRingCursor {
                    center,
                    radius: self.brush_radius as f32,
                    border_width: 1.0,
                }),
            },
        };

        with_backend_mut(|backend| {
            backend.cursor = cursor;
            Ok(())
        })
    }
}

fn color_rgba(red: f64, green: f64, blue: f64, alpha: f64) -> [f32; 4] {
    [
        red.clamp(0.0, 1.0) as f32,
        green.clamp(0.0, 1.0) as f32,
        blue.clamp(0.0, 1.0) as f32,
        alpha.clamp(0.0, 1.0) as f32,
    ]
}

fn pressure_to(pressure: f64, min: f64, base: f64) -> f64 {
    min + (base - min) * pressure.clamp(0.0, 1.0)
}

fn pressure_opacity(pressure: f64) -> f32 {
    pressure_to(pressure, 0.05, 1.0) as f32
}

fn pressure_radius(base_radius: f32, pressure: f64) -> f32 {
    pressure_to(pressure, 0.0, f64::from(base_radius)) as f32
}

#[no_mangle]
pub extern "C" fn canvas_qt_init_gpu() -> bool {
    if backend_mutex().is_ok() {
        ensure_render_thread_started();
        true
    } else {
        false
    }
}

#[no_mangle]
pub unsafe extern "C" fn canvas_qt_vulkan_device_info(out: *mut CanvasQtVulkanDeviceInfo) -> bool {
    if out.is_null() {
        return false;
    }

    let Ok(info) = with_backend_mut(|backend| {
        backend
            .vulkan_device_info()
            .ok_or_else(|| String::from("wgpu backend is not Vulkan"))
    }) else {
        return false;
    };

    unsafe {
        *out = info;
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn canvas_qt_viewport_texture_info(
    _generation: i32,
    out: *mut CanvasQtViewportTextureInfo,
) -> bool {
    if out.is_null() {
        return false;
    }

    let Some(info) = completed_viewport_texture_info() else {
        return false;
    };

    unsafe {
        *out = info;
    }
    true
}

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, active_tool, cxx_name = "activeTool")]
        #[qproperty(QString, background_mode, cxx_name = "backgroundMode")]
        #[qproperty(QString, cursor_mode, cxx_name = "cursorMode")]
        #[qproperty(f64, brush_radius, cxx_name = "brushRadius")]
        #[qproperty(i32, viewport_width, cxx_name = "viewportWidth")]
        #[qproperty(i32, viewport_height, cxx_name = "viewportHeight")]
        #[qproperty(i32, frame_generation, cxx_name = "frameGeneration")]
        #[qproperty(f64, last_pressure, cxx_name = "lastPressure")]
        type CanvasController = super::CanvasControllerState;

        #[qinvokable]
        fn set_viewport_size(self: Pin<&mut CanvasController>, width: f64, height: f64);

        #[qinvokable]
        fn select_circle_brush(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn select_erase_brush(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn select_solid_circle_cursor(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn select_inverted_ring_cursor(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn set_transparent_background(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn set_solid_background(
            self: Pin<&mut CanvasController>,
            red: f64,
            green: f64,
            blue: f64,
            alpha: f64,
        );

        #[qinvokable]
        fn set_dotted_background(
            self: Pin<&mut CanvasController>,
            background_red: f64,
            background_green: f64,
            background_blue: f64,
            background_alpha: f64,
            dot_red: f64,
            dot_green: f64,
            dot_blue: f64,
            dot_alpha: f64,
            spacing: f64,
            radius: f64,
        );

        #[qinvokable]
        fn set_line_background(
            self: Pin<&mut CanvasController>,
            background_red: f64,
            background_green: f64,
            background_blue: f64,
            background_alpha: f64,
            line_red: f64,
            line_green: f64,
            line_blue: f64,
            line_alpha: f64,
            spacing: f64,
            width: f64,
        );

        #[qinvokable]
        fn pointer_pressed(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);

        #[qinvokable]
        fn pointer_moved(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);

        #[qinvokable]
        fn pointer_released(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);

        #[qinvokable]
        fn pointer_hovered(self: Pin<&mut CanvasController>, x: f64, y: f64, visible: bool);
    }
}

impl ffi::CanvasController {
    pub fn set_viewport_size(mut self: Pin<&mut Self>, width: f64, height: f64) {
        let width = width.round().max(0.0) as u32;
        let height = height.round().max(0.0) as u32;
        let updated = {
            let mut rust = self.as_mut().rust_mut();
            if rust.viewport_width == width as i32 && rust.viewport_height == height as i32 {
                false
            } else {
                rust.resize_viewport(width, height).is_ok()
            }
        };

        if updated {
            self.as_mut().viewport_width_changed();
            self.as_mut().viewport_height_changed();
            self.frame_generation_changed();
        }
    }

    pub fn select_circle_brush(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        rust.tool = ActiveTool::Circle;
        rust.active_tool = QString::from("circle");
        self.active_tool_changed();
    }

    pub fn select_erase_brush(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        rust.tool = ActiveTool::Erase;
        rust.active_tool = QString::from("erase");
        self.active_tool_changed();
    }

    pub fn select_solid_circle_cursor(mut self: Pin<&mut Self>) {
        let updated = self
            .as_mut()
            .rust_mut()
            .set_cursor_mode(CursorMode::SolidCircle)
            .is_ok();
        if updated {
            self.as_mut().cursor_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn select_inverted_ring_cursor(mut self: Pin<&mut Self>) {
        let updated = self
            .as_mut()
            .rust_mut()
            .set_cursor_mode(CursorMode::InvertedRing)
            .is_ok();
        if updated {
            self.as_mut().cursor_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn set_transparent_background(mut self: Pin<&mut Self>) {
        let updated = self
            .as_mut()
            .rust_mut()
            .set_background("transparent", CanvasBackground::Transparent)
            .is_ok();
        if updated {
            self.as_mut().background_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn set_solid_background(
        mut self: Pin<&mut Self>,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) {
        let color = color_rgba(red, green, blue, alpha);
        let updated = self
            .as_mut()
            .rust_mut()
            .set_background("solid", CanvasBackground::Solid(SolidBackground { color }))
            .is_ok();
        if updated {
            self.as_mut().background_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn set_dotted_background(
        mut self: Pin<&mut Self>,
        background_red: f64,
        background_green: f64,
        background_blue: f64,
        background_alpha: f64,
        dot_red: f64,
        dot_green: f64,
        dot_blue: f64,
        dot_alpha: f64,
        spacing: f64,
        radius: f64,
    ) {
        let background_color = color_rgba(
            background_red,
            background_green,
            background_blue,
            background_alpha,
        );
        let dot_color = color_rgba(dot_red, dot_green, dot_blue, dot_alpha);
        let background = CanvasBackground::Dotted(DottedBackground {
            background_color,
            dot_color,
            spacing: spacing.clamp(1.0, 512.0) as f32,
            radius: radius.clamp(0.0, 16.0) as f32,
        });
        let updated = self
            .as_mut()
            .rust_mut()
            .set_background("dotted", background)
            .is_ok();
        if updated {
            self.as_mut().background_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn set_line_background(
        mut self: Pin<&mut Self>,
        background_red: f64,
        background_green: f64,
        background_blue: f64,
        background_alpha: f64,
        line_red: f64,
        line_green: f64,
        line_blue: f64,
        line_alpha: f64,
        spacing: f64,
        width: f64,
    ) {
        let background_color = color_rgba(
            background_red,
            background_green,
            background_blue,
            background_alpha,
        );
        let line_color = color_rgba(line_red, line_green, line_blue, line_alpha);
        let background = CanvasBackground::Lines(LineBackground {
            background_color,
            line_color,
            spacing: spacing.clamp(1.0, 512.0) as f32,
            width: width.clamp(0.0, 32.0) as f32,
        });
        let updated = self
            .as_mut()
            .rust_mut()
            .set_background("lines", background)
            .is_ok();
        if updated {
            self.as_mut().background_mode_changed();
            self.frame_generation_changed();
        }
    }

    pub fn pointer_pressed(mut self: Pin<&mut Self>, x: f64, y: f64, pressure: f64) {
        let mut updated = false;
        {
            let mut rust = self.as_mut().rust_mut();
            rust.last_pressure = pressure;
            rust.last_point = Some(rust.canvas_point(x, y));
            rust.last_point_pressure = Some(pressure);
            if rust.set_cursor_position(x, y, true).is_ok() {
                rust.request_viewport_render();
                updated = true;
            }
        }
        self.as_mut().last_pressure_changed();
        if updated {
            self.frame_generation_changed();
        }
    }

    pub fn pointer_moved(mut self: Pin<&mut Self>, x: f64, y: f64, pressure: f64) {
        let updated = {
            let mut rust = self.as_mut().rust_mut();
            rust.last_pressure = pressure;
            let cursor_updated = rust.set_cursor_position(x, y, true).is_ok();
            let point = rust.canvas_point(x, y);
            if rust.draw_to(point, pressure).is_ok() || cursor_updated {
                rust.request_viewport_render();
                true
            } else {
                false
            }
        };
        self.as_mut().last_pressure_changed();
        if updated {
            self.frame_generation_changed();
        }
    }

    pub fn pointer_released(mut self: Pin<&mut Self>, _x: f64, _y: f64, _pressure: f64) {
        {
            let mut rust = self.as_mut().rust_mut();
            rust.last_pressure = 0.0;
            rust.last_point = None;
            rust.last_point_pressure = None;
        }
        self.as_mut().last_pressure_changed();
    }

    pub fn pointer_hovered(mut self: Pin<&mut Self>, x: f64, y: f64, visible: bool) {
        let updated = {
            let mut rust = self.as_mut().rust_mut();
            if rust.set_cursor_position(x, y, visible).is_ok() {
                rust.request_viewport_render();
                true
            } else {
                false
            }
        };
        if updated {
            self.frame_generation_changed();
        }
    }
}
