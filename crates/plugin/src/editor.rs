//! The egui host for the editor window: an [`Editor`] that opens a baseview window and runs an
//! egui pass per frame. Adapted from `nih_plug_egui` (ISC licence, Robbert van der Helm) with
//! one change that matters: it does not force a repaint every frame. The UI asks for repaints
//! itself (on input, on state changes, and at a capped rate while sound is playing), so an idle
//! editor costs almost no CPU and no GPU.

use baseview::gl::GlConfig;
use baseview::{PhySize, Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use crossbeam::atomic::AtomicCell;
use egui_baseview::egui::{self, Context, Vec2, ViewportCommand};
use egui_baseview::EguiWindow;
use nih_plug::prelude::{Editor, GuiContext, ParamSetter, ParentWindowHandle};
use raw_window_handle::{HasRawWindowHandle, RawWindowHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Editor window size (logical pixels), persisted with the plugin state.
pub struct EditorState {
    size: AtomicCell<(u32, u32)>,
    requested: AtomicCell<Option<(u32, u32)>>,
    open: AtomicBool,
}

impl EditorState {
    pub fn new(w: u32, h: u32) -> Arc<Self> {
        Arc::new(EditorState {
            size: AtomicCell::new((w, h)),
            requested: AtomicCell::new(None),
            open: AtomicBool::new(false),
        })
    }
    pub fn size(&self) -> (u32, u32) {
        self.size.load()
    }
    pub fn set_size(&self, s: (u32, u32)) {
        self.size.store(s);
    }
    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }
    /// Ask the host to resize the window (applied on the next frame).
    pub fn request_size(&self, s: (u32, u32)) {
        self.requested.store(Some(s));
    }
}

type Build<T> = dyn Fn(&Context, &mut T) + Send + Sync;
type Update<T> = dyn Fn(&Context, &ParamSetter, &mut T) + Send + Sync;

pub struct EguiEditor<T> {
    state: Arc<EditorState>,
    user: Arc<Mutex<T>>,
    build: Arc<Build<T>>,
    update: Arc<Update<T>>,
    /// Host-reported scale factor (never set on macOS, which reports its own).
    scale: AtomicCell<Option<f32>>,
}

pub fn create<T: Send + 'static>(
    state: Arc<EditorState>,
    user: T,
    build: impl Fn(&Context, &mut T) + Send + Sync + 'static,
    update: impl Fn(&Context, &ParamSetter, &mut T) + Send + Sync + 'static,
) -> Option<Box<dyn Editor>> {
    Some(Box::new(EguiEditor {
        state,
        user: Arc::new(Mutex::new(user)),
        build: Arc::new(build),
        update: Arc::new(update),
        scale: AtomicCell::new(if cfg!(target_os = "macos") {
            None
        } else {
            Some(1.0)
        }),
    }))
}

/// baseview uses an older raw-window-handle than NIH-plug.
struct Parent(ParentWindowHandle);

unsafe impl HasRawWindowHandle for Parent {
    fn raw_window_handle(&self) -> RawWindowHandle {
        match self.0 {
            ParentWindowHandle::X11Window(window) => {
                let mut h = raw_window_handle::XcbWindowHandle::empty();
                h.window = window;
                RawWindowHandle::Xcb(h)
            }
            ParentWindowHandle::AppKitNsView(ns_view) => {
                let mut h = raw_window_handle::AppKitWindowHandle::empty();
                h.ns_view = ns_view;
                RawWindowHandle::AppKit(h)
            }
            ParentWindowHandle::Win32Hwnd(hwnd) => {
                let mut h = raw_window_handle::Win32WindowHandle::empty();
                h.hwnd = hwnd;
                RawWindowHandle::Win32(h)
            }
        }
    }
}

impl<T: Send + 'static> Editor for EguiEditor<T> {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn std::any::Any + Send> {
        let (build, update) = (self.build.clone(), self.update.clone());
        let (user_b, user_u) = (self.user.clone(), self.user.clone());
        let state = self.state.clone();
        let (w, h) = state.size();
        let window = EguiWindow::open_parented(
            &Parent(parent),
            WindowOpenOptions {
                title: String::from("FilmSynth"),
                size: Size::new(w as f64, h as f64),
                scale: self
                    .scale
                    .load()
                    .map(|f| WindowScalePolicy::ScaleFactor(f as f64))
                    .unwrap_or(WindowScalePolicy::SystemScaleFactor),
                gl_config: Some(GlConfig {
                    version: (3, 2),
                    red_bits: 8,
                    blue_bits: 8,
                    green_bits: 8,
                    alpha_bits: 8,
                    depth_bits: 24,
                    stencil_bits: 8,
                    samples: None,
                    srgb: true,
                    double_buffer: true,
                    vsync: true,
                    ..Default::default()
                }),
            },
            Default::default(),
            (),
            move |ctx, _queue, _| {
                // first frame: always draw (hosts often open the window unmapped)
                ctx.request_repaint();
                build(ctx, &mut lock(&user_b));
            },
            move |ctx, queue, _| {
                let setter = ParamSetter::new(context.as_ref());
                if let Some((nw, nh)) = state.requested.swap(None) {
                    if context.request_resize() {
                        let ppp = ctx.pixels_per_point();
                        queue.resize(PhySize::new(
                            (nw as f32 * ppp).round() as u32,
                            (nh as f32 * ppp).round() as u32,
                        ));
                        ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                            nw as f32, nh as f32,
                        )));
                        state.size.store((nw, nh));
                        ctx.request_repaint();
                    }
                }
                update(ctx, &setter, &mut lock(&user_u));
            },
        );
        self.state.open.store(true, Ordering::Release);
        Box::new(Handle {
            state: self.state.clone(),
            window,
        })
    }

    fn size(&self) -> (u32, u32) {
        self.state
            .requested
            .load()
            .unwrap_or_else(|| self.state.size())
    }

    fn set_scale_factor(&self, factor: f32) -> bool {
        // the window cannot change scale while open (Ableton Live tries)
        if self.state.is_open() {
            return false;
        }
        self.scale.store(Some(factor));
        true
    }

    // The UI polls parameter values when it draws; host-side changes are picked up by its
    // low-rate idle check, so nothing to do in these notifications.
    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {}
    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {}
    fn param_values_changed(&self) {}
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct Handle {
    state: Arc<EditorState>,
    window: WindowHandle,
}

/// baseview's window handle holds raw pointers.
unsafe impl Send for Handle {}

impl Drop for Handle {
    fn drop(&mut self) {
        self.state.open.store(false, Ordering::Release);
        self.window.close();
    }
}

/// Draws the drag corner and requests a new window size while it is dragged.
pub fn resize_corner(ui: &mut egui::Ui, state: &EditorState, min: Vec2) {
    let r = ui.max_rect();
    let size = Vec2::splat(16.0);
    let corner = egui::Rect::from_min_size(r.max - size, size);
    let resp = ui.interact(corner, ui.id().with("resize-corner"), egui::Sense::drag());
    if resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() {
            let want = (p - r.min + size * 0.5).max(min);
            state.request_size((want.x.round() as u32, want.y.round() as u32));
        }
    }
    let stroke = ui.style().interact(&resp).fg_stroke;
    let c = corner.max - Vec2::splat(3.0);
    let mut w = 3.0;
    while w <= 12.0 {
        ui.painter()
            .line_segment([egui::pos2(c.x - w, c.y), egui::pos2(c.x, c.y - w)], stroke);
        w += 4.0;
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
    }
}
