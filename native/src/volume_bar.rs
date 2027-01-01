// SwiftTube: las barritas especiales del panel de volumen (Ajustes → Volumen). Cada una sustituye a la de la ola:
// papel de baño, balón con estela, gatito con ola de arcoíris y rueda sobre asfalto. Es dibujo puro, sin windows,
// para que la vista previa de Ajustes salga igual que el panel.
use std::f32::consts::{PI, TAU};

// lo que se guarda en Ajustes y el nombre que se ve; el número de cada una es su posición empezando en 1
pub(crate) const STYLES: [(&str, &str); 4] = [("papel", "Papel de baño"), ("balon", "Balón de fútbol"), ("gato", "Gatito arcoíris"), ("rueda", "Rueda en el asfalto")];

pub(crate) fn code(key: &str) -> u32 {
    STYLES.iter().position(|(k, _)| *k == key).map_or(1, |i| i as u32 + 1)
}

pub(crate) struct Bar {
    // el hueco de la barra, en píxeles: izquierda, arriba, derecha, abajo
    pub track: (f32, f32, f32, f32),
    pub scale: f32,
    pub level: f32,
    pub muted: bool,
    // 1 con música, 0 sin ella
    pub amp: f32,
    pub time: f32,
}

type Color = [f32; 3];

struct Ink<'a> {
    px: &'a mut [u32],
    w: i32,
    h: i32,
    // en silencio todo sale en gris
    gray: bool,
}

impl Ink<'_> {
    fn blend(&mut self, x: i32, y: i32, mut color: Color, alpha: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || alpha <= 0.0 {
            return;
        }
        if self.gray {
            let v = (color[0] * 0.3 + color[1] * 0.59 + color[2] * 0.11) * 0.7;
            color = [v, v, v * 1.08];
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

    // una figura por su distancia al borde (negativa por dentro), con el borde suave
    fn shape(&mut self, area: (f32, f32, f32, f32), color: Color, alpha: f32, distance: impl Fn(f32, f32) -> f32) {
        for y in area.1.floor() as i32..area.3.ceil() as i32 {
            for x in area.0.floor() as i32..area.2.ceil() as i32 {
                let cover = (0.5 - distance(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                self.blend(x, y, color, cover * alpha);
            }
        }
    }

    fn rect(&mut self, r: (f32, f32, f32, f32), radius: f32, color: Color, alpha: f32) {
        self.shape(r, color, alpha, |x, y| round_rect(x, y, r, radius));
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, color: Color, alpha: f32) {
        self.shape((cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0), color, alpha, |x, y| (x - cx).hypot(y - cy) - r);
    }

    // una línea gruesa de puntas redondas
    fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, color: Color, alpha: f32) {
        let half = width / 2.0;
        let area = (a.0.min(b.0) - half - 1.0, a.1.min(b.1) - half - 1.0, a.0.max(b.0) + half + 1.0, a.1.max(b.1) + half + 1.0);
        let d = (b.0 - a.0, b.1 - a.1);
        let length = (d.0 * d.0 + d.1 * d.1).max(0.0001);
        self.shape(area, color, alpha, |x, y| {
            let t = (((x - a.0) * d.0 + (y - a.1) * d.1) / length).clamp(0.0, 1.0);
            (x - a.0 - d.0 * t).hypot(y - a.1 - d.1 * t) - half
        });
    }
}

fn round_rect(x: f32, y: f32, r: (f32, f32, f32, f32), radius: f32) -> f32 {
    let dx = ((r.0 + r.2) / 2.0 - x).abs() - ((r.2 - r.0) / 2.0 - radius);
    let dy = ((r.1 + r.3) / 2.0 - y).abs() - ((r.3 - r.1) / 2.0 - radius);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

// un número de 0 a 1 que siempre es el mismo para la misma casilla
fn noise(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 1023) as f32 / 1023.0
}

// por dónde va lo que hace de perilla, sin salirse de la barra
fn knob_x(bar: &Bar, half: f32) -> f32 {
    let t = bar.track;
    (t.0 + (t.2 - t.0) * bar.level.clamp(0.0, 1.0)).clamp(t.0 + half, t.2 - half)
}

pub(crate) fn draw(px: &mut [u32], w: i32, h: i32, style: u32, bar: &Bar) {
    let mut ink = Ink { px, w, h, gray: bar.muted };
    match style {
        2 => ball(&mut ink, bar),
        3 => cat(&mut ink, bar),
        4 => wheel(&mut ink, bar),
        _ => paper(&mut ink, bar),
    }
}

// el rollo rueda hacia la derecha y va dejando el papel tendido; mientras más sale, más delgado queda
fn paper(ink: &mut Ink, bar: &Bar) {
    let (s, t) = (bar.scale, bar.track);
    let cy = (t.1 + t.3) / 2.0;
    let radius = (23.0 - 7.0 * bar.level.clamp(0.0, 1.0)) * s;
    let cx = knob_x(bar, radius);
    let (top, bottom) = (cy + 1.0 * s, cy + 15.0 * s);
    // el recorrido que falta
    ink.rect((t.0, bottom - 3.0 * s, t.2, bottom), 1.5 * s, [255.0; 3], 0.18);
    // la tira de papel, con la punta rasgada a la izquierda
    let area = (t.0 - 1.0, top - 1.0, cx + 1.0, bottom + 1.0);
    ink.shape(area, [244.0, 243.0, 238.0], 1.0, |x, y| {
        let tooth = ((y - top) / (4.0 * s)).rem_euclid(1.0);
        let torn = t.0 + (tooth - 0.5).abs() * 5.0 * s;
        (top - y).max(y - bottom).max(torn - x).max(x - cx)
    });
    ink.rect((t.0 + 4.0 * s, bottom - 2.5 * s, cx, bottom), 0.0, [200.0, 198.0, 192.0], 0.6);
    // los cortes entre cuadritos y el relieve
    let mut x = t.0 + 26.0 * s;
    while x < cx - radius {
        let mut y = top + 1.5 * s;
        while y < bottom - 1.0 * s {
            ink.line((x, y), (x, y + 1.6 * s), 1.1 * s, [150.0, 148.0, 145.0], 0.9);
            y += 3.4 * s;
        }
        for (dx, dy) in [(-18.0, 4.0), (-13.0, 9.0), (-8.0, 4.0)] {
            ink.disc(x + dx * s, top + dy * s, 1.0 * s, [208.0, 206.0, 200.0], 1.0);
        }
        x += 26.0 * s;
    }
    // el rollo: sombra, papel, vueltas, cartón y agujero
    let ry = bottom - radius;
    ink.disc(cx + 2.0 * s, ry + 1.5 * s, radius, [0.0; 3], 0.3);
    ink.disc(cx, ry, radius, [214.0, 212.0, 206.0], 1.0);
    ink.disc(cx, ry, radius - 1.4 * s, [250.0, 249.0, 245.0], 1.0);
    let turn = (cx - t.0) / radius;
    let core = 8.0 * s;
    for k in 0..2 {
        let ring = core + (radius - core) * (k as f32 + 1.0) / 3.0;
        let start = turn + k as f32 * 2.4;
        for i in 0..14 {
            let at = |n: i32| {
                let a = start + n as f32 * 0.3;
                (cx + a.cos() * ring, ry + a.sin() * ring)
            };
            ink.line(at(i), at(i + 1), 1.2 * s, [190.0, 188.0, 182.0], 0.85);
        }
    }
    ink.disc(cx, ry, core, [181.0, 137.0, 92.0], 1.0);
    ink.disc(cx, ry, core - 2.6 * s, [72.0, 52.0, 38.0], 1.0);
    ink.disc(cx + turn.cos() * (core - 1.3 * s), ry + turn.sin() * (core - 1.3 * s), 1.1 * s, [120.0, 88.0, 58.0], 1.0);
}

fn ball(ink: &mut Ink, bar: &Bar) {
    let (s, t) = (bar.scale, bar.track);
    let cy = (t.1 + t.3) / 2.0;
    let r = 19.0 * s;
    let cx = knob_x(bar, r);
    ink.rect((t.0, cy - 3.0 * s, t.2, cy + 3.0 * s), 3.0 * s, [255.0; 3], 0.18);
    // la estela: se abre y se enciende al acercarse al balón
    let long = (cx - t.0).max(1.0);
    let area = (t.0, cy - r, cx, cy + r);
    for y in area.1.floor() as i32..area.3.ceil() as i32 {
        for x in area.0.floor() as i32..cx.ceil() as i32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let near = ((fx - t.0) / long).clamp(0.0, 1.0);
            let half = (2.0 + 15.0 * near * near) * s;
            let off = (fy - cy).abs() / half;
            if off < 1.0 {
                let flicker = 0.85 + 0.15 * (fx / (9.0 * s) - bar.time * 14.0 * bar.amp + (fy - cy) / (4.0 * s)).sin();
                let color = [255.0, 140.0 + 110.0 * near * (1.0 - off), 40.0 + 200.0 * near * near * (1.0 - off)];
                ink.blend(x, y, color, near.powf(0.7) * (1.0 - off * off) * flicker);
            }
        }
    }
    // rayas de velocidad que corren hacia atrás
    for (i, dy) in [-15.0f32, 14.0, -7.0].into_iter().enumerate() {
        let run = (bar.time * (0.9 + 0.25 * i as f32) * bar.amp + i as f32 * 0.37).fract();
        let end = cx - r - run * 60.0 * s;
        let start = (end - 22.0 * s).max(t.0);
        if end > start {
            ink.line((start, cy + dy * s), (end, cy + dy * s), 1.6 * s, [255.0; 3], 0.6 * (1.0 - run));
        }
    }
    // el balón gira según lo que ha recorrido
    let turn = (cx - t.0) / r;
    ink.disc(cx, cy, r, [40.0, 40.0, 46.0], 1.0);
    ink.disc(cx, cy, r - 1.3 * s, [248.0, 248.0, 250.0], 1.0);
    let pentagon = |px: f32, py: f32, size: f32, spin: f32, x: f32, y: f32| {
        let (dx, dy) = (x - px, y - py);
        let a = (dy.atan2(dx) - spin).rem_euclid(TAU / 5.0) - PI / 5.0;
        dx.hypot(dy) * a.cos() - size * (PI / 5.0).cos()
    };
    let inside = move |x: f32, y: f32| (x - cx).hypot(y - cy) - (r - 1.0 * s);
    let area = (cx - r, cy - r, cx + r, cy + r);
    ink.shape(area, [28.0, 28.0, 34.0], 1.0, |x, y| pentagon(cx, cy, 7.0 * s, turn, x, y));
    for i in 0..5 {
        let a = turn + i as f32 * TAU / 5.0;
        let (ox, oy) = (cx + a.cos() * r * 0.92, cy + a.sin() * r * 0.92);
        ink.shape(area, [28.0, 28.0, 34.0], 1.0, |x, y| pentagon(ox, oy, 6.0 * s, a + PI, x, y).max(inside(x, y)));
        ink.line((cx + a.cos() * 7.0 * s, cy + a.sin() * 7.0 * s), (ox, oy), 1.1 * s, [70.0, 70.0, 80.0], 1.0);
        let b = a + PI / 5.0;
        let next = (cx + b.cos() * r * 0.88, cy + b.sin() * r * 0.88);
        ink.line((ox - a.cos() * 4.0 * s, oy - a.sin() * 4.0 * s), next, 1.0 * s, [120.0, 120.0, 130.0], 0.9);
        let c = a + TAU / 5.0;
        let other = (cx + c.cos() * (r * 0.92 - 4.0 * s), cy + c.sin() * (r * 0.92 - 4.0 * s));
        ink.line(next, other, 1.0 * s, [120.0, 120.0, 130.0], 0.9);
    }
    // brillo
    ink.disc(cx - r * 0.35, cy - r * 0.42, r * 0.22, [255.0; 3], 0.45);
}

// el gatito, dibujado a cuadritos: k contorno, o naranja, d rayas, c hocico y panza, p rosado, e ojos
const CAT: [&str; 13] = [
    "............k...k.",
    "...........kpk.kpk",
    "kk.........koookok",
    "kok........kooooook",
    "kdk.kkkkkkkooeooeok",
    ".kokoododoookoooocck",
    "..kooododooooccpccck",
    "...koododoooooccccck",
    "...koooooooookkkkkk.",
    "...kocccccccok......",
    "....kkkkkkkkk.......",
    "....................",
    "....................",
];
// las patas en dos pasos, para que corra
const LEGS: [[&str; 3]; 2] = [["...kok.kok..kok.kok.", "...kk..kk....kk..kk.", "...................."], ["....kokok....kokok..", "....kk.kk....kk.kk..", "...................."]];

fn cat(ink: &mut Ink, bar: &Bar) {
    let (s, t) = (bar.scale, bar.track);
    let cy = (t.1 + t.3) / 2.0;
    let cell = 2.5 * s;
    let half = 10.0 * cell;
    let cx = knob_x(bar, half);
    ink.rect((t.0, cy - 3.0 * s, t.2, cy + 3.0 * s), 3.0 * s, [255.0; 3], 0.18);
    // la ola de arcoíris, seis franjas que suben y bajan juntas
    const RAINBOW: [Color; 6] = [[255.0, 59.0, 72.0], [255.0, 150.0, 40.0], [255.0, 224.0, 50.0], [70.0, 214.0, 90.0], [42.0, 160.0, 255.0], [152.0, 92.0, 236.0]];
    let stripe = 4.2 * s;
    let end = cx - half + 12.0 * s;
    let wave = |x: f32| 4.5 * s * bar.amp * (x / (52.0 * s) * TAU - bar.time * 6.0).sin();
    for (i, color) in RAINBOW.into_iter().enumerate() {
        let from = -3.0 * stripe + i as f32 * stripe;
        let area = (t.0, cy - 20.0 * s, end, cy + 20.0 * s);
        ink.shape(area, color, 1.0, |x, y| {
            let top = cy + from + wave(x);
            (top - y).max(y - top - stripe - 0.6).max(t.0 - x).max(x - end)
        });
    }
    // estrellitas que titilan por delante
    for i in 0..6 {
        let x = t.0 + (t.2 - t.0) * (i as f32 + 0.5) / 6.0;
        if x > cx + half {
            let glow = 0.5 + 0.5 * (bar.time * 4.0 * bar.amp + i as f32 * 1.9).sin();
            let y = cy + if i % 2 == 0 { -11.0 } else { 10.0 } * s;
            let long = (1.5 + 2.5 * glow) * s;
            ink.line((x - long, y), (x + long, y), 1.2 * s, [255.0; 3], 0.3 + 0.5 * glow);
            ink.line((x, y - long), (x, y + long), 1.2 * s, [255.0; 3], 0.3 + 0.5 * glow);
        }
    }
    let step = if bar.amp > 0.5 { ((bar.time * 8.0) as usize) % 2 } else { 0 };
    let hop = if step == 1 { -cell * 0.6 } else { 0.0 };
    let (left, top) = (cx - half, cy - 7.0 * cell + hop);
    let rows = CAT[..11].iter().chain(LEGS[step].iter());
    for (row, line) in rows.enumerate() {
        for (col, mark) in line.chars().enumerate() {
            let color = match mark {
                'k' => [46.0, 26.0, 20.0],
                'o' => [247.0, 154.0, 60.0],
                'd' => [200.0, 96.0, 30.0],
                'c' => [255.0, 236.0, 208.0],
                'p' => [255.0, 140.0, 160.0],
                'e' => [30.0, 40.0, 30.0],
                _ => continue,
            };
            let (x, y) = (left + col as f32 * cell, top + row as f32 * cell);
            ink.rect((x, y, x + cell + 0.35, y + cell + 0.35), 0.0, color, 1.0);
        }
    }
}

fn wheel(ink: &mut Ink, bar: &Bar) {
    let (s, t) = (bar.scale, bar.track);
    let cy = (t.1 + t.3) / 2.0;
    let r = 19.0 * s;
    let cx = knob_x(bar, r);
    let road = (t.0, cy + 2.0 * s, t.2, cy + 22.0 * s);
    // el asfalto, con su grano
    let grain = 2.0 * s;
    for y in road.1.floor() as i32..road.3.ceil() as i32 {
        for x in road.0.floor() as i32..road.2.ceil() as i32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let cover = (0.5 - round_rect(fx, fy, road, 5.0 * s)).clamp(0.0, 1.0);
            let n = noise(((fx - road.0) / grain) as i32, ((fy - road.1) / grain) as i32);
            let v = 58.0 + 30.0 * n + if n > 0.93 { 55.0 } else { 0.0 };
            ink.blend(x, y, [v, v, v + 5.0], cover);
        }
    }
    // la raya del centro: amarilla por donde ya pasó, apagada por delante
    let mut x = road.0 + 7.0 * s;
    let line = cy + 13.0 * s;
    while x < road.2 - 7.0 * s {
        let end = (x + 16.0 * s).min(road.2 - 7.0 * s);
        ink.line((x, line), (end, line), 2.6 * s, [150.0, 150.0, 150.0], 0.6);
        if x < cx {
            ink.line((x, line), (end.min(cx), line), 2.6 * s, [255.0, 204.0, 40.0], 1.0);
        }
        x += 26.0 * s;
    }
    // la marca de la rueda y el polvo que levanta
    let wy = cy + 8.0 * s - r;
    ink.rect((road.0, cy + 6.0 * s, cx, cy + 9.0 * s), 1.5 * s, [15.0, 15.0, 18.0], 0.55);
    for i in 0..4 {
        let run = (bar.time * 1.6 * bar.amp + i as f32 * 0.25).fract();
        if cx - r - run * 30.0 * s > t.0 {
            ink.disc(cx - r * 0.8 - run * 30.0 * s, cy + 4.0 * s - run * 9.0 * s - (i % 2) as f32 * 3.0 * s, (2.0 + 4.0 * run) * s, [190.0, 185.0, 178.0], 0.55 * (1.0 - run) * bar.amp);
        }
    }
    // la rueda: goma con dibujo, aro plateado y cinco radios
    let turn = (cx - t.0) / r + bar.time * 5.0 * bar.amp;
    let at = |a: f32, d: f32| (cx + a.cos() * d, wy + a.sin() * d);
    ink.disc(cx, wy, r, [18.0, 18.0, 22.0], 1.0);
    for i in 0..14 {
        let a = turn + i as f32 * TAU / 14.0;
        ink.line(at(a, r - 3.2 * s), at(a + 0.12, r - 0.8 * s), 1.6 * s, [76.0, 76.0, 84.0], 1.0);
    }
    ink.disc(cx, wy, r * 0.66, [205.0, 210.0, 218.0], 1.0);
    ink.disc(cx, wy, r * 0.52, [62.0, 66.0, 76.0], 1.0);
    for i in 0..5 {
        let a = turn + i as f32 * TAU / 5.0;
        ink.line((cx, wy), at(a, r * 0.56), 3.4 * s, [222.0, 226.0, 234.0], 1.0);
    }
    ink.disc(cx, wy, r * 0.2, [235.0, 238.0, 244.0], 1.0);
    ink.disc(cx, wy, r * 0.08, [90.0, 94.0, 104.0], 1.0);
}

// lo que mide la vista previa de Ajustes, en unidades del panel, y la escala a la que se dibuja
pub(crate) const PREVIEW: (f32, f32) = (400.0, 74.0);
const PREVIEW_SCALE: f32 = 1.5;

// la barrita sobre fondo oscuro, lista para subir como imagen (rgba ya multiplicado por su transparencia)
pub(crate) fn preview(style: u32, time: f32, moving: bool, out: &mut Vec<u8>) -> (u32, u32) {
    let s = PREVIEW_SCALE;
    let (w, h) = ((PREVIEW.0 * s) as i32, (PREVIEW.1 * s) as i32);
    let mut px = vec![0xFF1E_1E30u32; (w * h) as usize];
    let level = if moving { 0.55 + 0.35 * (time * 1.3).sin() } else { 0.68 };
    let bar = Bar { track: (10.0 * s, 28.0 * s, 390.0 * s, 54.0 * s), scale: s, level, muted: false, amp: 1.0, time };
    draw(&mut px, w, h, style, &bar);
    let whole = (0.0, 0.0, w as f32, h as f32);
    out.clear();
    for (i, p) in px.iter().enumerate() {
        let (x, y) = ((i as i32 % w) as f32 + 0.5, (i as i32 / w) as f32 + 0.5);
        let a = (0.5 - round_rect(x, y, whole, 16.0 * s)).clamp(0.0, 1.0);
        let v = |shift: u32| (((*p >> shift) & 255) as f32 * a).round() as u8;
        out.extend_from_slice(&[v(16), v(8), v(0), (a * 255.0).round() as u8]);
    }
    (w as u32, h as u32)
}
