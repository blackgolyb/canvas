use crate::brush::{Point, StrokePath};
use crate::brushes::{CircleBrushGpu, CircleBrushStroke, EraseBrushGpu, EraseBrushStroke};
use crate::gpu::GpuCanvasCore;
use core::pin::Pin;
#[cfg(feature = "qt")]
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

enum ActiveTool {
    Circle,
    Erase,
}

struct CanvasBackend {
    canvas: GpuCanvasCore,
    circle_brush: CircleBrushGpu,
    erase_brush: EraseBrushGpu,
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
        })
    }
}

pub struct CanvasControllerState {
    backend: Option<CanvasBackend>,
    active_tool: QString,
    tool: ActiveTool,
    last_point: Option<Point>,
    radius: f32,
}

impl Default for CanvasControllerState {
    fn default() -> Self {
        Self {
            backend: None,
            active_tool: QString::from("circle"),
            tool: ActiveTool::Circle,
            last_point: None,
            radius: 16.0,
        }
    }
}

impl CanvasControllerState {
    fn ensure_backend(&mut self) -> Result<&mut CanvasBackend, String> {
        if self.backend.is_none() {
            self.backend = Some(CanvasBackend::new()?);
        }

        Ok(self.backend.as_mut().expect("backend was just initialized"))
    }

    fn draw_to(&mut self, point: Point, pressure: f64) -> Result<(), String> {
        let Some(previous) = self.last_point else {
            self.last_point = Some(point);
            return Ok(());
        };

        let radius = self.radius;
        let tool = match self.tool {
            ActiveTool::Circle => ActiveTool::Circle,
            ActiveTool::Erase => ActiveTool::Erase,
        };
        let backend = self.ensure_backend()?;

        match tool {
            ActiveTool::Circle => {
                let stroke = CircleBrushStroke {
                    path: StrokePath {
                        start: previous,
                        end: point,
                    },
                    start_radius: radius,
                    end_radius: radius,
                    color: [0.05, 0.35, 1.0, pressure.clamp(0.1, 1.0) as f32],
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
                    start_radius: radius,
                    end_radius: radius,
                    strength: pressure.clamp(0.1, 1.0) as f32,
                };
                backend
                    .canvas
                    .draw_brush(&backend.erase_brush, stroke)
                    .map_err(|error| error.to_string())?;
            }
        }

        self.last_point = Some(point);
        Ok(())
    }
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
        type CanvasController = super::CanvasControllerState;

        #[qinvokable]
        fn select_circle_brush(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn select_erase_brush(self: Pin<&mut CanvasController>);

        #[qinvokable]
        fn pointer_pressed(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);

        #[qinvokable]
        fn pointer_moved(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);

        #[qinvokable]
        fn pointer_released(self: Pin<&mut CanvasController>, x: f64, y: f64, pressure: f64);
    }
}

impl ffi::CanvasController {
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

    pub fn pointer_pressed(mut self: Pin<&mut Self>, x: f64, y: f64, _pressure: f64) {
        let mut rust = self.as_mut().rust_mut();
        rust.last_point = Some(Point {
            x: x as f32,
            y: y as f32,
        });
    }

    pub fn pointer_moved(mut self: Pin<&mut Self>, x: f64, y: f64, pressure: f64) {
        let mut rust = self.as_mut().rust_mut();
        let _ = rust.draw_to(
            Point {
                x: x as f32,
                y: y as f32,
            },
            pressure,
        );
    }

    pub fn pointer_released(mut self: Pin<&mut Self>, x: f64, y: f64, pressure: f64) {
        let mut rust = self.as_mut().rust_mut();
        let _ = rust.draw_to(
            Point {
                x: x as f32,
                y: y as f32,
            },
            pressure,
        );
        rust.last_point = None;
    }
}
