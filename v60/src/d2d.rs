//! Tiny hand-rolled COM wrappers for the parts of Direct2D and DirectWrite EmojiKey uses.
//! Vtable slot numbers follow the declaration order in d2d1.h / dwrite.h.
#![allow(non_snake_case, clippy::missing_safety_doc, clippy::upper_case_acronyms, dead_code)]

use crate::win32::{GUID, HWND};
use std::ffi::c_void;
use std::ptr::null_mut;

type HRESULT = i32;
pub const D2DERR_RECREATE_TARGET: HRESULT = 0x8899_000Cu32 as i32;

const IID_ID2D1FACTORY: GUID = GUID {
    data1: 0x0615_2247, data2: 0x6f50, data3: 0x465a,
    data4: [0x92, 0x45, 0x11, 0x8b, 0xfd, 0x3b, 0x60, 0x07],
};
const IID_IDWRITEFACTORY: GUID = GUID {
    data1: 0xb859_ee5a, data2: 0xd838, data3: 0x4b5b,
    data4: [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48],
};

const IID_IDWRITEFACTORY3: GUID = GUID {
    data1: 0x9a1b_41c3, data2: 0xd3bb, data3: 0x466a,
    data4: [0x87, 0xfc, 0xfe, 0x67, 0x55, 0x6a, 0x3b, 0x65],
};
const IID_IDWRITEFONTSETBUILDER1: GUID = GUID {
    data1: 0x3ff7_715f, data2: 0x3cdc, data3: 0x4dc6,
    data4: [0x9b, 0x72, 0xec, 0x56, 0x21, 0xdc, 0xca, 0xfd],
};

#[link(name = "d2d1")]
extern "system" {
    fn D2D1CreateFactory(ty: u32, riid: *const GUID, opts: *const c_void, out: *mut *mut c_void) -> HRESULT;
}
#[link(name = "dwrite")]
extern "system" {
    fn DWriteCreateFactory(ty: u32, riid: *const GUID, out: *mut *mut c_void) -> HRESULT;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn hex(rgb: u32) -> Color {
        Color {
            r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
            b: (rgb & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }
    pub const fn alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }
    pub fn mix(self, o: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color {
            r: self.r + (o.r - self.r) * t,
            g: self.g + (o.g - self.g) * t,
            b: self.b + (o.b - self.b) * t,
            a: self.a + (o.a - self.a) * t,
        }
    }
    /// Direct2D expects premultiplied colours for Clear() on premultiplied targets.
    pub fn premultiplied(self) -> Color {
        Color { r: self.r * self.a, g: self.g * self.a, b: self.b * self.a, a: self.a }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Point2F {
    pub x: f32,
    pub y: f32,
}

impl Point2F {
    pub const fn new(x: f32, y: f32) -> Point2F {
        Point2F { x, y }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SizeF {
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}

impl Rect {
    pub const fn new(l: f32, t: f32, r: f32, b: f32) -> Rect {
        Rect { l, t, r, b }
    }
    pub fn xywh(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { l: x, t: y, r: x + w, b: y + h }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub fn inset(&self, d: f32) -> Rect {
        Rect { l: self.l + d, t: self.t + d, r: self.r - d, b: self.b - d }
    }
}

#[repr(C)]
struct RoundedRect {
    rect: Rect,
    rx: f32,
    ry: f32,
}

#[repr(C)]
struct Ellipse {
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
}

#[repr(C)]
struct ArcSegment {
    point: Point2F,
    size: SizeF,
    rotation_angle: f32,
    sweep_direction: u32,
    arc_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GradientStop {
    pub position: f32,
    pub color: Color,
}

#[repr(C)]
struct LinearGradientBrushProps {
    start: Point2F,
    end: Point2F,
}

#[repr(C)]
struct RadialGradientBrushProps {
    center: Point2F,
    offset: Point2F,
    rx: f32,
    ry: f32,
}

#[repr(C)]
struct PixelFormat {
    format: u32,
    alpha: u32,
}

#[repr(C)]
struct RenderTargetProps {
    ty: u32,
    pixel_format: PixelFormat,
    dpi_x: f32,
    dpi_y: f32,
    usage: u32,
    min_level: u32,
}

#[repr(C)]
struct HwndRenderTargetProps {
    hwnd: HWND,
    width: u32,
    height: u32,
    present: u32,
}

#[repr(C)]
#[derive(Default)]
struct TextMetrics {
    left: f32,
    top: f32,
    width: f32,
    width_trailing_ws: f32,
    height: f32,
    layout_width: f32,
    layout_height: f32,
    max_bidi: u32,
    line_count: u32,
}

#[repr(C)]
struct Trimming {
    granularity: u32,
    delimiter: u32,
    delimiter_count: u32,
}

/// Owning COM pointer.
pub struct Com(*mut c_void);

impl Com {
    fn raw(&self) -> *mut c_void {
        self.0
    }
    unsafe fn slot(&self, idx: usize) -> usize {
        let vtbl = *(self.0 as *const *const usize);
        *vtbl.add(idx)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(self.slot(2));
                release(self.0);
            }
        }
    }
}

macro_rules! call {
    ($obj:expr, $idx:expr, fn($($t:ty),*) -> $r:ty, $($arg:expr),*) => {{
        let f: extern "system" fn(*mut c_void $(, $t)*) -> $r = std::mem::transmute($obj.slot($idx));
        f($obj.raw() $(, $arg)*)
    }};
}

impl Com {
    /// A new owning handle to the same object (AddRef).
    fn clone_ref(&self) -> Option<Com> {
        if self.0.is_null() {
            return None;
        }
        unsafe {
            let add: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(self.slot(1));
            add(self.0);
        }
        Some(Com(self.0))
    }
}

fn check(hr: HRESULT, p: *mut c_void) -> Option<Com> {
    (hr >= 0 && !p.is_null()).then_some(Com(p))
}

// ---- Direct2D --------------------------------------------------------------------------------

pub struct D2DFactory(Com);
pub struct PathGeometry(Com);

impl D2DFactory {
    pub fn new() -> Option<D2DFactory> {
        let mut p = null_mut();
        let hr = unsafe { D2D1CreateFactory(0, &IID_ID2D1FACTORY, std::ptr::null(), &mut p) };
        check(hr, p).map(D2DFactory)
    }

    /// Builds a closed speech-bubble PathGeometry with a top pointer triangle at `(tip_x, tip_y)`.
    pub fn bubble_geometry(
        &self,
        r: Rect,
        rad: f32,
        tip_x: f32,
        tip_y: f32,
        tip_half_w: f32,
    ) -> Option<PathGeometry> {
        let mut pg_ptr = null_mut();
        let hr = unsafe { call!(self.0, 10, fn(*mut *mut c_void) -> HRESULT, &mut pg_ptr) };
        let pg = check(hr, pg_ptr)?;
        let mut sink_ptr = null_mut();
        let hr = unsafe { call!(pg, 17, fn(*mut *mut c_void) -> HRESULT, &mut sink_ptr) };
        let sink = check(hr, sink_ptr)?;

        let rad = rad.min((r.r - r.l) * 0.5).min((r.b - r.t) * 0.5).max(0.0);
        let arc_sz = SizeF { width: rad, height: rad };
        let tl_tip = (tip_x - tip_half_w).max(r.l + rad);
        let tr_tip = (tip_x + tip_half_w).min(r.r - rad);

        unsafe {
            // BeginFigure(startPoint, D2D1_FIGURE_BEGIN_FILLED = 0)
            call!(sink, 5, fn(Point2F, u32) -> (), Point2F::new(r.l + rad, r.t), 0);
            // Top edge + upward pointer triangle
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(tl_tip, r.t));
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(tip_x, tip_y));
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(tr_tip, r.t));
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(r.r - rad, r.t));
            // Top-right corner (CLOCKWISE = 1, SMALL = 0)
            let arc_tr = ArcSegment {
                point: Point2F::new(r.r, r.t + rad),
                size: arc_sz,
                rotation_angle: 0.0,
                sweep_direction: 1,
                arc_size: 0,
            };
            call!(sink, 14, fn(*const ArcSegment) -> (), &arc_tr);
            // Right edge
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(r.r, r.b - rad));
            // Bottom-right corner
            let arc_br = ArcSegment {
                point: Point2F::new(r.r - rad, r.b),
                size: arc_sz,
                rotation_angle: 0.0,
                sweep_direction: 1,
                arc_size: 0,
            };
            call!(sink, 14, fn(*const ArcSegment) -> (), &arc_br);
            // Bottom edge
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(r.l + rad, r.b));
            // Bottom-left corner
            let arc_bl = ArcSegment {
                point: Point2F::new(r.l, r.b - rad),
                size: arc_sz,
                rotation_angle: 0.0,
                sweep_direction: 1,
                arc_size: 0,
            };
            call!(sink, 14, fn(*const ArcSegment) -> (), &arc_bl);
            // Left edge
            call!(sink, 10, fn(Point2F) -> (), Point2F::new(r.l, r.t + rad));
            // Top-left corner
            let arc_tl = ArcSegment {
                point: Point2F::new(r.l + rad, r.t),
                size: arc_sz,
                rotation_angle: 0.0,
                sweep_direction: 1,
                arc_size: 0,
            };
            call!(sink, 14, fn(*const ArcSegment) -> (), &arc_tl);
            // EndFigure(D2D1_FIGURE_END_CLOSED = 1)
            call!(sink, 8, fn(u32) -> (), 1);
            let hr_close = call!(sink, 9, fn() -> HRESULT,);
            if hr_close < 0 {
                return None;
            }
        }
        Some(PathGeometry(pg))
    }

    /// `transparent`: premultiplied-alpha target (for the Liquid Glass backdrop).
    pub fn create_target(&self, hwnd: HWND, w: u32, h: u32, dpi: f32, transparent: bool) -> Option<RenderTarget> {
        let props = RenderTargetProps {
            ty: 0,
            pixel_format: PixelFormat { format: 87 /* B8G8R8A8_UNORM */, alpha: if transparent { 1 } else { 3 } },
            dpi_x: dpi,
            dpi_y: dpi,
            usage: 0,
            min_level: 0,
        };
        let hprops = HwndRenderTargetProps { hwnd, width: w.max(1), height: h.max(1), present: 2 /* IMMEDIATELY */ };
        let mut p = null_mut();
        let hr = unsafe {
            call!(self.0, 14, fn(*const RenderTargetProps, *const HwndRenderTargetProps, *mut *mut c_void) -> HRESULT,
                &props, &hprops, &mut p)
        };
        let rt = check(hr, p)?;
        let mut b = null_mut();
        let c = Color::hex(0);
        let hr = unsafe { call!(rt, 8, fn(*const Color, *const c_void, *mut *mut c_void) -> HRESULT, &c, std::ptr::null(), &mut b) };
        let brush = check(hr, b)?;
        unsafe { call!(rt, 34, fn(u32) -> (), 2 /* GRAYSCALE */) };
        Some(RenderTarget { rt, brush })
    }
}

pub struct GradientBrush(Com);

pub struct RenderTarget {
    rt: Com,
    brush: Com,
}

/// A Direct2D bitmap (premultiplied BGRA). Tied to the render target that created it.
pub struct Bitmap(Com);

#[repr(C)]
struct BitmapProps {
    format: u32,
    alpha: u32,
    dpi_x: f32,
    dpi_y: f32,
}

impl RenderTarget {
    /// Uploads a square premultiplied-BGRA image.
    pub fn create_bitmap(&self, size: u32, bgra: &[u8]) -> Option<Bitmap> {
        if bgra.len() < (size * size * 4) as usize {
            return None;
        }
        let props = BitmapProps { format: 87, alpha: 1, dpi_x: 96.0, dpi_y: 96.0 };
        let sz = (size as u64) | ((size as u64) << 32); // D2D1_SIZE_U is passed by value (8 bytes)
        let mut p = null_mut();
        let hr = unsafe {
            call!(self.rt, 4, fn(u64, *const c_void, u32, *const BitmapProps, *mut *mut c_void) -> HRESULT,
                  sz, bgra.as_ptr() as *const c_void, size * 4, &props, &mut p)
        };
        check(hr, p).map(Bitmap)
    }

    pub fn draw_bitmap(&self, b: &Bitmap, r: Rect, opacity: f32) {
        unsafe {
            call!(self.rt, 26, fn(*mut c_void, *const Rect, f32, u32, *const Rect) -> (),
                  b.0.raw(), &r, opacity, 1 /* LINEAR */, std::ptr::null())
        }
    }
}

pub const TEXT_COLOR_FONT: u32 = 4;
pub const TEXT_CLIP: u32 = 2;

impl RenderTarget {
    fn color(&self, c: Color) -> *mut c_void {
        unsafe { call!(self.brush, 8, fn(*const Color) -> (), &c) };
        self.brush.raw()
    }
    pub fn linear_gradient(&self, start: Point2F, end: Point2F, stops: &[GradientStop]) -> Option<GradientBrush> {
        let mut sc = null_mut();
        let hr = unsafe {
            call!(
                self.rt,
                9,
                fn(*const GradientStop, u32, u32, u32, *mut *mut c_void) -> HRESULT,
                stops.as_ptr(),
                stops.len() as u32,
                0,
                0,
                &mut sc
            )
        };
        let stops_col = check(hr, sc)?;
        let props = LinearGradientBrushProps { start, end };
        let mut gb = null_mut();
        let hr = unsafe {
            call!(
                self.rt,
                10,
                fn(*const LinearGradientBrushProps, *const c_void, *mut c_void, *mut *mut c_void) -> HRESULT,
                &props,
                std::ptr::null(),
                stops_col.raw(),
                &mut gb
            )
        };
        check(hr, gb).map(GradientBrush)
    }
    pub fn radial_gradient(&self, center: Point2F, rx: f32, ry: f32, stops: &[GradientStop]) -> Option<GradientBrush> {
        let mut sc = null_mut();
        let hr = unsafe {
            call!(
                self.rt,
                9,
                fn(*const GradientStop, u32, u32, u32, *mut *mut c_void) -> HRESULT,
                stops.as_ptr(),
                stops.len() as u32,
                0,
                0,
                &mut sc
            )
        };
        let stops_col = check(hr, sc)?;
        let props = RadialGradientBrushProps { center, offset: Point2F::new(0.0, 0.0), rx, ry };
        let mut gb = null_mut();
        let hr = unsafe {
            call!(
                self.rt,
                11,
                fn(*const RadialGradientBrushProps, *const c_void, *mut c_void, *mut *mut c_void) -> HRESULT,
                &props,
                std::ptr::null(),
                stops_col.raw(),
                &mut gb
            )
        };
        check(hr, gb).map(GradientBrush)
    }
    pub fn begin(&self) {
        unsafe { call!(self.rt, 48, fn() -> (),) }
    }
    pub fn end(&self) -> HRESULT {
        unsafe { call!(self.rt, 49, fn(*mut u64, *mut u64) -> HRESULT, null_mut(), null_mut()) }
    }
    pub fn clear(&self, c: Color) {
        unsafe { call!(self.rt, 47, fn(*const Color) -> (), &c) }
    }
    pub fn resize(&self, w: u32, h: u32) {
        let sz = [w, h];
        unsafe { call!(self.rt, 58, fn(*const [u32; 2]) -> HRESULT, &sz) };
    }
    pub fn set_dpi(&self, dpi: f32) {
        unsafe { call!(self.rt, 51, fn(f32, f32) -> (), dpi, dpi) }
    }
    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, c: Color) {
        let b = self.color(c);
        let p0 = Point2F { x: x1, y: y1 };
        let p1 = Point2F { x: x2, y: y2 };
        unsafe { call!(self.rt, 15, fn(Point2F, Point2F, *mut c_void, f32, *mut c_void) -> (), p0, p1, b, width, null_mut()) }
    }
    pub fn fill_rect(&self, r: Rect, c: Color) {
        let b = self.color(c);
        unsafe { call!(self.rt, 17, fn(*const Rect, *mut c_void) -> (), &r, b) }
    }
    pub fn fill_round(&self, r: Rect, radius: f32, c: Color) {
        let b = self.color(c);
        let rr = RoundedRect { rect: r, rx: radius, ry: radius };
        unsafe { call!(self.rt, 19, fn(*const RoundedRect, *mut c_void) -> (), &rr, b) }
    }
    pub fn fill_round_brush(&self, r: Rect, radius: f32, b: &GradientBrush) {
        let rr = RoundedRect { rect: r, rx: radius, ry: radius };
        unsafe { call!(self.rt, 19, fn(*const RoundedRect, *mut c_void) -> (), &rr, b.0.raw()) }
    }
    pub fn stroke_round(&self, r: Rect, radius: f32, width: f32, c: Color) {
        let b = self.color(c);
        let rr = RoundedRect { rect: r, rx: radius, ry: radius };
        unsafe { call!(self.rt, 18, fn(*const RoundedRect, *mut c_void, f32, *mut c_void) -> (), &rr, b, width, null_mut()) }
    }
    pub fn stroke_round_brush(&self, r: Rect, radius: f32, width: f32, b: &GradientBrush) {
        let rr = RoundedRect { rect: r, rx: radius, ry: radius };
        unsafe { call!(self.rt, 18, fn(*const RoundedRect, *mut c_void, f32, *mut c_void) -> (), &rr, b.0.raw(), width, null_mut()) }
    }
    pub fn fill_circle(&self, x: f32, y: f32, radius: f32, c: Color) {
        let b = self.color(c);
        let e = Ellipse { x, y, rx: radius, ry: radius };
        unsafe { call!(self.rt, 21, fn(*const Ellipse, *mut c_void) -> (), &e, b) }
    }
    pub fn fill_circle_brush(&self, x: f32, y: f32, radius: f32, b: &GradientBrush) {
        let e = Ellipse { x, y, rx: radius, ry: radius };
        unsafe { call!(self.rt, 21, fn(*const Ellipse, *mut c_void) -> (), &e, b.0.raw()) }
    }
    pub fn stroke_circle(&self, x: f32, y: f32, radius: f32, width: f32, c: Color) {
        let b = self.color(c);
        let e = Ellipse { x, y, rx: radius, ry: radius };
        unsafe { call!(self.rt, 20, fn(*const Ellipse, *mut c_void, f32, *mut c_void) -> (), &e, b, width, null_mut()) }
    }
    pub fn fill_geometry(&self, g: &PathGeometry, c: Color) {
        let b = self.color(c);
        unsafe { call!(self.rt, 23, fn(*mut c_void, *mut c_void, *mut c_void) -> (), g.0.raw(), b, null_mut()) }
    }
    pub fn fill_geometry_brush(&self, g: &PathGeometry, b: &GradientBrush) {
        unsafe { call!(self.rt, 23, fn(*mut c_void, *mut c_void, *mut c_void) -> (), g.0.raw(), b.0.raw(), null_mut()) }
    }
    pub fn stroke_geometry(&self, g: &PathGeometry, width: f32, c: Color) {
        let b = self.color(c);
        unsafe { call!(self.rt, 22, fn(*mut c_void, *mut c_void, f32, *mut c_void) -> (), g.0.raw(), b, width, null_mut()) }
    }
    pub fn stroke_geometry_brush(&self, g: &PathGeometry, width: f32, b: &GradientBrush) {
        unsafe { call!(self.rt, 22, fn(*mut c_void, *mut c_void, f32, *mut c_void) -> (), g.0.raw(), b.0.raw(), width, null_mut()) }
    }
    pub fn text(&self, s: &[u16], f: &TextFormat, r: Rect, c: Color, opts: u32) {
        if s.is_empty() {
            return;
        }
        let b = self.color(c);
        unsafe {
            call!(self.rt, 27, fn(*const u16, u32, *mut c_void, *const Rect, *mut c_void, u32, u32) -> (),
                s.as_ptr(), s.len() as u32, f.0.raw(), &r, b, opts, 0)
        }
    }
    pub fn push_clip(&self, r: Rect) {
        unsafe { call!(self.rt, 45, fn(*const Rect, u32) -> (), &r, 0) }
    }
    pub fn pop_clip(&self) {
        unsafe { call!(self.rt, 46, fn() -> (),) }
    }
}

// ---- DirectWrite -----------------------------------------------------------------------------

pub struct DWFactory(Com);

pub struct TextFormat(Com, Option<Com>);

#[derive(Clone, Copy)]
pub enum Align {
    Leading,
    Center,
    Trailing,
}

impl DWFactory {
    pub fn new() -> Option<DWFactory> {
        let mut p = null_mut();
        let hr = unsafe { DWriteCreateFactory(0, &IID_IDWRITEFACTORY, &mut p) };
        check(hr, p).map(DWFactory)
    }

    fn system_fonts(&self) -> Option<Com> {
        let mut p = null_mut();
        let hr = unsafe { call!(self.0, 3, fn(*mut *mut c_void, i32) -> HRESULT, &mut p, 0) };
        check(hr, p)
    }

    pub fn family_exists(&self, name: &str) -> bool {
        self.find_family(name, None).is_some()
    }

    /// A private font collection made of a single font file (so a font can be used even when
    /// Windows has another font registered under the same family name). Needs Windows 10 1703+.
    pub fn file_collection(&self, path: &str) -> Option<Com> {
        unsafe {
            let mut f3 = null_mut();
            let hr = call!(self.0, 0, fn(*const GUID, *mut *mut c_void) -> HRESULT, &IID_IDWRITEFACTORY3, &mut f3);
            let f3 = check(hr, f3)?;
            let w = crate::win32::wide(path);
            let mut file = null_mut();
            let hr = call!(self.0, 7, fn(*const u16, *const c_void, *mut *mut c_void) -> HRESULT, w.as_ptr(), std::ptr::null(), &mut file);
            let file = check(hr, file)?;
            let mut b = null_mut();
            let hr = call!(f3, 36, fn(*mut *mut c_void) -> HRESULT, &mut b);
            let b = check(hr, b)?;
            let mut b1 = null_mut();
            let hr = call!(b, 0, fn(*const GUID, *mut *mut c_void) -> HRESULT, &IID_IDWRITEFONTSETBUILDER1, &mut b1);
            let b1 = check(hr, b1)?;
            let hr = call!(b1, 7, fn(*mut c_void) -> HRESULT, file.raw()); // AddFontFile
            if hr < 0 {
                return None;
            }
            let mut set = null_mut();
            let hr = call!(b1, 6, fn(*mut *mut c_void) -> HRESULT, &mut set); // CreateFontSet
            let set = check(hr, set)?;
            let mut coll = null_mut();
            let hr = call!(f3, 37, fn(*mut c_void, *mut *mut c_void) -> HRESULT, set.raw(), &mut coll);
            check(hr, coll)
        }
    }

    fn find_family(&self, name: &str, coll: Option<&Com>) -> Option<(Com, u32)> {
        let coll = match coll {
            Some(c) => c.clone_ref()?,
            None => self.system_fonts()?,
        };
        let w = crate::win32::wide(name);
        let (mut idx, mut exists) = (0u32, 0i32);
        let hr = unsafe { call!(coll, 5, fn(*const u16, *mut u32, *mut i32) -> HRESULT, w.as_ptr(), &mut idx, &mut exists) };
        (hr >= 0 && exists != 0).then_some((coll, idx))
    }

    /// Returns a predicate telling whether the regular face of `family` has a glyph for a code point.
    pub fn glyph_checker(&self, family: &str, coll: Option<&Com>) -> Option<FontChecker> {
        let (coll, idx) = self.find_family(family, coll)?;
        let mut fam = null_mut();
        let hr = unsafe { call!(coll, 4, fn(u32, *mut *mut c_void) -> HRESULT, idx, &mut fam) };
        let fam = check(hr, fam)?;
        let mut font = null_mut();
        let hr = unsafe { call!(fam, 7, fn(u32, u32, u32, *mut *mut c_void) -> HRESULT, 400, 5, 0, &mut font) };
        check(hr, font).map(FontChecker)
    }

    pub fn text_format(&self, family: &str, size: f32, weight: u32, h: Align, v: Align, ellipsis: bool) -> Option<TextFormat> {
        self.text_format_in(family, None, size, weight, h, v, ellipsis)
    }

    pub fn text_format_in(&self, family: &str, coll: Option<&Com>, size: f32, weight: u32, h: Align, v: Align, ellipsis: bool) -> Option<TextFormat> {
        let fam = crate::win32::wide(family);
        let loc = crate::win32::wide("en-us");
        let mut p = null_mut();
        let hr = unsafe {
            call!(self.0, 15, fn(*const u16, *mut c_void, u32, u32, u32, f32, *const u16, *mut *mut c_void) -> HRESULT,
                fam.as_ptr(), coll.map_or(null_mut(), |c| c.0), weight, 0, 5, size, loc.as_ptr(), &mut p)
        };
        let f = check(hr, p)?;
        let code = |a: Align| match a {
            Align::Leading => 0u32,
            Align::Trailing => 1,
            Align::Center => 2,
        };
        let para = |a: Align| match a {
            Align::Leading => 0u32,
            Align::Trailing => 1,
            Align::Center => 2,
        };
        unsafe {
            call!(f, 3, fn(u32) -> HRESULT, code(h));
            call!(f, 4, fn(u32) -> HRESULT, para(v));
            call!(f, 5, fn(u32) -> HRESULT, 1 /* NO_WRAP */);
        }
        let mut sign = None;
        if ellipsis {
            let mut s = null_mut();
            let hr = unsafe { call!(self.0, 20, fn(*mut c_void, *mut *mut c_void) -> HRESULT, f.raw(), &mut s) };
            if let Some(s) = check(hr, s) {
                let t = Trimming { granularity: 1, delimiter: 0, delimiter_count: 0 };
                unsafe { call!(f, 9, fn(*const Trimming, *mut c_void) -> HRESULT, &t, s.raw()) };
                sign = Some(s);
            }
        }
        Some(TextFormat(f, sign))
    }

    /// Advance width of `s` in DIPs.
    pub fn text_width(&self, s: &[u16], f: &TextFormat) -> f32 {
        if s.is_empty() {
            return 0.0;
        }
        let mut p = null_mut();
        let hr = unsafe {
            call!(self.0, 18, fn(*const u16, u32, *mut c_void, f32, f32, *mut *mut c_void) -> HRESULT,
                s.as_ptr(), s.len() as u32, f.0.raw(), 10_000.0, 1_000.0, &mut p)
        };
        let Some(layout) = check(hr, p) else { return 0.0 };
        let mut m = TextMetrics::default();
        unsafe { call!(layout, 60, fn(*mut TextMetrics) -> HRESULT, &mut m) };
        m.width_trailing_ws
    }
}

pub struct FontChecker(Com);

impl FontChecker {
    pub fn has(&self, cp: u32) -> bool {
        let mut exists = 0i32;
        let hr = unsafe { call!(self.0, 12, fn(u32, *mut i32) -> HRESULT, cp, &mut exists) };
        hr >= 0 && exists != 0
    }
}
