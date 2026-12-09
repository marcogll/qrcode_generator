//! Ventana principal de QR Style. Toda la interfaz está en español y el SVG
//! generado por `qrstyle-core` es la única fuente de verdad: la vista previa,
//! la verificación y los PNG salen exactamente de ese documento.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    actions, div, img, prelude::*, px, rgb, ClickEvent, ClipboardItem, Div, Entity, ExternalPaths,
    FontWeight, Hsla, Image, ImageFormat, ObjectFit, Render, SharedString, Subscription, Window,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState},
    h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    slider::{Slider, SliderState},
    switch::Switch,
    tag::Tag,
    theme::{Theme, ThemeMode},
    v_flex, ActiveTheme, Colorize, Icon, Sizable,
};
use qrstyle_core::{
    content::Content,
    preset::{self, HistoryEntry, Preset},
    preview,
    style::{
        BodyShape, ClearShape, EccLevel, EyeFrame, EyePupil, Gradient, GradientKind, Logo,
        LogoClip, Style,
    },
    GeneratedQr, Verification, WarningSeverity,
};

// ---------------------------------------------------------------------------
// Acciones (atajos de teclado)
// ---------------------------------------------------------------------------

actions!(qrstyle, [ExportSvg, ExportPng, CopySvg, Quit]);

/// Rutas de los iconos incrustados en el binario (ver `main.rs`).
pub mod icons {
    pub const EXPORT_SVG: &str = "qrstyle/icons/download.svg";
    pub const EXPORT_PNG: &str = "qrstyle/icons/image-down.svg";
    pub const COPY: &str = "qrstyle/icons/copy.svg";
    pub const FOLDER_OPEN: &str = "qrstyle/icons/folder-open.svg";
    pub const TRASH: &str = "qrstyle/icons/trash.svg";
    pub const SAVE: &str = "qrstyle/icons/save.svg";
    pub const SUN: &str = "qrstyle/icons/sun.svg";
    pub const MOON: &str = "qrstyle/icons/moon.svg";
}

fn icon(path: &'static str) -> Icon {
    Icon::default().path(path)
}

// ---------------------------------------------------------------------------
// Tipos de contenido
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ContentKind {
    Url,
    Text,
    Vcard,
    Wifi,
    Email,
    Phone,
    Sms,
    Whatsapp,
    Geo,
    Event,
}

#[derive(Clone, Copy)]
struct FieldDef {
    key: &'static str,
    label: &'static str,
    hint: &'static str,
    multiline: bool,
}

const fn field(
    key: &'static str,
    label: &'static str,
    hint: &'static str,
    multiline: bool,
) -> FieldDef {
    FieldDef {
        key,
        label,
        hint,
        multiline,
    }
}

const URL_FIELDS: &[FieldDef] = &[field("url", "URL", "https://ejemplo.com", false)];
const TEXT_FIELDS: &[FieldDef] = &[field(
    "text",
    "Texto",
    "Escribe el texto que quieres codificar",
    true,
)];
const VCARD_FIELDS: &[FieldDef] = &[
    field("first_name", "Nombre", "Ana", false),
    field("last_name", "Apellidos", "García", false),
    field("company", "Empresa", "Estudio Creativo", false),
    field("job_title", "Puesto", "Diseñadora", false),
    field("mobile", "Móvil", "+52 55 1234 5678", false),
    field(
        "work_phone",
        "Teléfono de trabajo",
        "+52 55 8765 4321",
        false,
    ),
    field("email", "Correo", "ana@ejemplo.com", false),
    field("website", "Sitio web", "https://ejemplo.com", false),
    field("street", "Calle", "Av. Reforma 123", false),
    field("city", "Ciudad", "Ciudad de México", false),
    field("state", "Estado", "CDMX", false),
    field("postal_code", "Código postal", "06600", false),
    field("country", "País", "México", false),
    field("note", "Nota", "Información adicional", true),
];
const WIFI_FIELDS: &[FieldDef] = &[
    field("ssid", "Nombre de la red (SSID)", "Mi red", false),
    field("password", "Contraseña", "••••••••", false),
];
const EMAIL_FIELDS: &[FieldDef] = &[
    field("to", "Destinatario", "hola@ejemplo.com", false),
    field("subject", "Asunto", "Hola desde QR Style", false),
    field("body", "Mensaje", "Escribe el mensaje", true),
];
const PHONE_FIELDS: &[FieldDef] = &[field("number", "Número", "+52 55 1234 5678", false)];
const SMS_FIELDS: &[FieldDef] = &[
    field("number", "Número", "+52 55 1234 5678", false),
    field("message", "Mensaje", "Hola, te escribo desde un QR", false),
];
const WHATSAPP_FIELDS: &[FieldDef] = &[
    field(
        "number",
        "Número con código de país",
        "5215512345678",
        false,
    ),
    field("message", "Mensaje", "Hola, vi tu QR", false),
];
const GEO_FIELDS: &[FieldDef] = &[
    field("lat", "Latitud", "19.4326", false),
    field("lon", "Longitud", "-99.1332", false),
];
const EVENT_FIELDS: &[FieldDef] = &[
    field("title", "Título", "Lanzamiento de producto", false),
    field("start", "Inicio", "2026-12-07T18:00:00", false),
    field("end", "Fin", "2026-12-07T20:00:00", false),
    field("location", "Lugar", "Foro Sol, CDMX", false),
    field("description", "Descripción", "Detalles del evento", true),
];

impl ContentKind {
    const ALL: [ContentKind; 10] = [
        ContentKind::Url,
        ContentKind::Text,
        ContentKind::Vcard,
        ContentKind::Wifi,
        ContentKind::Email,
        ContentKind::Phone,
        ContentKind::Sms,
        ContentKind::Whatsapp,
        ContentKind::Geo,
        ContentKind::Event,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Url => "url",
            Self::Text => "text",
            Self::Vcard => "vcard",
            Self::Wifi => "wifi",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::Sms => "sms",
            Self::Whatsapp => "whatsapp",
            Self::Geo => "location",
            Self::Event => "event",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Url => "URL",
            Self::Text => "Texto",
            Self::Vcard => "Contacto",
            Self::Wifi => "WiFi",
            Self::Email => "Correo",
            Self::Phone => "Teléfono",
            Self::Sms => "SMS",
            Self::Whatsapp => "WhatsApp",
            Self::Geo => "Ubicación",
            Self::Event => "Evento",
        }
    }

    fn fields(self) -> &'static [FieldDef] {
        match self {
            Self::Url => URL_FIELDS,
            Self::Text => TEXT_FIELDS,
            Self::Vcard => VCARD_FIELDS,
            Self::Wifi => WIFI_FIELDS,
            Self::Email => EMAIL_FIELDS,
            Self::Phone => PHONE_FIELDS,
            Self::Sms => SMS_FIELDS,
            Self::Whatsapp => WHATSAPP_FIELDS,
            Self::Geo => GEO_FIELDS,
            Self::Event => EVENT_FIELDS,
        }
    }

    fn from_id(id: &str) -> Self {
        match id {
            "text" => Self::Text,
            "vcard" => Self::Vcard,
            "wifi" => Self::Wifi,
            "email" => Self::Email,
            "phone" => Self::Phone,
            "sms" => Self::Sms,
            "whatsapp" => Self::Whatsapp,
            "location" | "geo" => Self::Geo,
            "event" => Self::Event,
            _ => Self::Url,
        }
    }
}

// ---------------------------------------------------------------------------
// Colores editables
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum ColorRole {
    Body,
    Frame,
    Pupil,
    Background,
    LogoBackground,
    Gradient1,
    Gradient2,
}

impl ColorRole {
    const ALL: [ColorRole; 7] = [
        ColorRole::Body,
        ColorRole::Frame,
        ColorRole::Pupil,
        ColorRole::Background,
        ColorRole::LogoBackground,
        ColorRole::Gradient1,
        ColorRole::Gradient2,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Body => "Cuerpo",
            Self::Frame => "Marco de ojos",
            Self::Pupil => "Pupila",
            Self::Background => "Fondo",
            Self::LogoBackground => "Fondo del logo",
            Self::Gradient1 => "Degradado · desde",
            Self::Gradient2 => "Degradado · hasta",
        }
    }
}

struct ColorField {
    picker: Entity<ColorPickerState>,
    hex: Entity<InputState>,
}

fn color_for(style: &Style, role: ColorRole) -> String {
    match role {
        ColorRole::Body => style.body_color.clone(),
        ColorRole::Frame => style.effective_frame_color().to_string(),
        ColorRole::Pupil => style.effective_pupil_color().to_string(),
        ColorRole::Background => style.bg_color.clone(),
        ColorRole::LogoBackground => style
            .logo
            .as_ref()
            .map(|logo| logo.bg_color.clone())
            .unwrap_or_else(|| "#FFFFFF".into()),
        ColorRole::Gradient1 => style
            .gradient
            .as_ref()
            .map(|gradient| gradient.color1.clone())
            .unwrap_or_else(|| Gradient::default().color1),
        ColorRole::Gradient2 => style
            .gradient
            .as_ref()
            .map(|gradient| gradient.color2.clone())
            .unwrap_or_else(|| Gradient::default().color2),
    }
}

// ---------------------------------------------------------------------------
// Estado de la aplicación
// ---------------------------------------------------------------------------

/// Miniaturas vectoriales de las opciones de estilo. Se regeneran junto con
/// la vista previa para reflejar los colores y combinaciones actuales.
#[derive(Default)]
struct Thumbnails {
    shapes: Vec<(BodyShape, Arc<Image>)>,
    frames: Vec<(EyeFrame, Arc<Image>)>,
    pupils: Vec<(EyePupil, Arc<Image>)>,
    gradients: Vec<(GradientKind, Arc<Image>)>,
    clears: Vec<(ClearShape, Arc<Image>)>,
    clips: Vec<(LogoClip, Arc<Image>)>,
}

fn thumbnail(svg: String) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
}

fn thumbnail_for<K: Copy + PartialEq>(list: &[(K, Arc<Image>)], key: K) -> Option<Arc<Image>> {
    list.iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, image)| image.clone())
}

impl Thumbnails {
    fn build(style: &Style) -> Self {
        let body = style.body_color.clone();
        let frame = style.effective_frame_color().to_string();
        let pupil = style.effective_pupil_color().to_string();

        let shapes = BodyShape::ALL
            .into_iter()
            .map(|shape| {
                (
                    shape,
                    thumbnail(preview::body_svg(shape, style.dot_scale, &body)),
                )
            })
            .collect();
        let frames = EyeFrame::ALL
            .into_iter()
            .map(|shape| {
                (
                    shape,
                    thumbnail(preview::eye_svg(shape, style.eye_pupil, &frame, &pupil)),
                )
            })
            .collect();
        let pupils = EyePupil::ALL
            .into_iter()
            .map(|shape| {
                (
                    shape,
                    thumbnail(preview::eye_svg(style.eye_frame, shape, &frame, &pupil)),
                )
            })
            .collect();

        // Sin degradado activo, la miniatura parte del color del cuerpo para
        // que el ejemplo se parezca a lo que se verá al activarlo.
        let base_gradient = style.gradient.clone().unwrap_or_else(|| Gradient {
            color1: body.clone(),
            ..Default::default()
        });
        let gradients = GradientKind::ALL
            .into_iter()
            .map(|kind| {
                let mut gradient = base_gradient.clone();
                gradient.kind = kind;
                (
                    kind,
                    thumbnail(preview::gradient_body_svg(
                        style.shape,
                        style.dot_scale,
                        &gradient,
                    )),
                )
            })
            .collect();

        let logo = style
            .logo
            .as_ref()
            .filter(|logo| !logo.data.trim().is_empty());
        let clear = logo.map(|logo| logo.clear_shape).unwrap_or_default();
        let clip = logo.map(|logo| logo.clip).unwrap_or_default();
        let (clears, clips) = if logo.is_some() {
            (
                ClearShape::ALL
                    .into_iter()
                    .map(|shape| (shape, thumbnail(preview::logo_svg(shape, clip, &body))))
                    .collect(),
                LogoClip::ALL
                    .into_iter()
                    .map(|kind| (kind, thumbnail(preview::logo_svg(clear, kind, &body))))
                    .collect(),
            )
        } else {
            (Vec::new(), Vec::new())
        };

        Self {
            shapes,
            frames,
            pupils,
            gradients,
            clears,
            clips,
        }
    }

    fn shape(&self, key: BodyShape) -> Option<Arc<Image>> {
        thumbnail_for(&self.shapes, key)
    }

    fn frame(&self, key: EyeFrame) -> Option<Arc<Image>> {
        thumbnail_for(&self.frames, key)
    }

    fn pupil(&self, key: EyePupil) -> Option<Arc<Image>> {
        thumbnail_for(&self.pupils, key)
    }

    fn gradient(&self, key: GradientKind) -> Option<Arc<Image>> {
        thumbnail_for(&self.gradients, key)
    }

    fn clear(&self, key: ClearShape) -> Option<Arc<Image>> {
        thumbnail_for(&self.clears, key)
    }

    fn clip(&self, key: LogoClip) -> Option<Arc<Image>> {
        thumbnail_for(&self.clips, key)
    }
}

pub struct QrApp {
    kind: ContentKind,
    inputs: HashMap<&'static str, Entity<InputState>>,
    wifi_security: String,
    wifi_hidden: bool,

    style: Style,
    colors: HashMap<ColorRole, ColorField>,
    invalid_colors: HashSet<ColorRole>,
    dot_scale: Entity<SliderState>,
    quiet_zone: Entity<SliderState>,
    logo_size: Entity<SliderState>,
    logo_margin: Entity<SliderState>,
    gradient_angle: Entity<SliderState>,
    syncing_style: bool,
    logo_name: Option<String>,

    png_size: u32,
    custom_size: Entity<InputState>,

    generated: Option<GeneratedQr>,
    preview_image: Option<Arc<Image>>,
    thumbnails: Thumbnails,
    verification: Option<Verification>,
    error: Option<String>,
    generation: u64,

    presets: Vec<Preset>,
    history: Vec<HistoryEntry>,
    preset_name: Entity<InputState>,
    preset_status: Option<String>,
    status: Option<String>,

    _subscriptions: Vec<Subscription>,
}

impl QrApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let style = Style::default();

        // Campos de contenido: se crean una sola vez y se reutilizan entre
        // tipos de contenido que comparten nombre de campo.
        let mut inputs: HashMap<&'static str, Entity<InputState>> = HashMap::new();
        for kind in ContentKind::ALL {
            for def in kind.fields() {
                if inputs.contains_key(def.key) {
                    continue;
                }
                let input = cx.new(|cx| {
                    let state = InputState::new(window, cx)
                        .placeholder(def.hint)
                        .multi_line(def.multiline);
                    if def.multiline {
                        state.rows(3)
                    } else {
                        state
                    }
                });
                inputs.insert(def.key, input);
            }
        }

        // Selectores de color.
        let mut colors: HashMap<ColorRole, ColorField> = HashMap::new();
        for role in ColorRole::ALL {
            let hex = color_for(&style, role);
            let color = Hsla::parse_hex(&hex).unwrap_or_else(|_| gpui::black());
            let picker = cx.new(|cx| ColorPickerState::new(window, cx).default_value(color));
            let hex_input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(hex.clone())
                    .placeholder("#RRGGBB")
            });
            colors.insert(
                role,
                ColorField {
                    picker,
                    hex: hex_input,
                },
            );
        }

        // Deslizadores.
        let dot_scale = cx.new(|_| {
            SliderState::new()
                .min(0.6)
                .max(1.0)
                .step(0.01)
                .default_value(style.dot_scale)
        });
        let quiet_zone = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(6.0)
                .step(1.0)
                .default_value(style.quiet_zone as f32)
        });
        let initial_logo = style.logo.clone().unwrap_or_default();
        let logo_size = cx.new(|_| {
            SliderState::new()
                .min(10.0)
                .max(30.0)
                .step(0.5)
                .default_value(initial_logo.size_pct)
        });
        let logo_margin = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(3.0)
                .step(1.0)
                .default_value(initial_logo.clear_margin as f32)
        });
        let gradient_angle = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(360.0)
                .step(1.0)
                .default_value(Gradient::default().angle)
        });

        let custom_size = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1024")
                .placeholder("512–4096")
        });
        let preset_name = cx.new(|cx| InputState::new(window, cx).placeholder("Nombre del preset"));

        let mut subscriptions: Vec<Subscription> = Vec::new();

        // Sincronización picker -> hex y hex -> picker.
        for (role, field) in &colors {
            let role = *role;
            subscriptions.push(cx.subscribe_in(
                &field.picker,
                window,
                move |this, _, event: &ColorPickerEvent, window, cx| {
                    if this.syncing_style {
                        return;
                    }
                    if let ColorPickerEvent::Change(Some(color)) = event {
                        let hex = color.to_hex();
                        this.apply_color(role, hex.clone());
                        this.set_color_hex(role, &hex, window, cx);
                        if role == ColorRole::Body {
                            this.refresh_fallback_displays(window, cx);
                        }
                        this.schedule_generate(cx);
                    }
                },
            ));
            subscriptions.push(cx.subscribe_in(
                &field.hex,
                window,
                move |this, _, event: &InputEvent, window, cx| {
                    if !matches!(event, InputEvent::Change) || this.syncing_style {
                        return;
                    }
                    let text = this.color_hex_text(role, cx);
                    match Hsla::parse_hex(&text) {
                        Ok(color) => {
                            this.invalid_colors.remove(&role);
                            let hex = color.to_hex();
                            this.apply_color(role, hex);
                            this.set_color_picker(role, color, window, cx);
                            if role == ColorRole::Body {
                                this.refresh_fallback_displays(window, cx);
                            }
                            this.schedule_generate(cx);
                        }
                        Err(_) => {
                            this.invalid_colors.insert(role);
                            cx.notify();
                        }
                    }
                },
            ));
        }

        // Observadores de deslizadores.
        subscriptions.push(cx.observe(&dot_scale, |this, slider, cx| {
            if this.syncing_style {
                return;
            }
            this.style.dot_scale = slider.read(cx).value().end();
            this.schedule_generate(cx);
            cx.notify();
        }));
        subscriptions.push(cx.observe(&quiet_zone, |this, slider, cx| {
            if this.syncing_style {
                return;
            }
            this.style.quiet_zone = slider.read(cx).value().end().round() as u8;
            this.schedule_generate(cx);
            cx.notify();
        }));
        subscriptions.push(cx.observe(&logo_size, |this, slider, cx| {
            if this.syncing_style {
                return;
            }
            let value = slider.read(cx).value().end();
            if let Some(logo) = this.style.logo.as_mut() {
                logo.size_pct = value;
            }
            this.schedule_generate(cx);
            cx.notify();
        }));
        subscriptions.push(cx.observe(&logo_margin, |this, slider, cx| {
            if this.syncing_style {
                return;
            }
            let value = slider.read(cx).value().end().round() as u8;
            if let Some(logo) = this.style.logo.as_mut() {
                logo.clear_margin = value;
            }
            this.schedule_generate(cx);
            cx.notify();
        }));
        subscriptions.push(cx.observe(&gradient_angle, |this, slider, cx| {
            if this.syncing_style {
                return;
            }
            let value = slider.read(cx).value().end();
            if let Some(gradient) = this.style.gradient.as_mut() {
                gradient.angle = value;
            }
            this.schedule_generate(cx);
            cx.notify();
        }));

        // Regenerar con cada cambio de texto.
        for input in inputs.values() {
            subscriptions.push(cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.schedule_generate(cx);
                }
            }));
        }
        subscriptions.push(
            cx.subscribe(&custom_size, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Ok(size) = this.custom_size.read(cx).value().trim().parse::<u32>() {
                        this.png_size = size.clamp(16, 8192);
                        cx.notify();
                    }
                }
            }),
        );

        let presets = preset::list_presets().unwrap_or_default();
        let history = preset::load_history().unwrap_or_default();

        let mut app = Self {
            kind: ContentKind::Url,
            inputs,
            wifi_security: "WPA".into(),
            wifi_hidden: false,
            style,
            colors,
            invalid_colors: HashSet::new(),
            dot_scale,
            quiet_zone,
            logo_size,
            logo_margin,
            gradient_angle,
            syncing_style: false,
            logo_name: None,
            png_size: 1024,
            custom_size,
            generated: None,
            preview_image: None,
            thumbnails: Thumbnails::default(),
            verification: None,
            error: None,
            generation: 0,
            presets,
            history,
            preset_name,
            preset_status: None,
            status: None,
            _subscriptions: subscriptions,
        };
        app.generate_now(cx);
        app
    }

    // -----------------------------------------------------------------------
    // Datos
    // -----------------------------------------------------------------------

    fn input_value(&self, key: &str, cx: &gpui::App) -> String {
        self.inputs
            .get(key)
            .map(|input| input.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn set_input(&self, key: &str, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.inputs.get(key) {
            input.update(cx, |input, cx| {
                input.set_value(value.to_string(), window, cx);
            });
        }
    }

    fn build_content(&self, cx: &gpui::App) -> Content {
        let value = |key: &str| self.input_value(key, cx);
        match self.kind {
            ContentKind::Url => Content::Url { url: value("url") },
            ContentKind::Text => Content::Text {
                text: value("text"),
            },
            ContentKind::Vcard => Content::Vcard {
                first_name: value("first_name"),
                last_name: value("last_name"),
                company: value("company"),
                job_title: value("job_title"),
                mobile: value("mobile"),
                work_phone: value("work_phone"),
                email: value("email"),
                website: value("website"),
                street: value("street"),
                city: value("city"),
                state: value("state"),
                postal_code: value("postal_code"),
                country: value("country"),
                note: value("note"),
            },
            ContentKind::Wifi => Content::Wifi {
                ssid: value("ssid"),
                password: value("password"),
                security: self.wifi_security.clone(),
                hidden: self.wifi_hidden,
            },
            ContentKind::Email => Content::Email {
                to: value("to"),
                subject: value("subject"),
                body: value("body"),
            },
            ContentKind::Phone => Content::Phone {
                number: value("number"),
            },
            ContentKind::Sms => Content::Sms {
                number: value("number"),
                message: value("message"),
            },
            ContentKind::Whatsapp => Content::Whatsapp {
                number: value("number"),
                message: value("message"),
            },
            ContentKind::Geo => Content::Location {
                lat: value("lat"),
                lon: value("lon"),
            },
            ContentKind::Event => Content::Event {
                title: value("title"),
                start: value("start"),
                end: value("end"),
                location: value("location"),
                description: value("description"),
            },
        }
    }

    fn apply_content(&mut self, content: &Content, window: &mut Window, cx: &mut Context<Self>) {
        self.kind = ContentKind::from_id(content.type_id());
        match content {
            Content::Url { url } => self.set_input("url", url, window, cx),
            Content::Text { text } => self.set_input("text", text, window, cx),
            Content::Vcard {
                first_name,
                last_name,
                company,
                job_title,
                mobile,
                work_phone,
                email,
                website,
                street,
                city,
                state,
                postal_code,
                country,
                note,
            } => {
                for (key, value) in [
                    ("first_name", first_name),
                    ("last_name", last_name),
                    ("company", company),
                    ("job_title", job_title),
                    ("mobile", mobile),
                    ("work_phone", work_phone),
                    ("email", email),
                    ("website", website),
                    ("street", street),
                    ("city", city),
                    ("state", state),
                    ("postal_code", postal_code),
                    ("country", country),
                    ("note", note),
                ] {
                    self.set_input(key, value, window, cx);
                }
            }
            Content::Wifi {
                ssid,
                password,
                security,
                hidden,
            } => {
                self.set_input("ssid", ssid, window, cx);
                self.set_input("password", password, window, cx);
                self.wifi_security = security.clone();
                self.wifi_hidden = *hidden;
            }
            Content::Email { to, subject, body } => {
                self.set_input("to", to, window, cx);
                self.set_input("subject", subject, window, cx);
                self.set_input("body", body, window, cx);
            }
            Content::Phone { number } => self.set_input("number", number, window, cx),
            Content::Sms { number, message } | Content::Whatsapp { number, message } => {
                self.set_input("number", number, window, cx);
                self.set_input("message", message, window, cx);
            }
            Content::Location { lat, lon } => {
                self.set_input("lat", lat, window, cx);
                self.set_input("lon", lon, window, cx);
            }
            Content::Event {
                title,
                start,
                end,
                location,
                description,
            } => {
                self.set_input("title", title, window, cx);
                self.set_input("start", start, window, cx);
                self.set_input("end", end, window, cx);
                self.set_input("location", location, window, cx);
                self.set_input("description", description, window, cx);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Generación y verificación
    // -----------------------------------------------------------------------

    fn schedule_generate(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.generate_now(cx);
                }
            });
        })
        .detach();
    }

    fn generate_now(&mut self, cx: &mut Context<Self>) {
        self.thumbnails = Thumbnails::build(&self.style);
        let content = self.build_content(cx);
        match qrstyle_core::generate(&content, &self.style) {
            Ok(qr) => {
                self.preview_image = Some(Arc::new(Image::from_bytes(
                    ImageFormat::Svg,
                    qr.svg.clone().into_bytes(),
                )));
                self.verification = Some(qrstyle_core::verify(&qr));
                self.error = None;
                self.generated = Some(qr);
            }
            Err(err) => {
                self.generated = None;
                self.preview_image = None;
                self.verification = None;
                self.error = Some(err.to_string());
            }
        }
        cx.notify();
    }

    fn record_current(&mut self, cx: &gpui::App) {
        let content = self.build_content(cx);
        if content.build().is_ok() {
            let summary = summarize(&content);
            let _ = preset::record_history(&content, &self.style, &summary);
            self.history = preset::load_history().unwrap_or_default();
        }
    }

    // -----------------------------------------------------------------------
    // Colores
    // -----------------------------------------------------------------------

    fn apply_color(&mut self, role: ColorRole, hex: String) {
        match role {
            ColorRole::Body => self.style.body_color = hex,
            ColorRole::Frame => self.style.eye_frame_color = hex,
            ColorRole::Pupil => self.style.eye_pupil_color = hex,
            ColorRole::Background => self.style.bg_color = hex,
            ColorRole::LogoBackground => {
                if let Some(logo) = self.style.logo.as_mut() {
                    logo.bg_color = hex;
                    logo.bg_enabled = true;
                } else {
                    let mut logo = Logo::default();
                    logo.bg_color = hex;
                    logo.bg_enabled = true;
                    self.style.logo = Some(logo);
                }
            }
            ColorRole::Gradient1 => {
                self.ensure_gradient();
                if let Some(gradient) = self.style.gradient.as_mut() {
                    gradient.color1 = hex;
                }
            }
            ColorRole::Gradient2 => {
                self.ensure_gradient();
                if let Some(gradient) = self.style.gradient.as_mut() {
                    gradient.color2 = hex;
                }
            }
        }
    }

    fn ensure_gradient(&mut self) {
        if self.style.gradient.is_none() {
            let mut gradient = Gradient::default();
            gradient.color1 = self.style.body_color.clone();
            self.style.gradient = Some(gradient);
        }
    }

    fn color_hex_text(&self, role: ColorRole, cx: &gpui::App) -> String {
        self.colors
            .get(&role)
            .map(|field| field.hex.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn set_color_hex(
        &self,
        role: ColorRole,
        hex: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(field) = self.colors.get(&role) {
            field.hex.update(cx, |input, cx| {
                input.set_value(hex.to_string(), window, cx);
            });
        }
    }

    fn set_color_picker(
        &self,
        role: ColorRole,
        color: Hsla,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(field) = self.colors.get(&role) {
            field.picker.update(cx, |picker, cx| {
                picker.set_value(color, window, cx);
            });
        }
    }

    fn set_color_ui(
        &self,
        role: ColorRole,
        hex: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Ok(color) = Hsla::parse_hex(hex) {
            self.set_color_picker(role, color, window, cx);
        }
        self.set_color_hex(role, hex, window, cx);
        if let Some(field) = self.colors.get(&role) {
            let _ = field;
        }
    }

    /// Si el marco o la pupila heredan el color del cuerpo, el campo hex debe
    /// mostrar el color efectivo aunque el estilo siga guardando la cadena
    /// vacía (herencia).
    fn refresh_fallback_displays(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing_style = true;
        if self.style.eye_frame_color.trim().is_empty() {
            let hex = color_for(&self.style, ColorRole::Frame);
            self.set_color_ui(ColorRole::Frame, &hex, window, cx);
        }
        if self.style.eye_pupil_color.trim().is_empty() {
            let hex = color_for(&self.style, ColorRole::Pupil);
            self.set_color_ui(ColorRole::Pupil, &hex, window, cx);
        }
        self.syncing_style = false;
    }

    fn sync_style_ui(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing_style = true;
        let style = self.style.clone();
        for role in ColorRole::ALL {
            let hex = color_for(&style, role);
            self.set_color_ui(role, &hex, window, cx);
        }
        let dot_scale = style.dot_scale;
        self.dot_scale
            .update(cx, |slider, cx| slider.set_value(dot_scale, window, cx));
        let quiet_zone = style.quiet_zone as f32;
        self.quiet_zone
            .update(cx, |slider, cx| slider.set_value(quiet_zone, window, cx));
        let logo = style.logo.clone().unwrap_or_default();
        self.logo_size
            .update(cx, |slider, cx| slider.set_value(logo.size_pct, window, cx));
        self.logo_margin.update(cx, |slider, cx| {
            slider.set_value(logo.clear_margin as f32, window, cx)
        });
        let angle = style
            .gradient
            .as_ref()
            .map(|gradient| gradient.angle)
            .unwrap_or_else(|| Gradient::default().angle);
        self.gradient_angle
            .update(cx, |slider, cx| slider.set_value(angle, window, cx));
        self.invalid_colors.clear();
        self.syncing_style = false;
    }

    // -----------------------------------------------------------------------
    // Presets e historial
    // -----------------------------------------------------------------------

    fn refresh_presets(&mut self) {
        self.presets = preset::list_presets().unwrap_or_default();
    }

    fn load_preset(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        match preset::load_preset(name) {
            Ok(style) => {
                self.style = style;
                self.logo_name = None;
                self.sync_style_ui(window, cx);
                self.preset_status = Some(format!("Preset «{name}» cargado."));
                self.schedule_generate(cx);
            }
            Err(err) => {
                self.preset_status = Some(format!("No se pudo cargar el preset: {err}"));
            }
        }
        cx.notify();
    }

    fn save_preset(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let name = self.preset_name.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.preset_status = Some("Escribe un nombre para el preset.".into());
            cx.notify();
            return;
        }
        let result = self
            .style
            .clone()
            .normalized()
            .and_then(|style| preset::save_preset(&name, &style));
        match result {
            Ok(path) => {
                self.preset_status = Some(format!("Preset guardado en {}", path.display()));
                self.refresh_presets();
            }
            Err(err) => {
                self.preset_status = Some(format!("No se pudo guardar el preset: {err}"));
            }
        }
        cx.notify();
    }

    fn restore_history(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(entry) = self.history.iter().find(|entry| entry.id == id).cloned() {
            self.apply_content(&entry.content, window, cx);
            self.style = entry.style;
            self.sync_style_ui(window, cx);
            self.schedule_generate(cx);
            self.status = Some("Entrada del historial restaurada.".into());
            cx.notify();
        }
    }

    // -----------------------------------------------------------------------
    // Logo
    // -----------------------------------------------------------------------

    fn pick_logo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (sender, receiver) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let file = rfd::FileDialog::new()
                .set_title("Elegir logo")
                .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp", "svg"])
                .pick_file();
            let _ = sender.send_blocking(file);
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(file) = receiver.recv().await else {
                return;
            };
            let Some(path) = file else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| this.load_logo(&path, window, cx));
        })
        .detach();
    }

    fn load_logo(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.status = Some(format!("No se pudo leer el logo: {err}"));
                cx.notify();
                return;
            }
        };
        let mime = mime_from_path(path);
        match qrstyle_core::svg::encode_logo(&bytes, mime) {
            Ok((data, mime)) => {
                let mut logo = self.style.logo.clone().unwrap_or_default();
                logo.data = data;
                logo.mime = mime;
                // Un logo nuevo no debe heredar el fondo opaco del anterior
                // (p. ej. el círculo blanco de un preset): al exportar con
                // transparencia ese fondo quedaría visible.
                logo.bg_enabled = false;
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("logo")
                    .to_string();
                self.logo_name = Some(name.clone());
                self.style.logo = Some(logo);
                self.sync_style_ui(window, cx);
                self.status = Some(format!("Logo «{name}» incrustado."));
                self.schedule_generate(cx);
            }
            Err(err) => {
                self.status = Some(format!("Logo inválido: {err}"));
            }
        }
        cx.notify();
    }

    fn remove_logo(&mut self, cx: &mut Context<Self>) {
        self.style.logo = None;
        self.logo_name = None;
        self.status = Some("Logo eliminado; se usa la corrección seleccionada.".into());
        self.schedule_generate(cx);
        cx.notify();
    }

    // -----------------------------------------------------------------------
    // Exportación
    // -----------------------------------------------------------------------

    fn base_name(&self) -> String {
        format!("qrstyle-{}", self.kind.id())
    }

    fn export_svg(&mut self, _: &ExportSvg, _window: &mut Window, cx: &mut Context<Self>) {
        let svg = match &self.generated {
            Some(qr) => qr.svg.clone(),
            None => {
                self.status = Some("Genera un QR antes de exportar.".into());
                cx.notify();
                return;
            }
        };
        let file_name = format!("{}.svg", self.base_name());
        let directory = preset::suggested_export_dir();
        let (sender, receiver) = async_channel::bounded(1);
        // El diálogo nativo abre un bucle modal en el hilo principal. Si se
        // invocara directamente desde el manejador, GPUI mantendría prestada la
        // app y las tareas de fondo (p. ej. el cursor parpadeante) provocarían
        // un panic. Se lanza desde otro hilo y el resultado vuelve por canal.
        std::thread::spawn(move || {
            let file = rfd::FileDialog::new()
                .set_title("Guardar SVG")
                .set_directory(directory)
                .set_file_name(file_name)
                .add_filter("SVG", &["svg"])
                .save_file();
            let Some(path) = file else {
                return;
            };
            let message = match std::fs::write(&path, svg) {
                Ok(_) => Ok(format!("SVG guardado en {}", path.display())),
                Err(err) => Err(format!("No se pudo guardar el SVG: {err}")),
            };
            let _ = sender.send_blocking(message);
        });
        cx.spawn(async move |this, cx| {
            let Ok(message) = receiver.recv().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match message {
                    Ok(status) => {
                        this.status = Some(status);
                        this.record_current(cx);
                    }
                    Err(err) => this.status = Some(err),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn export_png(&mut self, _: &ExportPng, _window: &mut Window, cx: &mut Context<Self>) {
        let svg = match &self.generated {
            Some(qr) => qr.svg.clone(),
            None => {
                self.status = Some("Genera un QR antes de exportar.".into());
                cx.notify();
                return;
            }
        };
        let size = self.png_size;
        let file_name = format!("{}-{size}.png", self.base_name());
        let directory = preset::suggested_export_dir();
        let (sender, receiver) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let file = rfd::FileDialog::new()
                .set_title("Guardar PNG")
                .set_directory(directory)
                .set_file_name(file_name)
                .add_filter("PNG", &["png"])
                .save_file();
            let Some(path) = file else {
                return;
            };
            let message = match qrstyle_core::render_png(&svg, size) {
                Ok(png) => match std::fs::write(&path, png) {
                    Ok(_) => Ok(format!("PNG guardado en {}", path.display())),
                    Err(err) => Err(format!("No se pudo guardar el PNG: {err}")),
                },
                Err(err) => Err(format!("No se pudo rasterizar el PNG: {err}")),
            };
            let _ = sender.send_blocking(message);
        });
        cx.spawn(async move |this, cx| {
            let Ok(message) = receiver.recv().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match message {
                    Ok(status) => {
                        this.status = Some(status);
                        this.record_current(cx);
                    }
                    Err(err) => this.status = Some(err),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn copy_svg(&mut self, _: &CopySvg, _window: &mut Window, cx: &mut Context<Self>) {
        let svg = match &self.generated {
            Some(qr) => qr.svg.clone(),
            None => {
                self.status = Some("Genera un QR antes de copiarlo.".into());
                cx.notify();
                return;
            }
        };
        cx.write_to_clipboard(ClipboardItem::new_string(svg));
        self.status = Some("SVG copiado al portapapeles.".into());
        cx.notify();
    }

    fn quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    // -----------------------------------------------------------------------
    // Componentes de interfaz
    // -----------------------------------------------------------------------

    fn chip(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        selected: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = cx.theme();
        let (bg, fg, border) = if selected {
            (theme.primary, theme.primary_foreground, theme.primary)
        } else {
            (theme.secondary, theme.secondary_foreground, theme.border)
        };
        let hover = theme.secondary_hover;
        div()
            .id(id.into())
            .px(px(10.))
            .py(px(5.))
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_sm()
            .cursor_pointer()
            .when(!selected, |element| {
                element.hover(move |style| style.bg(hover))
            })
            .on_click(on_click)
            .child(label.into())
    }

    /// Opción visual de estilo: miniatura del resultado real + etiqueta.
    fn style_tile(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        image: Option<Arc<Image>>,
        selected: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let theme = cx.theme();
        let hover = theme.secondary_hover;
        let border = if selected {
            theme.primary
        } else {
            theme.border
        };
        let bg = if selected {
            theme.primary.opacity(0.12)
        } else {
            theme.secondary
        };
        let label_color = if selected {
            theme.primary
        } else {
            theme.secondary_foreground
        };
        let label: SharedString = label.into();
        // Fondo real del QR: así las miniaturas se ven igual que el resultado
        // (y el negro no desaparece sobre el tema oscuro).
        let preview_bg = if self.style.transparent_bg {
            gpui::white()
        } else {
            Hsla::parse_hex(&self.style.bg_color).unwrap_or_else(|_| gpui::white())
        };

        let mut preview = div()
            .w(px(56.))
            .h(px(56.))
            .rounded(px(5.))
            .overflow_hidden()
            .bg(preview_bg)
            .flex()
            .items_center()
            .justify_center();
        if let Some(image) = image {
            preview = preview.child(img(image).w_full().h_full().object_fit(ObjectFit::Contain));
        }

        v_flex()
            .id(id.into())
            .w(px(72.))
            .items_center()
            .gap_1()
            .p(px(5.))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(bg)
            .cursor_pointer()
            .when(!selected, |element| {
                element.hover(move |style| style.bg(hover))
            })
            .on_click(on_click)
            .child(preview)
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_xs()
                    .line_clamp(2)
                    .text_color(label_color)
                    .child(label),
            )
    }

    fn field_label(text: &str, cx: &gpui::App) -> Div {
        div()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(cx.theme().muted_foreground)
            .child(text.to_string())
    }

    fn field_row(&self, def: &FieldDef, cx: &mut Context<Self>) -> Div {
        let input = self
            .inputs
            .get(def.key)
            .expect("todo campo tiene su InputState");
        let theme = cx.theme();
        v_flex()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .child(def.label.to_string()),
            )
            .child(Input::new(input).w_full())
    }

    fn color_row(&self, role: ColorRole, cx: &mut Context<Self>) -> Div {
        let Some(field) = self.colors.get(&role) else {
            return div();
        };
        let theme = cx.theme();
        let mut row = h_flex()
            .items_center()
            .gap_2()
            .child(div().w(px(138.)).child(Label::new(role.label()).text_sm()))
            // El color puede coincidir con el fondo (p. ej. negro en tema
            // oscuro); el contorno exterior mantiene visible el cuadro.
            .child(
                div()
                    .p(px(1.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .child(ColorPicker::new(&field.picker).small()),
            )
            .child(Input::new(&field.hex).small().w(px(124.)));
        if self.invalid_colors.contains(&role) {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().danger)
                    .child("Hex inválido"),
            );
        }
        row
    }

    fn labeled_slider(
        &self,
        label: &str,
        value: String,
        slider: &Entity<SliderState>,
        cx: &gpui::App,
    ) -> Div {
        v_flex()
            .gap_1()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(label.to_string()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().foreground)
                            .child(value),
                    ),
            )
            .child(Slider::new(slider).w_full())
    }

    // -----------------------------------------------------------------------
    // Secciones
    // -----------------------------------------------------------------------

    fn content_section(&self, cx: &mut Context<Self>) -> Div {
        let mut kinds = h_flex().flex_wrap().gap_1();
        for kind in ContentKind::ALL {
            let selected = self.kind == kind;
            kinds = kinds.child(self.chip(
                format!("kind-{}", kind.id()),
                kind.label(),
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.kind = kind;
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }

        let mut form = v_flex().gap_3();
        for def in self.kind.fields() {
            form = form.child(self.field_row(def, cx));
        }

        let mut body = v_flex().gap_3().child(kinds).child(form);
        if self.kind == ContentKind::Wifi {
            body = body.child(self.wifi_controls(cx));
        }
        section("Contenido", Some("Qué se codifica en el QR"), body, cx)
    }

    fn wifi_controls(&self, cx: &mut Context<Self>) -> Div {
        let mut security = h_flex().flex_wrap().gap_1();
        for option in ["WPA", "WEP", "nopass"] {
            let selected = self.wifi_security == option;
            let label = if option == "nopass" {
                "Sin contraseña"
            } else {
                option
            };
            security = security.child(self.chip(
                format!("wifi-{option}"),
                label,
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.wifi_security = option.to_string();
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }
        v_flex()
            .gap_2()
            .child(Self::field_label("Seguridad", cx))
            .child(security)
            .child(
                Switch::new("wifi-hidden")
                    .checked(self.wifi_hidden)
                    .label("Red oculta")
                    .on_click(cx.listener(|this, checked, _, cx| {
                        this.wifi_hidden = *checked;
                        this.schedule_generate(cx);
                        cx.notify();
                    })),
            )
    }

    fn style_section(&self, cx: &mut Context<Self>) -> Div {
        let mut body = v_flex().gap_4();

        // Forma del cuerpo.
        let mut shapes = h_flex().flex_wrap().gap_2();
        for shape in BodyShape::ALL {
            let selected = self.style.shape == shape;
            shapes = shapes.child(self.style_tile(
                format!("shape-{}", shape.id()),
                shape.label(),
                self.thumbnails.shape(shape),
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.style.shape = shape;
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }
        body = body.child(
            v_flex()
                .gap_2()
                .child(Self::field_label("Forma del cuerpo", cx))
                .child(shapes),
        );
        if self.style.shape == BodyShape::Dots {
            body = body.child(self.labeled_slider(
                "Escala de puntos",
                format!("{:.0}%", self.dot_scale.read(cx).value().end() * 100.0),
                &self.dot_scale,
                cx,
            ));
        }

        // Marcos de ojo.
        let mut frames = h_flex().flex_wrap().gap_2();
        for frame in EyeFrame::ALL {
            let selected = self.style.eye_frame == frame;
            frames = frames.child(self.style_tile(
                format!("frame-{}", frame.id()),
                frame.label(),
                self.thumbnails.frame(frame),
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.style.eye_frame = frame;
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }
        body = body.child(
            v_flex()
                .gap_2()
                .child(Self::field_label("Marco de los ojos", cx))
                .child(frames),
        );

        // Pupilas.
        let mut pupils = h_flex().flex_wrap().gap_2();
        for pupil in EyePupil::ALL {
            let selected = self.style.eye_pupil == pupil;
            pupils = pupils.child(self.style_tile(
                format!("pupil-{}", pupil.id()),
                pupil.label(),
                self.thumbnails.pupil(pupil),
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.style.eye_pupil = pupil;
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }
        body = body.child(
            v_flex()
                .gap_2()
                .child(Self::field_label("Pupila", cx))
                .child(pupils),
        );

        // Colores. Con degradado activo se muestran sus dos extremos en lugar
        // del color del cuerpo: así no parece que el cuerpo se ignore.
        body = body.child(Self::field_label("Colores", cx));
        let gradient_on = self.style.gradient.is_some();
        if gradient_on {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("El degradado sustituye el color del cuerpo."),
            );
            for role in [
                ColorRole::Gradient1,
                ColorRole::Gradient2,
                ColorRole::Frame,
                ColorRole::Pupil,
                ColorRole::Background,
            ] {
                body = body.child(self.color_row(role, cx));
            }
        } else {
            for role in [
                ColorRole::Body,
                ColorRole::Frame,
                ColorRole::Pupil,
                ColorRole::Background,
            ] {
                body = body.child(self.color_row(role, cx));
            }
        }
        body = body.child(
            Switch::new("transparent-bg")
                .checked(self.style.transparent_bg)
                .label("Fondo transparente")
                .on_click(cx.listener(|this, checked, _, cx| {
                    this.style.transparent_bg = *checked;
                    // Al activar la transparencia, un fondo blanco de logo
                    // heredado de otro estilo dejaría un círculo opaco.
                    if *checked {
                        let mut removed = false;
                        if let Some(logo) = this.style.logo.as_mut() {
                            if logo.bg_enabled && logo.bg_color.eq_ignore_ascii_case("#FFFFFF") {
                                logo.bg_enabled = false;
                                removed = true;
                            }
                        }
                        if removed {
                            this.status = Some(
                                "Fondo blanco del logo desactivado para mantener la transparencia."
                                    .into(),
                            );
                        }
                    }
                    this.schedule_generate(cx);
                    cx.notify();
                })),
        );

        // Degradado.
        body = body.child(
            Switch::new("gradient")
                .checked(gradient_on)
                .label("Degradado en el cuerpo")
                .on_click(cx.listener(|this, checked, window, cx| {
                    if *checked {
                        this.ensure_gradient();
                    } else if let Some(gradient) = this.style.gradient.take() {
                        // Al apagar el degradado conservamos su color inicial.
                        this.style.body_color = gradient.color1;
                    }
                    this.sync_style_ui(window, cx);
                    this.schedule_generate(cx);
                    cx.notify();
                })),
        );
        if gradient_on {
            let mut kinds = h_flex().flex_wrap().gap_2();
            let current = self
                .style
                .gradient
                .as_ref()
                .map(|gradient| gradient.kind)
                .unwrap_or_default();
            for kind in GradientKind::ALL {
                kinds = kinds.child(self.style_tile(
                    format!("gradient-{}", kind.id()),
                    kind.label(),
                    self.thumbnails.gradient(kind),
                    current == kind,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(gradient) = this.style.gradient.as_mut() {
                            gradient.kind = kind;
                        }
                        this.schedule_generate(cx);
                        cx.notify();
                    }),
                    cx,
                ));
            }
            body = body
                .child(
                    v_flex()
                        .gap_2()
                        .child(Self::field_label("Tipo de degradado", cx))
                        .child(kinds),
                )
                .child(self.labeled_slider(
                    "Ángulo del degradado",
                    format!("{:.0}°", self.gradient_angle.read(cx).value().end()),
                    &self.gradient_angle,
                    cx,
                ));
        }

        // Zona silenciosa y corrección.
        body = body
            .child(self.labeled_slider(
                "Zona silenciosa (módulos)",
                format!("{:.0}", self.quiet_zone.read(cx).value().end()),
                &self.quiet_zone,
                cx,
            ))
            .child(Self::field_label("Corrección de errores", cx));
        let mut eccs = h_flex().flex_wrap().gap_1();
        for ecc in EccLevel::ALL {
            let selected = self.style.ecc == ecc;
            eccs = eccs.child(self.chip(
                format!("ecc-{}", ecc.id()),
                ecc.label(),
                selected,
                cx.listener(move |this, _, _, cx| {
                    this.style.ecc = ecc;
                    this.schedule_generate(cx);
                    cx.notify();
                }),
                cx,
            ));
        }
        body = body.child(eccs);
        if self.style.logo().is_some() {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().warning)
                    .child("Con logo se usa siempre corrección H (30 %)."),
            );
        }

        body = body.child(self.logo_controls(cx));

        section("Estilo", Some("Formas, ojos, colores y logo"), body, cx)
    }

    fn logo_controls(&self, cx: &mut Context<Self>) -> Div {
        let logo = self.style.logo.clone();
        let mut body = v_flex().gap_2();
        body = body.child(Self::field_label("Logo", cx));

        let title = if logo.is_some() {
            format!("Logo: {}", self.logo_name.as_deref().unwrap_or("cargado"))
        } else {
            "Arrastra un PNG, SVG, JPEG o WebP aquí".to_string()
        };

        let mut buttons = h_flex().gap_2();
        buttons = buttons.child(
            Button::new("pick-logo")
                .small()
                .outline()
                .icon(icon(icons::FOLDER_OPEN))
                .tooltip("Elegir logo")
                .on_click(cx.listener(|this, _, window, cx| this.pick_logo(window, cx))),
        );
        if logo.is_some() {
            buttons = buttons.child(
                Button::new("remove-logo")
                    .small()
                    .danger()
                    .icon(icon(icons::TRASH))
                    .tooltip("Quitar logo")
                    .on_click(cx.listener(|this, _, _, cx| this.remove_logo(cx))),
            );
        }

        body = body.child(
            v_flex()
                .items_center()
                .gap_2()
                .p_4()
                .rounded(px(8.))
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().secondary)
                .child(div().text_sm().child(title))
                .child(buttons)
                .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    if let Some(path) = paths.paths().first().cloned() {
                        this.load_logo(&path, window, cx);
                    }
                })),
        );

        if logo.is_some() {
            body = body
                .child(self.labeled_slider(
                    "Tamaño del logo",
                    format!("{:.0}%", self.logo_size.read(cx).value().end()),
                    &self.logo_size,
                    cx,
                ))
                .child(self.labeled_slider(
                    "Margen despejado",
                    format!("{:.0} módulos", self.logo_margin.read(cx).value().end()),
                    &self.logo_margin,
                    cx,
                ))
                .child(Self::field_label("Forma del área despejada", cx));

            let current_clear = logo
                .as_ref()
                .map(|logo| logo.clear_shape)
                .unwrap_or_default();
            let mut clears = h_flex().flex_wrap().gap_2();
            for shape in ClearShape::ALL {
                clears = clears.child(self.style_tile(
                    format!("clear-{}", shape.id()),
                    shape.label(),
                    self.thumbnails.clear(shape),
                    current_clear == shape,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(logo) = this.style.logo.as_mut() {
                            logo.clear_shape = shape;
                        }
                        this.schedule_generate(cx);
                        cx.notify();
                    }),
                    cx,
                ));
            }
            body = body.child(clears);

            let transparent = self.style.transparent_bg;
            let bg_enabled = logo.as_ref().map(|logo| logo.bg_enabled).unwrap_or(false);
            let bg_visible = bg_enabled && !transparent;
            body = body.child(
                Switch::new("logo-bg")
                    .checked(bg_visible)
                    .label(if transparent {
                        "Fondo del logo (omitido con QR transparente)"
                    } else {
                        "Fondo detrás del logo"
                    })
                    .on_click(cx.listener(|this, checked, _, cx| {
                        if *checked && this.style.transparent_bg {
                            if let Some(logo) = this.style.logo.as_mut() {
                                logo.bg_enabled = false;
                            }
                            this.status = Some(
                                "El fondo del logo no se dibuja en un QR transparente.".into(),
                            );
                        } else if let Some(logo) = this.style.logo.as_mut() {
                            logo.bg_enabled = *checked;
                        }
                        this.schedule_generate(cx);
                        cx.notify();
                    })),
            );
            if bg_visible {
                body = body.child(self.color_row(ColorRole::LogoBackground, cx));
            }

            let current_clip = logo.as_ref().map(|logo| logo.clip).unwrap_or_default();
            body = body.child(Self::field_label("Recorte del logo", cx));
            let mut clips = h_flex().flex_wrap().gap_2();
            for clip in LogoClip::ALL {
                clips = clips.child(self.style_tile(
                    format!("clip-{}", clip.id()),
                    clip.label(),
                    self.thumbnails.clip(clip),
                    current_clip == clip,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(logo) = this.style.logo.as_mut() {
                            logo.clip = clip;
                        }
                        this.schedule_generate(cx);
                        cx.notify();
                    }),
                    cx,
                ));
            }
            body = body.child(clips);
        }

        body
    }

    fn output_section(&self, cx: &mut Context<Self>) -> Div {
        let mut sizes = h_flex().flex_wrap().gap_1();
        for size in [512u32, 1024, 2048, 4096] {
            sizes = sizes.child(self.chip(
                format!("png-{size}"),
                format!("{size}×{size}"),
                self.png_size == size,
                cx.listener(move |this, _, window, cx| {
                    this.png_size = size;
                    this.custom_size.update(cx, |input, cx| {
                        input.set_value(size.to_string(), window, cx);
                    });
                    cx.notify();
                }),
                cx,
            ));
        }

        let mut body = v_flex()
            .gap_3()
            .child(Self::field_label("Tamaño PNG", cx))
            .child(sizes)
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Personalizado"),
                    )
                    .child(Input::new(&self.custom_size).small().w(px(130.)))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("Actual: {} px", self.png_size)),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("export-svg")
                            .small()
                            .outline()
                            .icon(icon(icons::EXPORT_SVG))
                            .tooltip("Exportar SVG (⌘S)")
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.export_svg(&ExportSvg, window, cx)
                            })),
                    )
                    .child(
                        Button::new("export-png")
                            .small()
                            .primary()
                            .icon(icon(icons::EXPORT_PNG))
                            .tooltip("Exportar PNG (⇧⌘S)")
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.export_png(&ExportPng, window, cx)
                            })),
                    )
                    .child(
                        Button::new("copy-svg")
                            .small()
                            .outline()
                            .icon(icon(icons::COPY))
                            .tooltip("Copiar SVG (⌘C)")
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.copy_svg(&CopySvg, window, cx)
                            })),
                    ),
            );

        if let Some(status) = &self.status {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(status.clone()),
            );
        }

        section(
            "Exportar",
            Some("El SVG es la fuente; el PNG se rasteriza de él"),
            body,
            cx,
        )
    }

    fn meta_row(&self, qr: &GeneratedQr, cx: &gpui::App) -> Div {
        let contrast_tag = if qr.contrast < 3.0 {
            Tag::danger()
        } else {
            Tag::success()
        };
        h_flex()
            .flex_wrap()
            .gap_2()
            .child(Tag::secondary().child(format!("Versión {}", qr.version)))
            .child(Tag::secondary().child(format!("{}×{} módulos", qr.width, qr.width)))
            .child(Tag::secondary().child(format!("{} bytes", qr.byte_len)))
            .child(Tag::secondary().child(format!("ECC {}", qr.ecc.id())))
            .child(contrast_tag.child(format!("Contraste {:.1}:1", qr.contrast)))
            .child(if qr.clear_ratio > 0.0 {
                Tag::secondary().child(format!("Área despejada {:.0}%", qr.clear_ratio * 100.0))
            } else {
                Tag::secondary().child("Sin área despejada")
            })
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("{} px de verificación", 640)),
            )
    }

    fn verification_row(&self, verification: &Verification, cx: &gpui::App) -> Div {
        let theme = cx.theme();
        let mut row = v_flex().gap_1();
        if verification.ok {
            row = row.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().size(px(10.)).rounded_full().bg(theme.success))
                    .child(Tag::success().child("Lectura verificada")),
            );
        } else {
            row = row.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().size(px(10.)).rounded_full().bg(theme.danger))
                    .child(Tag::danger().child("No se pudo verificar")),
            );
        }
        row = row.child(div().text_sm().child(verification.message.clone()));
        if let Some(note) = &verification.note {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(note.clone()),
            );
        }
        if let Some(cause) = &verification.cause {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.danger)
                    .child(format!("Causa probable: {cause}")),
            );
        }
        row
    }

    fn status_section(&self, cx: &mut Context<Self>) -> Div {
        let mut body = v_flex().gap_3();
        if let Some(error) = &self.error {
            let friendly = if error.contains("vacío") {
                "Escribe el contenido para ver la vista previa.".to_string()
            } else {
                error.clone()
            };
            body = body.child(
                h_flex()
                    .gap_2()
                    .items_start()
                    .child(Tag::danger().child("Error"))
                    .child(div().text_sm().child(friendly)),
            );
        } else if let Some(qr) = &self.generated {
            body = body.child(self.meta_row(qr, cx));
            if let Some(verification) = &self.verification {
                body = body.child(self.verification_row(verification, cx));
            }
            for warning in &qr.warnings {
                let tag = match warning.severity {
                    WarningSeverity::Info => Tag::info().child("Info"),
                    WarningSeverity::Warning => Tag::warning().child("Aviso"),
                    WarningSeverity::Error => Tag::danger().child("Error"),
                };
                body = body.child(
                    h_flex()
                        .gap_2()
                        .items_start()
                        .child(tag)
                        .child(div().text_sm().child(warning.message.clone())),
                );
            }
        } else {
            body = body.child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Aún no hay una vista previa."),
            );
        }

        section("Estado", Some("Lectura con rqrr y avisos"), body, cx)
    }

    fn preview_section(&self, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme();
        let mut board = div()
            .relative()
            .w(px(340.))
            .h(px(340.))
            .flex_shrink_0()
            .rounded(px(12.))
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .bg(rgb(0xFFFFFF));
        board = board.child(checkerboard());

        if let Some(image) = &self.preview_image {
            board = board.child(
                div().absolute().inset_0().p(px(16.)).child(
                    img(image.clone())
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                ),
            );
        } else {
            board = board.child(
                h_flex()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x777777))
                            .child("La vista previa aparecerá aquí"),
                    ),
            );
        }

        section(
            "Vista previa",
            Some("Fondo a cuadros para comprobar la transparencia"),
            h_flex().w_full().justify_center().child(board),
            cx,
        )
    }

    fn presets_section(&self, cx: &mut Context<Self>) -> Div {
        let mut chips = h_flex().flex_wrap().gap_1();
        for item in &self.presets {
            let name = item.name.clone();
            chips = chips.child(self.chip(
                format!("preset-{}", name),
                name.clone(),
                false,
                cx.listener(move |this, _, window, cx| {
                    this.load_preset(&name, window, cx);
                }),
                cx,
            ));
        }

        let mut body = v_flex().gap_3().child(chips).child(
            h_flex()
                .gap_2()
                .items_center()
                .child(Input::new(&self.preset_name).small().w(px(210.)))
                .child(
                    Button::new("save-preset")
                        .small()
                        .primary()
                        .icon(icon(icons::SAVE))
                        .tooltip("Guardar preset")
                        .on_click(cx.listener(|this, _, window, cx| this.save_preset(window, cx))),
                ),
        );
        if let Some(status) = &self.preset_status {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(status.clone()),
            );
        }
        body = body.child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(format!("Carpeta: {}", preset::presets_dir().display())),
        );

        section(
            "Presets",
            Some("Estilos reutilizables compartidos con la CLI"),
            body,
            cx,
        )
    }

    fn history_section(&self, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme();
        let mut body = v_flex().gap_2();
        if self.history.is_empty() {
            body = body.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("Aún no hay exportaciones registradas."),
            );
        }
        for entry in &self.history {
            let id = entry.id;
            let summary = entry.summary.clone();
            let kind = entry.content.type_id().to_string();
            body = body.child(
                h_flex()
                    .id(("history", id as u64))
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .p_2()
                    .rounded(px(6.))
                    .bg(theme.secondary)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.restore_history(id, window, cx);
                    }))
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.secondary_foreground)
                            .child(summary),
                    )
                    .child(Tag::secondary().child(kind)),
            );
        }
        section("Historial", Some("Las últimas 20 exportaciones"), body, cx)
    }

    // -----------------------------------------------------------------------
    // Estructura principal
    // -----------------------------------------------------------------------

    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let dark = cx.theme().is_dark();
        let mut header = h_flex()
            .h(px(60.))
            .px_5()
            .gap_3()
            .items_center()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("QR Style"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Generador de QR con estilo · macOS"),
            )
            .child(div().flex_1());

        if let Some(status) = &self.status {
            header = header.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(status.clone()),
            );
        }

        header
            .child(
                Button::new("theme")
                    .small()
                    .outline()
                    .icon(icon(if dark { icons::SUN } else { icons::MOON }))
                    .tooltip(if dark {
                        "Cambiar a modo claro"
                    } else {
                        "Cambiar a modo oscuro"
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        let mode = if cx.theme().is_dark() {
                            ThemeMode::Light
                        } else {
                            ThemeMode::Dark
                        };
                        Theme::change(mode, Some(window), cx);
                        this.status = Some(if cx.theme().is_dark() {
                            "Tema oscuro".to_string()
                        } else {
                            "Tema claro".to_string()
                        });
                        cx.notify();
                    })),
            )
            .child(
                Button::new("header-svg")
                    .small()
                    .outline()
                    .icon(icon(icons::EXPORT_SVG))
                    .tooltip("Exportar SVG (⌘S)")
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_svg(&ExportSvg, window, cx)
                    })),
            )
            .child(
                Button::new("header-png")
                    .small()
                    .primary()
                    .icon(icon(icons::EXPORT_PNG))
                    .tooltip("Exportar PNG (⇧⌘S)")
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_png(&ExportPng, window, cx)
                    })),
            )
    }

    fn render_left(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("left-panel")
            .w(px(470.))
            .h_full()
            .flex_shrink_0()
            .border_r_1()
            .border_color(cx.theme().border)
            .overflow_y_scroll()
            .p_4()
            .gap_4()
            .child(self.content_section(cx))
            .child(self.style_section(cx))
            .child(self.output_section(cx))
    }

    fn render_right(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("right-panel")
            .flex_1()
            .h_full()
            .min_w(px(0.))
            .overflow_y_scroll()
            .p_6()
            .gap_4()
            .child(self.preview_section(cx))
            .child(self.status_section(cx))
            .child(self.presets_section(cx))
            .child(self.history_section(cx))
    }
}

impl Render for QrApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("qrstyle-root")
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(Self::export_svg))
            .on_action(cx.listener(Self::export_png))
            .on_action(cx.listener(Self::copy_svg))
            .on_action(cx.listener(Self::quit))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first().cloned() {
                    this.load_logo(&path, window, cx);
                }
            }))
            .child(self.render_header(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.))
                    .child(self.render_left(cx))
                    .child(self.render_right(cx)),
            )
    }
}

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

fn section(title: &str, subtitle: Option<&str>, body: Div, cx: &gpui::App) -> Div {
    let theme = cx.theme();
    let mut head = v_flex().gap_1().child(
        div()
            .text_base()
            .font_weight(FontWeight::SEMIBOLD)
            .child(title.to_string()),
    );
    if let Some(subtitle) = subtitle {
        head = head.child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(subtitle.to_string()),
        );
    }
    v_flex()
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .child(head)
        .child(body)
}

/// Tablero de ajedrez que ocupa todo el contenedor. Se dibuja con divs para
/// que la transparencia del SVG se vea sin trucos de imagen.
fn checkerboard() -> Div {
    let light = rgb(0xFFFFFF);
    let dark = rgb(0xD4D4D4);
    let columns = 16;
    let rows = 16;
    let mut board = v_flex().absolute().inset_0();
    for y in 0..rows {
        let mut row = h_flex().flex_1();
        for x in 0..columns {
            row =
                row.child(
                    div()
                        .flex_1()
                        .h_full()
                        .bg(if (x + y) % 2 == 0 { light } else { dark }),
                );
        }
        board = board.child(row);
    }
    board
}

fn summarize(content: &Content) -> String {
    let text = content.build().unwrap_or_default();
    let mut out = String::new();
    let mut count = 0usize;
    for character in text.chars() {
        if count >= 60 {
            break;
        }
        out.push(if character == '\n' { ' ' } else { character });
        count += 1;
    }
    if text.chars().count() > 60 {
        out.push('…');
    }
    out
}

fn mime_from_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_kind_ids_roundtrip() {
        for kind in ContentKind::ALL {
            assert_eq!(ContentKind::from_id(kind.id()), kind);
        }
    }

    #[test]
    fn field_keys_are_unique_within_each_kind() {
        for kind in ContentKind::ALL {
            let mut keys = HashSet::new();
            for def in kind.fields() {
                assert!(!def.key.is_empty());
                assert!(keys.insert(def.key), "clave repetida en {:?}", kind);
            }
        }
    }

    #[test]
    fn summarize_replaces_newlines_and_truncates() {
        let short = Content::Text {
            text: "Hola\nmundo".into(),
        };
        assert_eq!(summarize(&short), "Hola mundo");

        let long = Content::Text {
            text: "x".repeat(80),
        };
        let summary = summarize(&long);
        assert_eq!(summary.chars().count(), 61);
        assert!(summary.ends_with('…'));
    }

    #[test]
    fn mime_from_extension() {
        assert_eq!(mime_from_path(Path::new("logo.svg")), "image/svg+xml");
        assert_eq!(mime_from_path(Path::new("logo.JPG")), "image/jpeg");
        assert_eq!(mime_from_path(Path::new("logo.webp")), "image/webp");
        assert_eq!(mime_from_path(Path::new("logo.png")), "image/png");
        assert_eq!(mime_from_path(Path::new("logo")), "image/png");
    }
}
