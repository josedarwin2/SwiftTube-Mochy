// typed access to AppSettings and its shared prefs json, so saved settings keep the same shape they always had

use crate::audio::eq::{Band, BandKind, EqSettings};
use crate::gfx::BlurQuality;
use mochy_core::library::AppSettings;
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Category {
    AudioLab,
    Playback,
    NowPlaying,
    Behavior,
    Appearance,
    Storage,
    Devices,
    Integrations,
    Modules,
    Profiles,
    Local,
    Advanced,
    Experimental,
    // SwiftTube: va al final para no mover el número de las demás secciones
    Notifications,
    Lyrics,
    Overlay,
    Volume,
}

impl Category {
    // SwiftTube: sin Módulos, Perfiles ni Experimental
    pub(crate) const ALL: [Category; 14] = [
        Category::AudioLab,
        Category::Playback,
        Category::NowPlaying,
        Category::Behavior,
        Category::Volume,
        Category::Notifications,
        Category::Lyrics,
        Category::Overlay,
        Category::Appearance,
        Category::Integrations,
        Category::Storage,
        Category::Devices,
        Category::Local,
        Category::Advanced,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::AudioLab => "Laboratorio de audio",
            Self::Playback => "Reproducción",
            Self::NowPlaying => "Reproduciendo ahora",
            Self::Behavior => "Comportamiento",
            Self::Appearance => "Personalización",
            Self::Storage => "Almacenamiento",
            Self::Devices => "Dispositivos",
            Self::Integrations => "Integraciones",
            Self::Modules => "Módulos",
            Self::Profiles => "Perfiles",
            Self::Local => "Música local",
            Self::Advanced => "Avanzado",
            Self::Experimental => "Experimental",
            Self::Notifications => "Notificaciones",
            Self::Lyrics => "Lyrics",
            Self::Overlay => "Overlay de letras",
            Self::Volume => "Volumen",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::AudioLab => "volume",
            Self::Playback => "play",
            Self::NowPlaying => "lyrics",
            Self::Behavior => "pointer",
            Self::Appearance => "sparkles",
            Self::Storage => "download",
            Self::Devices => "swap",
            Self::Integrations => "share",
            Self::Modules => "flask",
            Self::Profiles => "artist",
            Self::Local => "music",
            Self::Advanced => "settings",
            Self::Experimental => "flask",
            Self::Notifications => "radio",
            Self::Lyrics => "radio",
            Self::Overlay => "winMax",
            Self::Volume => "volume",
        }
    }

    pub(crate) fn from_str(s: &str) -> Option<Self> {
        match s {
            "audiolab" | "audio" => Some(Self::AudioLab),
            "playback" => Some(Self::Playback),
            "nowplaying" | "lyrics" => Some(Self::NowPlaying),
            "behavior" | "behaviour" => Some(Self::Behavior),
            "appearance" | "customisation" => Some(Self::Appearance),
            "storage" => Some(Self::Storage),
            "devices" | "link" => Some(Self::Devices),
            "integrations" | "discord" | "scrobble" | "lastfm" => Some(Self::Integrations),
            "modules" | "module" => Some(Self::Modules),
            "profiles" | "profile" => Some(Self::Profiles),
            "local" => Some(Self::Local),
            "advanced" => Some(Self::Advanced),
            "experimental" | "exp" | "labs" => Some(Self::Experimental),
            "notifications" | "notificaciones" => Some(Self::Notifications),
            "volume" | "volumen" => Some(Self::Volume),
            _ => None,
        }
    }
}

pub(crate) struct SearchEntry {
    pub title: &'static str,
    pub keywords: &'static str,
    pub cat: Category,
    pub sub: Option<&'static str>,
}

pub(crate) const SEARCH_INDEX: &[SearchEntry] = &[
    SearchEntry { title: "Ecualizador", keywords: "eq bands presets preamp", cat: Category::AudioLab, sub: Some("eq") },
    SearchEntry { title: "Calidad de audio", keywords: "bitrate auto high low stream", cat: Category::AudioLab, sub: Some("quality") },
    SearchEntry { title: "Control de volumen en vertical", keywords: "volumen vertical horizontal mini reproductor barra volume", cat: Category::Playback, sub: None },
    SearchEntry { title: "Igualar volumen entre canciones", keywords: "normalize loudness volume", cat: Category::Playback, sub: None },
    SearchEntry { title: "Pausar al silenciar", keywords: "mute pause", cat: Category::Playback, sub: None },
    SearchEntry { title: "Recordar el último estado", keywords: "remember queue restart", cat: Category::Playback, sub: None },
    SearchEntry { title: "Mantener aleatorio", keywords: "persistent shuffle", cat: Category::Playback, sub: None },
    SearchEntry { title: "Saltar silencios", keywords: "trim quiet", cat: Category::Playback, sub: None },
    SearchEntry { title: "Reproducción automática", keywords: "endless radio infinite continue", cat: Category::Playback, sub: None },
    SearchEntry { title: "Fundido entre canciones", keywords: "transition gapless fade blend mix", cat: Category::Playback, sub: None },
    SearchEntry { title: "Fuente de la letra", keywords: "provider auto apple musixmatch lrclib", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Discord", keywords: "rich presence status rpc", cat: Category::Integrations, sub: Some("discord") },
    SearchEntry { title: "Last.fm", keywords: "scrobble lastfm audioscrobbler", cat: Category::Integrations, sub: Some("lastfm") },
    SearchEntry { title: "Tamaño de la letra", keywords: "scale size font", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Romanizar letras", keywords: "romaji korean hangul pinyin", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Portadas animadas de Apple Music", keywords: "animated covers apple music tidal motion canvas moving background mirror", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Portadas animadas en alta calidad", keywords: "sharpest best quality hd animated covers motion canvas", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Video de YouTube de fondo", keywords: "youtube video music video cover mv", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Desenfoque por distancia", keywords: "lyrics blur", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Brillo en alta calidad", keywords: "glow bloom lyrics", cat: Category::NowPlaying, sub: None },
    SearchEntry { title: "Control de volumen propio", keywords: "volumen windows panel ola teclas interruptor volume", cat: Category::Volume, sub: None },
    SearchEntry { title: "Desenfoque del panel de volumen", keywords: "blur volumen panel nivel caratula fondo", cat: Category::Volume, sub: None },
    SearchEntry { title: "Cambiar la barrita del volumen", keywords: "barra barrita volumen papel balon futbol gato arcoiris rueda asfalto", cat: Category::Volume, sub: None },
    SearchEntry { title: "Posición de la letra del escritorio", keywords: "lyrics letras izquierda derecha centro lado alinear", cat: Category::Lyrics, sub: None },
    SearchEntry { title: "Pausar letra del escritorio", keywords: "lyrics letras pausa widget detener", cat: Category::Lyrics, sub: None },
    SearchEntry { title: "Letra en el escritorio", keywords: "lyrics letras escritorio desktop fijar tamano", cat: Category::Lyrics, sub: None },
    SearchEntry { title: "Color del neón", keywords: "neon lyrics letras color cancion varios cian", cat: Category::Lyrics, sub: None },
    SearchEntry { title: "Overlay de letras", keywords: "overlay lyrics escritorio flotante transparencia posicion bloquear", cat: Category::Overlay, sub: None },
    SearchEntry { title: "Overlay solo en el escritorio", keywords: "overlay lyrics escritorio ventanas tapan encima de todo", cat: Category::Overlay, sub: None },
    SearchEntry { title: "Tamaño de las letras del overlay", keywords: "overlay lyrics tamano letra texto grande pequeno", cat: Category::Overlay, sub: None },
    SearchEntry { title: "Ahorro de datos", keywords: "bandwidth low", cat: Category::Behavior, sub: None },
    SearchEntry { title: "Ahorro en segundo plano", keywords: "background ram memory battery sleep light low power", cat: Category::Behavior, sub: None },
    SearchEntry { title: "Mascota", keywords: "mascota pet gif personaje escritorio flotante bloquear", cat: Category::Behavior, sub: None },
    SearchEntry { title: "Ocultar canciones explícitas", keywords: "explicit filter home", cat: Category::Behavior, sub: None },
    #[cfg(target_os = "linux")]
    SearchEntry { title: "Seguir sonando en la bandeja al cerrar", keywords: "tray close background minimize indicator", cat: Category::Behavior, sub: None },
    #[cfg(target_os = "linux")]
    SearchEntry { title: "Show playback buttons in top bar", keywords: "tray panel gnome top bar pill buttons controls", cat: Category::Behavior, sub: None },
    SearchEntry { title: "Notificaciones de la canción", keywords: "notificacion aviso panel centro de actividades cancion", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Ventanita al cambiar de canción", keywords: "popup aviso minimizada notificacion", cat: Category::Notifications, sub: None },
    SearchEntry { title: "No mostrar con No molestar", keywords: "no molestar asistente de concentracion focus assist silencio ventanita", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Notificaciones en pantalla completa", keywords: "fullscreen juego video ventanita encima", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Efecto de ola", keywords: "ola onda wave barra progreso mini reproductor ventanita", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Bordes redondeados", keywords: "esquinas redondas ventanita windows 10 rounded", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Animación de la notificación", keywords: "animacion libro deslizar espiral temblor particulas thanos ventanita", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Modo simple de notificaciones", keywords: "simple compacto caratula pequeña botones iconos", cat: Category::Notifications, sub: None },
    SearchEntry { title: "Tema", keywords: "theme skin miku hatsune original mochy bailarina dancer chibi", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Avance automático del carrusel de Inicio", keywords: "hero carousel", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Fondo ambiental animado", keywords: "background colors", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Desenfoque", keywords: "glass frosted", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Calidad del desenfoque", keywords: "blur ultra low high gpu smooth blocky", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Animaciones", keywords: "motion springs", cat: Category::Appearance, sub: None },
    SearchEntry { title: "Almacenamiento y copias", keywords: "cache export import json", cat: Category::Storage, sub: None },
    SearchEntry { title: "Dispositivos", keywords: "phone pair remote sync", cat: Category::Devices, sub: None },
    SearchEntry { title: "Carpetas de música local", keywords: "flac mp3 m4a local", cat: Category::Local, sub: None },
    SearchEntry { title: "Usar mi orden de fuentes", keywords: "lyrics provider order priority custom sort override", cat: Category::Advanced, sub: None },
];

#[derive(Clone, Copy)]
pub(crate) struct EqPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub gains: [f32; 6],
}

// the default 6 band equalizer layout
pub(crate) const EQ_FREQS: [f32; 6] = [60.0, 230.0, 910.0, 3600.0, 7500.0, 14000.0];
pub(crate) const EQ_LABELS: [&str; 6] = ["60", "230", "910", "3.6k", "7.5k", "14k"];
pub(crate) const EQ_TYPES: [&str; 6] = ["LSC", "PK", "PK", "PK", "PK", "HSC"];

pub(crate) const EQ_PRESETS: &[EqPreset] = &[
    EqPreset { id: "flat", name: "Plano", gains: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
    EqPreset { id: "bass", name: "Bajos potentes", gains: [5.5, 3.0, 0.0, -0.5, 0.5, 1.0] },
    EqPreset { id: "vocal", name: "Vocal", gains: [-1.5, 0.5, 3.5, 4.0, 1.5, -0.5] },
    EqPreset { id: "warm", name: "Cálido", gains: [3.0, 2.5, 0.5, -1.5, -2.0, -2.5] },
    EqPreset { id: "bright", name: "Brillante", gains: [-1.0, 0.0, 1.0, 2.5, 4.0, 4.5] },
    EqPreset { id: "vshape", name: "En V", gains: [4.5, 1.5, -2.5, -1.0, 2.5, 4.5] },
    EqPreset { id: "late", name: "Nocturno", gains: [-3.5, 1.0, 2.0, 1.5, -1.0, -3.0] },
];

pub(crate) fn pref_bool(settings: &AppSettings, path: &[&str], default: bool) -> bool {
    dig(&settings.prefs, path).and_then(Value::as_bool).unwrap_or(default)
}

pub(crate) fn pref_f32(settings: &AppSettings, path: &[&str], default: f32) -> f32 {
    dig(&settings.prefs, path).and_then(Value::as_f64).map(|v| v as f32).unwrap_or(default)
}

pub(crate) fn pref_str<'a>(settings: &'a AppSettings, path: &[&str], default: &'a str) -> &'a str {
    dig(&settings.prefs, path).and_then(Value::as_str).unwrap_or(default)
}

pub(crate) fn set_pref(settings: &mut AppSettings, path: &[&str], val: Value) {
    if !settings.prefs.is_object() {
        settings.prefs = json!({});
    }
    let mut cur = &mut settings.prefs;
    for &key in &path[..path.len().saturating_sub(1)] {
        if !cur.get(key).is_some_and(Value::is_object) {
            cur[key] = json!({});
        }
        cur = &mut cur[key];
    }
    if let Some(&last) = path.last() {
        cur[last] = val;
    }
}

fn dig<'a>(root: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut cur = root;
    for &key in path {
        cur = cur.get(key)?;
    }
    Some(cur)
}

// reads the 6-band EQ gains from settings.prefs.audioLab.eq.nodes (falling back to flat)
pub(crate) fn eq_gains(settings: &AppSettings) -> [f32; 6] {
    let mut gains = [0.0f32; 6];
    if let Some(arr) = dig(&settings.prefs, &["audioLab", "eq", "nodes"]).and_then(Value::as_array) {
        for (i, slot) in gains.iter_mut().enumerate() {
            if let Some(g) = arr.get(i).and_then(|n| n.get("gain")).and_then(Value::as_f64) {
                *slot = (g as f32).clamp(-12.0, 12.0);
            }
        }
    }
    gains
}

pub(crate) fn set_eq_gains(settings: &mut AppSettings, gains: [f32; 6], preset_id: &str) {
    let nodes: Vec<Value> = (0..6)
        .map(|i| {
            json!({
                "id": format!("b{i}"),
                "type": EQ_TYPES[i],
                "freq": EQ_FREQS[i],
                "gain": (gains[i] * 10.0).round() / 10.0,
                "q": if i == 0 || i == 5 { 0.71 } else { 1.41 },
                "enabled": true,
            })
        })
        .collect();
    set_pref(settings, &["audioLab", "eq", "nodes"], Value::Array(nodes));
    set_pref(settings, &["audioLab", "eq", "presetId"], Value::String(preset_id.to_string()));
}

// builds the live biquad EqSettings sent straight to the audio player
pub(crate) fn build_eq_settings(settings: &AppSettings) -> EqSettings {
    let enabled = pref_bool(settings, &["audioLab", "eq", "enabled"], false);
    let auto_preamp = pref_bool(settings, &["audioLab", "eq", "autoPreamp"], true);
    let user_preamp = pref_f32(settings, &["audioLab", "eq", "preamp"], 0.0).clamp(-12.0, 12.0);
    let gains = eq_gains(settings);
    let bands: Vec<Band> = (0..6)
        .map(|i| Band {
            kind: BandKind::parse(EQ_TYPES[i]),
            freq: EQ_FREQS[i],
            gain_db: gains[i],
            q: if i == 0 || i == 5 { 0.71 } else { 1.41 },
            enabled: true,
        })
        .collect();
    let mut eq = EqSettings { enabled, preamp_db: user_preamp, bands };
    if auto_preamp {
        // drop headroom by peak boost across audible frequencies so loud boosts never clip
        let mut max_boost = 0.0f32;
        for step in 0..32 {
            let f = 20.0 * (1000.0f32).powf(step as f32 / 31.0);
            let db = crate::audio::eq::curve_db(&EqSettings { preamp_db: 0.0, ..eq.clone() }, f, 48_000.0);
            max_boost = max_boost.max(db);
        }
        eq.preamp_db = (user_preamp - max_boost).clamp(-18.0, 12.0);
    }
    eq
}

// convenience getters for settings read every frame by Shell / Lyrics / Home
pub(crate) fn blur_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["appearance", "blur"], true)
}

pub(crate) fn element_blur_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["appearance", "elementBlur"], true)
}

// ultra low stays the default since it's what the intel macs can afford every frame
pub(crate) fn blur_quality(s: &AppSettings) -> BlurQuality {
    match pref_str(s, &["appearance", "blurQuality"], "ultraLow") {
        "high" => BlurQuality::High,
        "low" => BlurQuality::Low,
        _ => BlurQuality::UltraLow,
    }
}

pub(crate) fn animations_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["appearance", "animations"], true)
}

pub(crate) fn high_bloom_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "lyricsHighBloom"], s.lyrics_glow)
}

pub(crate) fn romanize_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "romanizeLyrics"], true)
}

// covers move unless they're switched off or data saver is on, the way the phone keeps them still to save data
pub(crate) fn animated_covers_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "animatedCovers"], true) && !pref_bool(s, &["behavior", "dataSaver"], false)
}

// sharpest animated cover quality is on by default unless turned off or data saver is active
pub(crate) fn canvas_high_quality(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "canvasBestQuality"], true) && !pref_bool(s, &["behavior", "dataSaver"], false)
}

// youtube music video playback in the player cover, toggled from the player sheet or settings
pub(crate) fn yt_video_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "ytVideoBackground"], false) && !pref_bool(s, &["behavior", "dataSaver"], false)
}

pub(crate) fn onboarding_completed(s: &AppSettings) -> bool {
    pref_bool(s, &["onboarding", "completed"], false)
}

pub(crate) fn profile_name(s: &AppSettings) -> String {
    let saved = pref_str(s, &["profile", "name"], "").trim();
    if !saved.is_empty() {
        return saved.to_string();
    }
    whoami::realname()
        .ok()
        .and_then(|n| n.split_whitespace().next().map(str::to_string))
        .unwrap_or_default()
}

pub(crate) fn profile_avatar_path(s: &AppSettings) -> Option<String> {
    let p = pref_str(s, &["profile", "avatarPath"], "").trim();
    if p.is_empty() { None } else { Some(p.to_string()) }
}

pub(crate) fn high_quality_stream(s: &AppSettings) -> bool {
    if pref_bool(s, &["behavior", "dataSaver"], false) {
        return false;
    }
    s.audio_quality != "low" && s.high_quality_audio
}

pub(crate) fn autoplay_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["playback", "autoplay"], true)
}

// 0 means songs join with no gap and no fade
pub(crate) fn crossfade_secs(s: &AppSettings) -> f32 {
    if pref_str(s, &["playback", "transition"], "gapless") != "crossfade" {
        return 0.0;
    }
    pref_f32(s, &["playback", "crossfadeSecs"], 6.0).clamp(1.0, 12.0)
}

// the canvas also moves behind the player as its background, not only in the cover's square
pub(crate) fn canvas_background_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["nowPlaying", "canvasBackground"], true)
}

#[cfg(target_os = "linux")]
pub(crate) fn close_to_tray_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["behavior", "closeToTray"], true)
}

#[cfg(target_os = "linux")]
pub(crate) fn top_bar_controls_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["behavior", "topBarControls"], false)
}

pub(crate) fn auto_update_check(s: &AppSettings) -> bool {
    pref_bool(s, &["updates", "autoCheck"], true)
}

// frees gpu and memory while the window sits hidden or unfocused in the background
pub(crate) fn background_restriction_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["behavior", "backgroundRestriction"], true)
}

// SwiftTube: la notificación con la canción que suena, que se actualiza en el panel con cada canción nueva
pub(crate) fn notifications_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "enabled"], true)
}

// la ventanita también encima de videos, juegos y apps a pantalla completa
pub(crate) fn notifications_fullscreen_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "fullscreen"], false)
}

// no mostrar la ventanita con "No molestar" o el "Asistente de concentración" de windows, ni a pantalla completa
pub(crate) fn notifications_respect_dnd(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "respectDnd"], true)
}

// además, una ventanita al cambiar de canción mientras la app no se ve
pub(crate) fn notifications_popup_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "popup"], true)
}

// modo simple: carátula pequeña junto al texto y botones con icono, en vez de la carátula grande y botones de texto
pub(crate) fn notifications_simple_mode(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "simple"], false)
}

// cambiar la animación de la notificación; apagado queda la de siempre
pub(crate) fn notifications_animation_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "animation"], false)
}

// cuál: "libro", "deslizar", "espiral" o "temblor"
pub(crate) fn notifications_animation_style(s: &AppSettings) -> &str {
    pref_str(s, &["notifications", "animationStyle"], "libro")
}

// el volumen del mini reproductor de pie en vez de acostado
pub(crate) fn volume_vertical(s: &AppSettings) -> bool {
    pref_bool(s, &["playback", "volumeVertical"], false)
}

// la ventanita con las esquinas redondeadas
pub(crate) fn rounded_popup_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "rounded"], false)
}

// la barra de tiempo con efecto de ola, en el mini reproductor y en la ventanita
pub(crate) fn wave_bar_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["notifications", "wave"], true)
}

// la letra suelta en el escritorio, y si está fijada
pub(crate) fn desktop_lyrics_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["desktopLyrics", "enabled"], false)
}

pub(crate) fn desktop_lyrics_locked(s: &AppSettings) -> bool {
    pref_bool(s, &["desktopLyrics", "locked"], false)
}

// la letra del escritorio se detiene mientras el escritorio no está enfocado
pub(crate) fn desktop_lyrics_pause_unfocused(s: &AppSettings) -> bool {
    pref_bool(s, &["desktopLyrics", "pauseUnfocused"], true)
}

// a qué lado va la letra del escritorio: 0 izquierda, 1 centro, 2 derecha
pub(crate) fn desktop_lyrics_side(s: &AppSettings) -> u8 {
    match pref_str(s, &["desktopLyrics", "side"], "center") {
        "left" => 0,
        "right" => 2,
        _ => 1,
    }
}

// el panel de volumen propio en vez del de windows
pub(crate) fn volume_panel_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["behavior", "volumePanel"], true)
}

// el desenfoque del fondo del panel de volumen y su nivel, de 5 a 100
pub(crate) fn volume_blur_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["behavior", "volumeBlur"], true)
}

pub(crate) fn volume_blur_level(s: &AppSettings) -> f32 {
    pref_f32(s, &["behavior", "volumeBlurLevel"], 50.0).clamp(5.0, 100.0)
}

// la barrita especial del panel de volumen; apagado queda la de la ola
pub(crate) fn volume_custom_bar(s: &AppSettings) -> bool {
    pref_bool(s, &["volume", "customBar"], false)
}

pub(crate) fn volume_bar_style(s: &AppSettings) -> String {
    pref_str(s, &["volume", "barStyle"], "papel").to_string()
}

// el overlay de letras en el escritorio
pub(crate) fn overlay_enabled(s: &AppSettings) -> bool {
    pref_bool(s, &["overlay", "enabled"], false)
}

pub(crate) fn overlay_locked(s: &AppSettings) -> bool {
    pref_bool(s, &["overlay", "locked"], false)
}

// cuánto se ve a través del fondo y de las letras, en %
pub(crate) fn overlay_transparency(s: &AppSettings) -> f32 {
    pref_f32(s, &["overlay", "transparency"], 15.0).clamp(0.0, 100.0)
}

pub(crate) fn overlay_text_transparency(s: &AppSettings) -> f32 {
    pref_f32(s, &["overlay", "textTransparency"], 0.0).clamp(0.0, 80.0)
}

// solo en el escritorio: las ventanas tapan el overlay
pub(crate) fn overlay_desktop_only(s: &AppSettings) -> bool {
    pref_bool(s, &["overlay", "desktopOnly"], false)
}

// el tamaño de la letra que se canta en el overlay, en % del normal
pub(crate) fn overlay_text_size(s: &AppSettings) -> f32 {
    pref_f32(s, &["overlay", "textSize"], 100.0).clamp(70.0, 160.0)
}

pub(crate) fn search_matches(query: &str) -> Vec<&'static SearchEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    SEARCH_INDEX
        .iter()
        .filter(|e| e.title.to_lowercase().contains(&q) || e.keywords.to_lowercase().contains(&q) || e.cat.label().to_lowercase().contains(&q))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_settings_across_categories() {
        assert!(search_matches("equalizer").iter().any(|e| e.cat == Category::AudioLab));
        assert!(search_matches("phone").iter().any(|e| e.cat == Category::Devices));
        assert!(search_matches("bloom").iter().any(|e| e.cat == Category::NowPlaying));
        assert!(search_matches("onboarding").iter().any(|e| e.cat == Category::Experimental));
        assert!(search_matches("descriptions").is_empty());
    }

    #[test]
    fn eq_auto_preamp_prevents_clipping() {
        let mut s = AppSettings::default();
        set_pref(&mut s, &["audioLab", "eq", "enabled"], json!(true));
        set_pref(&mut s, &["audioLab", "eq", "autoPreamp"], json!(true));
        set_eq_gains(&mut s, [6.0, 0.0, 0.0, 0.0, 0.0, 0.0], "custom");
        let built = build_eq_settings(&s);
        assert!(built.enabled);
        assert!(built.preamp_db <= -5.5, "expected negative preamp headroom, got {}", built.preamp_db);
    }
}
