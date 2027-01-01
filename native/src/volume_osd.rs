// SwiftTube: el panel de volumen propio. Con la app abierta se queda con las teclas de volumen (así windows no
// enseña el suyo), cambia el volumen del sistema y muestra la carátula, los controles y una barra con ola.
// Llega y se va con la animación 4, «Temblor y polvo» (al llegar, al revés). Se ajusta en Ajustes → Volumen.
use crate::media_keys::{push, MediaKey};
use crate::popup_anim::{self, Kind};
use crate::volume_bar;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

// medidas del panel antes de escalar
const W: f32 = 740.0;
const H: f32 = 230.0;
const MARGIN: f32 = 150.0;
// la carátula arriba a la izquierda, los botones debajo y la barra a su derecha
const ART: (f32, f32, f32, f32) = (23.0, 23.0, 235.0, 151.0);
const BAR: (f32, f32, f32, f32) = (271.0, 166.0, 651.0, 192.0);
const BUTTONS: [f32; 3] = [51.0, 131.0, 207.0];
const BUTTON_Y: f32 = 179.0;
const STAY: f32 = 3.0;
// lo que tarda en armarse al aparecer
const ARRIVE: f32 = 1.2;

struct Info {
    title: String,
    artist: String,
    url: String,
    playing: bool,
}

static INFO: Mutex<Info> = Mutex::new(Info { title: String::new(), artist: String::new(), url: String::new(), playing: false });
// la carátula ya descargada, con la dirección de la que salió
static COVER: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);
static READY: AtomicBool = AtomicBool::new(false);
// el interruptor de Ajustes; apagado, las teclas de volumen vuelven a ser de windows
static ENABLED: AtomicBool = AtomicBool::new(true);
// la barrita elegida en Ajustes → Volumen: 0 es la de la ola, del 1 en adelante las especiales
static BAR_STYLE: AtomicU32 = AtomicU32::new(0);
// nivel de desenfoque del fondo, de 0 (apagado) a 100
static BLUR: AtomicU32 = AtomicU32::new(50);

pub(crate) fn set_blur(on: bool, level: f32) {
    BLUR.store(if on { level.clamp(0.0, 100.0).round() as u32 } else { 0 }, Ordering::SeqCst);
}

pub(crate) fn set_bar(style: u32) {
    BAR_STYLE.store(style, Ordering::SeqCst);
}

pub(crate) fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::SeqCst);
}

fn playing_now() -> bool {
    INFO.lock().is_ok_and(|i| i.playing)
}

// la app cuenta aquí qué suena
pub(crate) fn set_song(title: String, artist: String, url: String, playing: bool) {
    let Ok(mut info) = INFO.lock() else { return };
    if info.url != url && !url.is_empty() {
        let wanted = url.clone();
        std::thread::spawn(move || {
            if let Some(bytes) = crate::notify::cover_bytes(&wanted) {
                // si mientras tanto cambió la canción, esta ya no sirve
                let current = INFO.lock().is_ok_and(|i| i.url == wanted);
                if current {
                    if let Ok(mut cover) = COVER.lock() {
                        *cover = Some((wanted, bytes));
                    }
                }
            }
        });
    }
    *info = Info { title, artist, url, playing };
}

pub(crate) fn start() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if !STARTED.swap(true, Ordering::SeqCst) {
        let _ = std::thread::Builder::new().name("swifttube-volumen".into()).spawn(|| unsafe { run() });
    }
}

// ---------- windows ----------

#[repr(C)]
struct WndClass {
    style: u32,
    wnd_proc: unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize,
    class_extra: i32,
    window_extra: i32,
    instance: *mut c_void,
    icon: *mut c_void,
    cursor: *mut c_void,
    background: *mut c_void,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct Msg {
    hwnd: *mut c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    x: i32,
    y: i32,
}

#[repr(C)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    image_size: u32,
    x_per_meter: i32,
    y_per_meter: i32,
    used: u32,
    important: u32,
    colors: [u32; 1],
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Size {
    width: i32,
    height: i32,
}

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Blend {
    op: u8,
    flags: u8,
    alpha: u8,
    format: u8,
}

#[repr(C)]
struct Guid {
    a: u32,
    b: u16,
    c: u16,
    d: [u8; 8],
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WndClass) -> u16;
    fn CreateWindowExW(ex_style: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32, parent: *mut c_void, menu: *mut c_void, instance: *mut c_void, param: *mut c_void) -> *mut c_void;
    fn DefWindowProcW(hwnd: *mut c_void, message: u32, wparam: usize, lparam: isize) -> isize;
    fn ShowWindow(hwnd: *mut c_void, command: i32) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostThreadMessageW(thread: u32, message: u32, wparam: usize, lparam: isize) -> i32;
    fn SetTimer(hwnd: *mut c_void, id: usize, elapse: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: *mut c_void, id: usize) -> i32;
    fn SetWindowsHookExW(kind: i32, callback: unsafe extern "system" fn(i32, usize, isize) -> isize, module: *mut c_void, thread: u32) -> *mut c_void;
    fn CallNextHookEx(hook: *mut c_void, code: i32, wparam: usize, lparam: isize) -> isize;
    fn LoadCursorW(instance: *mut c_void, name: *const u16) -> *mut c_void;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn SetCapture(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseCapture() -> i32;
    fn GetDpiForSystem() -> u32;
    fn SetWindowPos(hwnd: *mut c_void, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn DrawTextW(hdc: *mut c_void, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
    fn UpdateLayeredWindow(hwnd: *mut c_void, screen: *mut c_void, position: *const Point, size: *const Size, source: *mut c_void, source_point: *const Point, key: u32, blend: *const Blend, flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    fn CreateDIBSection(hdc: *mut c_void, info: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: *mut c_void, offset: u32) -> *mut c_void;
    fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
    fn DeleteObject(object: *mut c_void) -> i32;
    fn DeleteDC(hdc: *mut c_void) -> i32;
    fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> *mut c_void;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
    fn GdiFlush() -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, model: u32) -> i32;
    fn CoCreateInstance(class: *const Guid, outer: *mut c_void, context: u32, interface: *const Guid, out: *mut *mut c_void) -> i32;
}

const WM_KEY: u32 = 0x8001;

// ---------- el volumen del sistema (core audio) ----------

struct Com(*mut c_void);

impl Com {
    unsafe fn method(&self, index: usize) -> *const c_void {
        let table = *(self.0 as *const *const *const c_void);
        *table.add(index)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(self.method(2));
            release(self.0);
        }
    }
}

// se pide cada vez, por si cambiaste de altavoces o audífonos
unsafe fn endpoint() -> Option<Com> {
    const CLASS: Guid = Guid { a: 0xBCDE0395, b: 0xE52F, c: 0x467C, d: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E] };
    const ENUMERATOR: Guid = Guid { a: 0xA95664D2, b: 0x9614, c: 0x4F35, d: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6] };
    const VOLUME: Guid = Guid { a: 0x5CDF2C82, b: 0x841E, c: 0x4546, d: [0x97, 0x22, 0x0C, 0xF7, 0x40, 0x78, 0x22, 0x9A] };
    let mut raw: *mut c_void = std::ptr::null_mut();
    if CoCreateInstance(&CLASS, std::ptr::null_mut(), 23, &ENUMERATOR, &mut raw) < 0 || raw.is_null() {
        return None;
    }
    let all = Com(raw);
    let default: unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32 = std::mem::transmute(all.method(4));
    let mut raw: *mut c_void = std::ptr::null_mut();
    if default(all.0, 0, 1, &mut raw) < 0 || raw.is_null() {
        return None;
    }
    let device = Com(raw);
    let activate: unsafe extern "system" fn(*mut c_void, *const Guid, u32, *mut c_void, *mut *mut c_void) -> i32 = std::mem::transmute(device.method(3));
    let mut raw: *mut c_void = std::ptr::null_mut();
    if activate(device.0, &VOLUME, 23, std::ptr::null_mut(), &mut raw) < 0 || raw.is_null() {
        return None;
    }
    Some(Com(raw))
}

// el volumen de 0 a 1 y si está en silencio
unsafe fn volume() -> (f32, bool) {
    let Some(end) = endpoint() else { return (0.0, false) };
    let level: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 = std::mem::transmute(end.method(9));
    let muted: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 = std::mem::transmute(end.method(15));
    let (mut value, mut mute) = (0.0f32, 0i32);
    level(end.0, &mut value);
    muted(end.0, &mut mute);
    (value, mute != 0)
}

unsafe fn set_volume(value: f32) {
    let Some(end) = endpoint() else { return };
    let level: unsafe extern "system" fn(*mut c_void, f32, *const Guid) -> i32 = std::mem::transmute(end.method(7));
    level(end.0, value.clamp(0.0, 1.0), std::ptr::null());
}

unsafe fn set_mute(on: bool) {
    let Some(end) = endpoint() else { return };
    let mute: unsafe extern "system" fn(*mut c_void, i32, *const Guid) -> i32 = std::mem::transmute(end.method(14));
    mute(end.0, on as i32, std::ptr::null());
}

// las teclas de silencio, bajar y subir (0xAD a 0xAF) no llegan a windows
unsafe extern "system" fn hook(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == 0 && READY.load(Ordering::Relaxed) && ENABLED.load(Ordering::Relaxed) {
        let key = *(lparam as *const u32);
        if (0xAD..=0xAF).contains(&key) {
            if wparam == 0x100 || wparam == 0x104 {
                PostThreadMessageW(THREAD.load(Ordering::Relaxed), WM_KEY, key as usize, 0);
            }
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn window_proc(hwnd: *mut c_void, message: u32, wparam: usize, lparam: isize) -> isize {
    // un clic en el panel no le quita el foco a lo que estés usando
    if message == 0x21 {
        return 3;
    }
    DefWindowProcW(hwnd, message, wparam, lparam)
}

// ---------- el dibujo ----------

struct Surface {
    dc: *mut c_void,
    bitmap: *mut c_void,
    old: *mut c_void,
    bits: *mut u32,
    len: usize,
}

impl Surface {
    unsafe fn new(width: i32, height: i32) -> Option<Surface> {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let info = BitmapInfo { size: 40, width, height: -height, planes: 1, bit_count: 32, compression: 0, image_size: 0, x_per_meter: 0, y_per_meter: 0, used: 0, important: 0, colors: [0] };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bitmap);
        Some(Surface { dc, bitmap, old, bits: bits.cast(), len: (width * height) as usize })
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

struct Canvas<'a> {
    px: &'a mut [u32],
    w: i32,
    h: i32,
}

impl Canvas<'_> {
    fn blend(&mut self, x: i32, y: i32, color: [f32; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || alpha <= 0.0 {
            return;
        }
        let p = &mut self.px[(y * self.w + x) as usize];
        let a = alpha.min(1.0);
        let mut out = 0xFF00_0000u32;
        for (k, shift) in [16u32, 8, 0].into_iter().enumerate() {
            let under = ((*p >> shift) & 255) as f32;
            out |= ((under + (color[k] - under) * a).round().clamp(0.0, 255.0) as u32) << shift;
        }
        *p = out;
    }

    // pinta una figura descrita por su distancia al borde (negativa por dentro), con el borde suave
    fn shape(&mut self, area: (f32, f32, f32, f32), color: [f32; 3], alpha: f32, distance: impl Fn(f32, f32) -> f32) {
        for y in area.1.floor() as i32..area.3.ceil() as i32 {
            for x in area.0.floor() as i32..area.2.ceil() as i32 {
                let cover = (0.5 - distance(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                self.blend(x, y, color, cover * alpha);
            }
        }
    }
}

// distancia a un rectángulo (izquierda, arriba, derecha, abajo) de esquinas redondas
fn round_rect(x: f32, y: f32, r: (f32, f32, f32, f32), radius: f32) -> f32 {
    let dx = ((r.0 + r.2) / 2.0 - x).abs() - ((r.2 - r.0) / 2.0 - radius);
    let dy = ((r.1 + r.3) / 2.0 - y).abs() - ((r.3 - r.1) / 2.0 - radius);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

// un triángulo que apunta a la derecha (dir 1) o a la izquierda (dir -1)
fn triangle(c: &mut Canvas, cx: f32, cy: f32, dir: f32, s: f32) {
    let (half, height) = (8.0 * s, 10.0 * s);
    let area = (cx - half - 1.0, cy - height - 1.0, cx + half + 1.0, cy + height + 1.0);
    let length = (height * height + 4.0 * half * half).sqrt();
    c.shape(area, [255.0; 3], 1.0, |x, y| {
        let along = (x - cx) * dir;
        let slope = (height * along + 2.0 * half * (y - cy).abs() - height * half) / length;
        slope.max(-half - along)
    });
}

fn load(bytes: &[u8], width: f32, height: f32) -> Option<image::RgbaImage> {
    let img = image::load_from_memory(bytes).ok()?;
    Some(img.resize_to_fill(width.round().max(1.0) as u32, height.round().max(1.0) as u32, image::imageops::FilterType::Lanczos3).to_rgba8())
}

// el color que más destaca en la carátula
fn cover_tint(bytes: &[u8]) -> Option<[f32; 3]> {
    let cells: Vec<[f32; 3]> = load(bytes, 4.0, 4.0)?.pixels().map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]).collect();
    Some(crate::neon::palette(&cells)[0])
}

// la foto de la esfera, la misma que la perilla del reproductor (el tema Original no lleva)
fn knob_photo(side: f32) -> Option<image::RgbaImage> {
    load(&crate::shell::skin::osd_photo(crate::theme::skin())?, side, side)
}

// pega una imagen recortada con esquinas redondas
fn paste(c: &mut Canvas, img: &image::RgbaImage, left: f32, top: f32, radius: f32) {
    let r = (left, top, left + img.width() as f32, top + img.height() as f32);
    for (x, y, p) in img.enumerate_pixels() {
        let (px, py) = (left.round() as i32 + x as i32, top.round() as i32 + y as i32);
        let cover = (0.5 - round_rect(px as f32 + 0.5, py as f32 + 0.5, r, radius)).clamp(0.0, 1.0);
        c.blend(px, py, [p[0] as f32, p[1] as f32, p[2] as f32], cover * p[3] as f32 / 255.0);
    }
}

// el fondo: la carátula difuminada y oscurecida, y encima la carátula nítida
fn background(cover: Option<&[u8]>, w: i32, h: i32, s: f32, blur: u32) -> Vec<u32> {
    let mut px = vec![0xFF17_172Bu32; (w * h) as usize];
    if let Some(bytes) = cover {
        if let Some(wide) = load(bytes, w as f32, h as f32) {
            let mut soft: Vec<[f32; 3]> = wide.pixels().map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
            // 50 es el desenfoque de siempre (18 px); con 0 la carátula queda nítida
            let radius = (blur as f32 * 0.36 * s).round() as usize;
            if radius > 0 {
                crate::popup::blur(&mut soft, w as usize, h as usize, radius);
            }
            for (out, c) in px.iter_mut().zip(soft) {
                let v = |k: usize| (c[k] * 0.55).round().clamp(0.0, 255.0) as u32;
                *out = 0xFF00_0000 | (v(0) << 16) | (v(1) << 8) | v(2);
            }
        }
    }
    let mut canvas = Canvas { px: &mut px, w, h };
    let r = (ART.0 * s, ART.1 * s, ART.2 * s, ART.3 * s);
    match cover.and_then(|b| load(b, r.2 - r.0, r.3 - r.1)) {
        Some(art) => paste(&mut canvas, &art, r.0, r.1, 18.0 * s),
        None => {
            canvas.shape(r, [53.0, 80.0, 200.0], 1.0, |x, y| round_rect(x, y, r, 18.0 * s));
        }
    }
    px
}

struct View<'a> {
    background: &'a [u32],
    photo: Option<&'a image::RgbaImage>,
    fonts: [*mut c_void; 3],
    level: f32,
    muted: bool,
    // el color de la portada, si ya bajó
    tint: Option<[f32; 3]>,
    // cuánta ola hay: 1 sonando, 0 sin música (barra lisa)
    amp: f32,
    time: f32,
    scale: f32,
}

unsafe fn text(dc: *mut c_void, font: *mut c_void, value: &str, r: (f32, f32, f32, f32), s: f32, center: bool) {
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut rect = Rect { left: (r.0 * s) as i32, top: (r.1 * s) as i32, right: (r.2 * s) as i32, bottom: (r.3 * s) as i32 };
    SelectObject(dc, font);
    // una línea, centrada en alto, con puntos suspensivos y sin tratar & como atajo
    DrawTextW(dc, wide.as_ptr(), -1, &mut rect, 0x0004 | 0x0020 | 0x0800 | 0x8000 | center as u32);
}

// dibuja el panel entero
unsafe fn render(shot: &mut Surface, view: &View, w: i32, h: i32) {
    let s = view.scale;
    let (title, artist, playing) = INFO.lock().map_or_else(|_| Default::default(), |i| (i.title.clone(), i.artist.clone(), i.playing));
    {
        let mut c = Canvas { px: shot.pixels(), w, h };
        c.px.copy_from_slice(view.background);

        // anterior, pausa y siguiente
        let cy = BUTTON_Y * s;
        for (i, x) in BUTTONS.iter().enumerate() {
            let cx = x * s;
            let bar = |c: &mut Canvas, left: f32, right: f32| {
                let r = (cx + left * s, cy - 15.0 * s, cx + right * s, cy + 15.0 * s);
                c.shape(r, [255.0; 3], 1.0, |px, py| round_rect(px, py, r, 2.0 * s));
            };
            match i {
                0 => {
                    bar(&mut c, -15.0, -10.0);
                    triangle(&mut c, cx + 3.0 * s, cy, -1.0, 1.5 * s);
                }
                2 => {
                    triangle(&mut c, cx - 3.0 * s, cy, 1.0, 1.5 * s);
                    bar(&mut c, 10.0, 15.0);
                }
                _ if playing => {
                    bar(&mut c, -12.0, -3.0);
                    bar(&mut c, 3.0, 12.0);
                }
                _ => triangle(&mut c, cx + 2.0 * s, cy, 1.0, 1.6 * s),
            }
        }

        let track = (BAR.0 * s, BAR.1 * s, BAR.2 * s, BAR.3 * s);
        let style = BAR_STYLE.load(Ordering::Relaxed);
        if style != 0 {
            let bar = volume_bar::Bar { track, scale: s, level: view.level, muted: view.muted, amp: view.amp, time: view.time };
            volume_bar::draw(c.px, w, h, style, &bar);
        } else {
            // la barra con ola
            let radius = (track.3 - track.1) / 2.0;
            c.shape(track, [255.0; 3], 0.18, |x, y| round_rect(x, y, track, radius));
            let level = view.level.clamp(0.0, 1.0);
            let end = track.0 + (track.2 - track.0) * level;
            if level > 0.0 {
                let fill = (track.0, track.1, end.max(track.0 + 2.0 * radius), track.3);
                let colors: [([f32; 3], f32, f32); 2] = if view.muted {
                    [([90.0, 90.0, 105.0], 2.0, 6.0), ([130.0, 130.0, 145.0], 0.0, 10.0)]
                } else {
                    let front = view.tint.unwrap_or([30.0, 167.0, 255.0]);
                    // la ola de atrás es el mismo color, más oscuro
                    [(front.map(|v| v * 0.6), 2.0, 6.0), (front, 0.0, 10.0)]
                };
                for (color, phase, depth) in colors {
                    c.shape(fill, color, 1.0, |x, y| {
                        let angle = x / (44.0 * s) * std::f32::consts::TAU + phase - view.time * 5.0;
                        // sin ola las dos capas quedan a la misma altura y lisas
                        let rest = 12.0 + (depth + 2.0 - 12.0) * view.amp;
                        // las alturas de la ola se ajustan al grosor de la barra
                        let surface = track.1 + (rest + 5.0 * view.amp * angle.sin()) * (track.3 - track.1) / 42.0;
                        round_rect(x, y, fill, radius).max(surface - y)
                    });
                }
            }

            // la foto al final de la ola, con su brillo
            let r = 18.0 * s;
            let ring = crate::shell::skin::osd_ring(crate::theme::skin());
            let cx = end.clamp(track.0 + r, track.2 - r * 0.6);
            let cy = (track.1 + track.3) / 2.0;
            for y in (cy - r - 10.0 * s) as i32..(cy + r + 10.0 * s) as i32 {
                for x in (cx - r - 10.0 * s) as i32..(cx + r + 10.0 * s) as i32 {
                    let out = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - r;
                    if out > 0.0 {
                        let fade = (1.0 - out / (10.0 * s)).max(0.0);
                        c.blend(x, y, ring, 0.6 * fade * fade);
                    }
                }
            }
            let area = (cx - r, cy - r, cx + r, cy + r);
            c.shape(area, ring, 1.0, |x, y| (x - cx).hypot(y - cy) - r);
            if let Some(photo) = view.photo {
                let half = photo.width() as f32 / 2.0;
                paste(&mut c, photo, cx - half, cy - half, half);
            }
        }

        // el borde fino del panel
        let edge = (0.0, 0.0, w as f32, h as f32);
        c.shape(edge, [255.0; 3], 0.2, |x, y| (round_rect(x, y, edge, 32.0 * s) + s).abs() - s);
    }

    SetBkMode(shot.dc, 1);
    SetTextColor(shot.dc, 0x00FF_FFFF);
    let title = if title.is_empty() { "SwiftTube" } else { title.as_str() };
    text(shot.dc, view.fonts[0], title, (271.0, 60.0, 715.0, 108.0), s, false);
    text(shot.dc, view.fonts[1], &artist, (273.0, 108.0, 715.0, 134.0), s, false);
    let number = if view.muted { "0".to_string() } else { format!("{}", (view.level * 100.0).round() as i32) };
    text(shot.dc, view.fonts[2], &number, (665.0, 160.0, 727.0, 198.0), s, true);
    GdiFlush();

    // las esquinas redondas: windows pide el color ya multiplicado por la transparencia
    let whole = (0.0, 0.0, w as f32, h as f32);
    for (i, p) in shot.pixels().iter_mut().enumerate() {
        let (x, y) = ((i as i32 % w) as f32 + 0.5, (i as i32 / w) as f32 + 0.5);
        let a = (0.5 - round_rect(x, y, whole, 32.0 * s)).clamp(0.0, 1.0);
        let v = |shift: u32| (((*p >> shift) & 255) as f32 * a).round() as u32;
        *p = (((a * 255.0).round() as u32) << 24) | (v(16) << 16) | (v(8) << 8) | v(0);
    }
}

// el gancho del teclado y el bucle que windows necesita para llamarlo, mientras la app siga abierta
unsafe fn watch_keys() {
    if SetWindowsHookExW(13, hook, module(), 0).is_null() {
        return;
    }
    READY.store(true, Ordering::Relaxed);
    let mut msg: Msg = std::mem::zeroed();
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        DispatchMessageW(&msg);
    }
}

unsafe fn run() {
    CoInitializeEx(std::ptr::null_mut(), 2);
    // sin salida de audio no se toca ninguna tecla
    if endpoint().is_none() {
        return;
    }
    // tamaño: tres cuartos del diseño, según la escala de la pantalla
    let s = GetDpiForSystem().max(96) as f32 / 96.0 * 0.75;
    let (w, h, margin) = ((W * s).round() as i32, (H * s).round() as i32, (MARGIN * s).round() as i32);
    let (ow, oh) = (w + 2 * margin, h + 2 * margin);
    let origin = (((40.0 * s) as i32) - margin, ((40.0 * s) as i32) - margin);

    let class: Vec<u16> = "SwiftTubeVolumen\0".encode_utf16().collect();
    let info = WndClass {
        style: 0,
        wnd_proc: window_proc,
        class_extra: 0,
        window_extra: 0,
        instance: std::ptr::null_mut(),
        icon: std::ptr::null_mut(),
        cursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
        background: std::ptr::null_mut(),
        menu_name: std::ptr::null(),
        class_name: class.as_ptr(),
    };
    RegisterClassW(&info);
    // con transparencia, encima de todo, sin botón en la barra de tareas y sin robar el foco
    let hwnd = CreateWindowExW(0x0008_0000 | 0x8 | 0x80 | 0x0800_0000, class.as_ptr(), class.as_ptr(), 0x8000_0000, origin.0, origin.1, ow, oh, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
    if hwnd.is_null() {
        return;
    }
    let (Some(mut shot), Some(mut out)) = (Surface::new(w, h), Surface::new(ow, oh)) else { return };

    let face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
    let font = |size: f32| CreateFontW(-((size * s) as i32), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr());
    let fonts = [font(36.0), font(20.0), font(30.0)];

    // la ventana ya creó la cola de mensajes de este hilo; el gancho vive en otro que no hace nada más, así
    // ningún dibujo lo retrasa y windows no lo da por colgado
    THREAD.store(current_thread(), Ordering::Relaxed);
    let _ = std::thread::Builder::new().name("swifttube-teclas".into()).spawn(|| unsafe { watch_keys() });
    let mut msg: Msg = std::mem::zeroed();

    let born = Instant::now();
    let mut active = Instant::now();
    let mut leaving: Option<Instant> = None;
    let mut arriving: Option<Instant> = None;
    let mut amp = 0.0f32;
    let mut visible = false;
    let mut dragging = false;
    let mut level = 0.0f32;
    let mut muted = false;
    let mut photo: Option<image::RgbaImage> = None;
    let mut used = String::from("-");
    let mut blur = BLUR.load(Ordering::Relaxed);
    let mut back = background(None, w, h, s, blur);
    let mut tint = None;

    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        // el punto del ratón dentro del panel
        let mx = (msg.lparam & 0xFFFF) as u16 as i16 as f32 - margin as f32;
        let my = ((msg.lparam >> 16) & 0xFFFF) as u16 as i16 as f32 - margin as f32;
        let level_at = |x: f32| ((x / s - BAR.0) / (BAR.2 - BAR.0)).clamp(0.0, 1.0);
        match msg.message {
            WM_KEY => {
                let (now, mute) = volume();
                match msg.wparam {
                    0xAD => set_mute(!mute),
                    key => {
                        set_volume(now + if key == 0xAF { 0.02 } else { -0.02 });
                        if mute {
                            set_mute(false);
                        }
                    }
                }
                (level, muted) = volume();
                active = Instant::now();
                leaving = None;
                if !visible {
                    visible = true;
                    arriving = Some(Instant::now());
                    amp = if playing_now() { 1.0 } else { 0.0 };
                    photo = knob_photo(32.0 * s);
                    SetTimer(hwnd, 1, 33, std::ptr::null());
                    ShowWindow(hwnd, 4);
                    SetWindowPos(hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
                }
            }
            // clic izquierdo
            0x201 if leaving.is_none() => {
                active = Instant::now();
                if (BAR.1 * s - 12.0..=BAR.3 * s + 12.0).contains(&my) && (BAR.0 * s - 12.0..=BAR.2 * s + 12.0).contains(&mx) {
                    dragging = true;
                    SetCapture(hwnd);
                    set_volume(level_at(mx));
                    set_mute(false);
                } else {
                    let hit = BUTTONS.iter().position(|x| (mx - x * s).hypot(my - BUTTON_Y * s) <= 32.0 * s);
                    match hit {
                        Some(0) => push(MediaKey::Previous),
                        Some(1) => push(MediaKey::PlayPause),
                        Some(2) => push(MediaKey::Next),
                        _ => {}
                    }
                }
            }
            // arrastrar la barra
            0x200 if dragging => {
                active = Instant::now();
                set_volume(level_at(mx));
            }
            0x202 if dragging => {
                dragging = false;
                ReleaseCapture();
            }
            // cada fotograma
            0x113 => {}
            _ => {
                DispatchMessageW(&msg);
                continue;
            }
        }
        if !visible || (msg.message != 0x113 && msg.message != WM_KEY) {
            continue;
        }

        // se apagó en Ajustes mientras estaba en pantalla
        if !ENABLED.load(Ordering::Relaxed) {
            visible = false;
            leaving = None;
            KillTimer(hwnd, 1);
            ShowWindow(hwnd, 0);
            continue;
        }

        (level, muted) = volume();
        // con el ratón encima se queda
        let mut cursor = Point { x: 0, y: 0 };
        GetCursorPos(&mut cursor);
        let (left, top) = (origin.0 + margin, origin.1 + margin);
        if leaving.is_none() && (left..left + w).contains(&cursor.x) && (top..top + h).contains(&cursor.y) {
            active = Instant::now();
        }
        if leaving.is_none() && active.elapsed().as_secs_f32() > STAY {
            leaving = Some(Instant::now());
        }
        let gone = leaving.map(|start| start.elapsed().as_secs_f32() / Kind::Quake.secs());
        if gone.is_some_and(|t| t >= 1.0) {
            visible = false;
            leaving = None;
            KillTimer(hwnd, 1);
            ShowWindow(hwnd, 0);
            continue;
        }

        // carátula nueva, o canción sin carátula
        let url = INFO.lock().map(|i| i.url.clone()).unwrap_or_default();
        // si cambió el desenfoque en Ajustes, se rehace el fondo
        let wanted = BLUR.load(Ordering::Relaxed);
        if wanted != blur {
            blur = wanted;
            used = String::from("-");
        }
        if url != used {
            let ready = COVER.lock().ok().and_then(|c| c.as_ref().filter(|(u, _)| *u == url).map(|(_, b)| b.clone()));
            if let Some(bytes) = ready {
                back = background(Some(&bytes), w, h, s, blur);
                tint = cover_tint(&bytes);
                used = url;
            } else if !used.is_empty() {
                back = background(None, w, h, s, blur);
                tint = None;
                used.clear();
            }
        }

        // la ola sube o se aplana poco a poco al poner o pausar la música
        amp += (if playing_now() { 1.0 } else { 0.0 } - amp) * 0.2;
        if amp < 0.01 {
            amp = 0.0;
        }
        if arriving.is_some_and(|start| start.elapsed().as_secs_f32() >= ARRIVE) {
            arriving = None;
        }
        // lo que falta para estar entero, de 1 a 0: la misma animación de irse, al revés
        let coming = arriving.map(|start| 1.0 - start.elapsed().as_secs_f32() / ARRIVE);
        let view = View { background: &back, photo: photo.as_ref(), fonts, level, muted, tint, amp, time: born.elapsed().as_secs_f32(), scale: s };
        render(&mut shot, &view, w, h);
        match gone.or(coming) {
            Some(t) => popup_anim::frame(Kind::Quake, out.pixels(), ow, shot.pixels(), w, margin, t, s),
            None => {
                let target = out.pixels();
                target.fill(0);
                for (y, row) in shot.pixels().chunks(w as usize).enumerate() {
                    let start = (y + margin as usize) * ow as usize + margin as usize;
                    target[start..start + w as usize].copy_from_slice(row);
                }
            }
        }
        let position = Point { x: origin.0, y: origin.1 };
        let size = Size { width: ow, height: oh };
        let zero = Point { x: 0, y: 0 };
        let blend = Blend { op: 0, flags: 0, alpha: 255, format: 1 };
        UpdateLayeredWindow(hwnd, std::ptr::null_mut(), &position, &size, out.dc, &zero, 0, &blend, 2);
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

unsafe fn current_thread() -> u32 {
    GetCurrentThreadId()
}

unsafe fn module() -> *mut c_void {
    GetModuleHandleW(std::ptr::null())
}
