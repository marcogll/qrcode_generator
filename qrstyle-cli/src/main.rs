use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};
use qrstyle_core::style::{
    BodyShape, ClearShape, EccLevel, EyeFrame, EyePupil, GradientKind, LogoClip, Style,
};
use qrstyle_core::{generate, verify, Content, GeneratedQr, WarningSeverity};

#[derive(Parser, Debug)]
#[command(
    name = "qrstyle",
    version,
    about = "Generador de QR con estilos (SVG/PNG)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    style: StyleArgs,
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Genera un QR para una URL.
    Url {
        /// URL o dominio (se añade https:// si falta).
        url: String,
    },
    /// Genera un QR con texto libre.
    Text {
        /// Texto a codificar.
        text: String,
    },
    /// Genera una tarjeta de contacto vCard 3.0.
    Vcard {
        #[arg(long)]
        first_name: String,
        #[arg(long, default_value = "")]
        last_name: String,
        #[arg(long, default_value = "")]
        company: String,
        #[arg(long, default_value = "")]
        job_title: String,
        #[arg(long, default_value = "")]
        mobile: String,
        #[arg(long, default_value = "")]
        work_phone: String,
        #[arg(long, default_value = "")]
        email: String,
        #[arg(long, default_value = "")]
        website: String,
        #[arg(long, default_value = "")]
        street: String,
        #[arg(long, default_value = "")]
        city: String,
        #[arg(long, default_value = "")]
        state: String,
        #[arg(long, default_value = "")]
        postal_code: String,
        #[arg(long, default_value = "")]
        country: String,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Genera un QR para conectarse a una red WiFi.
    Wifi {
        #[arg(long)]
        ssid: String,
        #[arg(long, default_value = "")]
        password: String,
        #[arg(long, default_value = "WPA")]
        security: String,
        #[arg(long)]
        hidden: bool,
    },
    /// Genera un QR para enviar un correo.
    Email {
        #[arg(long)]
        to: String,
        #[arg(long, default_value = "")]
        subject: String,
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Genera un QR con un número de teléfono.
    Phone {
        /// Número, por ejemplo +52 55 1234 5678.
        number: String,
    },
    /// Genera un QR para enviar un SMS.
    Sms {
        /// Número de destino.
        number: String,
        /// Mensaje precargado.
        #[arg(long, default_value = "")]
        message: String,
    },
    /// Genera un QR para abrir WhatsApp.
    Whatsapp {
        /// Número con código de país.
        number: String,
        /// Mensaje precargado.
        #[arg(long, default_value = "")]
        message: String,
    },
    /// Genera un QR con coordenadas geográficas.
    Geo {
        /// Latitud.
        lat: String,
        /// Longitud.
        lon: String,
    },
    /// Genera un QR con un evento de calendario.
    Event {
        title: String,
        #[arg(long)]
        start: String,
        #[arg(long, default_value = "")]
        end: String,
        #[arg(long, default_value = "")]
        location: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    /// Genera varios QR desde un CSV con columnas tipo,contenido,archivo.
    Batch {
        /// Ruta del CSV.
        csv: PathBuf,
        /// Carpeta de salida.
        #[arg(long, default_value = "qrs")]
        out_dir: PathBuf,
    },
    /// Lista los presets incluidos y guardados.
    Presets,
}

#[derive(Args, Debug, Clone)]
struct StyleArgs {
    /// Nombre del preset a usar como base (por ejemplo telegram).
    #[arg(long, global = true)]
    preset: Option<String>,
    /// Forma del cuerpo: square, dots, connected, bars_horizontal,
    /// bars_vertical, diamond, cut_corners, liquid.
    #[arg(long, global = true)]
    shape: Option<String>,
    /// Escala de los puntos (0.6–1.0, solo forma dots).
    #[arg(long, global = true)]
    dot_scale: Option<f32>,
    /// Marco del ojo: square, rounded, circle, leaf_tr, leaf_tl, leaf_br,
    /// leaf_bl, square_hole.
    #[arg(long, global = true)]
    eye_frame: Option<String>,
    /// Pupila del ojo: square, rounded, circle, diamond, leaf.
    #[arg(long, global = true)]
    eye_pupil: Option<String>,
    /// Color del cuerpo en hex (#RRGGBB).
    #[arg(long, global = true)]
    body_color: Option<String>,
    /// Color del marco de los ojos (vacío = color del cuerpo).
    #[arg(long, global = true)]
    eye_frame_color: Option<String>,
    /// Color de la pupila (vacío = color del cuerpo).
    #[arg(long, global = true)]
    eye_pupil_color: Option<String>,
    /// Color de fondo en hex.
    #[arg(long, global = true)]
    bg_color: Option<String>,
    /// Fondo transparente.
    #[arg(long, global = true)]
    transparent_bg: bool,
    /// Tipo de degradado del cuerpo: linear o radial.
    #[arg(long, global = true)]
    gradient: Option<String>,
    /// Primer color del degradado.
    #[arg(long, global = true)]
    gradient_color1: Option<String>,
    /// Segundo color del degradado.
    #[arg(long, global = true)]
    gradient_color2: Option<String>,
    /// Ángulo del degradado lineal (0–360).
    #[arg(long, global = true)]
    angle: Option<f32>,
    /// Desactiva el degradado.
    #[arg(long, global = true)]
    no_gradient: bool,
    /// Zona silenciosa en módulos (0–6).
    #[arg(long, global = true)]
    quiet_zone: Option<u8>,
    /// Corrección de errores: L, M, Q o H.
    #[arg(long, global = true)]
    ecc: Option<String>,
    /// Ruta del logo (PNG, JPEG, WebP o SVG).
    #[arg(long, global = true)]
    logo: Option<PathBuf>,
    /// Tamaño del logo como porcentaje del ancho (10–30).
    #[arg(long, global = true)]
    logo_size: Option<f32>,
    /// Margen despejado alrededor del logo en módulos (0–3).
    #[arg(long, global = true)]
    logo_margin: Option<u8>,
    /// Forma del área despejada: circle, rounded, square, none.
    #[arg(long, global = true)]
    clear_shape: Option<String>,
    /// Añade un fondo detrás del logo.
    #[arg(long, global = true)]
    logo_bg: bool,
    /// Color de fondo del logo.
    #[arg(long, global = true)]
    logo_bg_color: Option<String>,
    /// Recorte del logo: none, circle, rounded.
    #[arg(long, global = true)]
    logo_clip: Option<String>,
}

#[derive(Args, Debug, Clone)]
struct OutputArgs {
    /// Ruta base de salida, sin extensión (por defecto el tipo de contenido).
    #[arg(long, short, global = true)]
    out: Option<PathBuf>,
    /// Formatos a escribir: svg, png o both.
    #[arg(long, global = true, default_value = "both")]
    format: String,
    /// Tamaños PNG separados por comas (por ejemplo 512,1024,2048).
    #[arg(long, global = true, default_value = "1024")]
    sizes: String,
    /// Comprueba con rqrr que el QR se lee.
    #[arg(long, global = true, default_value_t = true, action = clap::ArgAction::Set)]
    verify: bool,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let style = resolve_style(&cli.style)?;
    let format = Format::parse(&cli.output.format)?;
    let sizes = parse_sizes(&cli.output.sizes)?;

    if let Command::Presets = cli.command {
        for preset in qrstyle_core::preset::list_presets()? {
            println!("{}", preset.name);
        }
        return Ok(());
    }

    if let Command::Batch { csv, out_dir } = cli.command {
        return run_batch(&csv, &out_dir, &style, &format, &sizes, cli.output.verify);
    }

    let (content, default_name) = content_from_command(cli.command)?;
    let qr = generate(&content, &style)?;
    report(&qr, cli.output.verify);
    let base = cli
        .output
        .out
        .unwrap_or_else(|| PathBuf::from(default_name));
    write_outputs(&qr, &base, &format, &sizes)?;
    Ok(())
}

fn content_from_command(command: Command) -> Result<(Content, &'static str)> {
    let pair = match command {
        Command::Url { url } => (Content::Url { url }, "qrstyle-url"),
        Command::Text { text } => (Content::Text { text }, "qrstyle-text"),
        Command::Vcard {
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
        } => (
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
            },
            "qrstyle-vcard",
        ),
        Command::Wifi {
            ssid,
            password,
            security,
            hidden,
        } => (
            Content::Wifi {
                ssid,
                password,
                security,
                hidden,
            },
            "qrstyle-wifi",
        ),
        Command::Email { to, subject, body } => {
            (Content::Email { to, subject, body }, "qrstyle-email")
        }
        Command::Phone { number } => (Content::Phone { number }, "qrstyle-phone"),
        Command::Sms { number, message } => (Content::Sms { number, message }, "qrstyle-sms"),
        Command::Whatsapp { number, message } => {
            (Content::Whatsapp { number, message }, "qrstyle-whatsapp")
        }
        Command::Geo { lat, lon } => (Content::Location { lat, lon }, "qrstyle-geo"),
        Command::Event {
            title,
            start,
            end,
            location,
            description,
        } => (
            Content::Event {
                title,
                start,
                end,
                location,
                description,
            },
            "qrstyle-event",
        ),
        Command::Batch { .. } | Command::Presets => unreachable!(),
    };
    Ok(pair)
}

fn resolve_style(args: &StyleArgs) -> Result<Style> {
    let mut style = match &args.preset {
        Some(name) => qrstyle_core::preset::load_preset(name)?,
        None => Style::default(),
    };
    if let Some(value) = &args.shape {
        style.shape = value.parse::<BodyShape>().map_err(anyhow::Error::msg)?;
    }
    if let Some(value) = args.dot_scale {
        style.dot_scale = value;
    }
    if let Some(value) = &args.eye_frame {
        style.eye_frame = value.parse::<EyeFrame>().map_err(anyhow::Error::msg)?;
    }
    if let Some(value) = &args.eye_pupil {
        style.eye_pupil = value.parse::<EyePupil>().map_err(anyhow::Error::msg)?;
    }
    if let Some(value) = &args.body_color {
        style.body_color = value.clone();
    }
    if let Some(value) = &args.eye_frame_color {
        style.eye_frame_color = value.clone();
    }
    if let Some(value) = &args.eye_pupil_color {
        style.eye_pupil_color = value.clone();
    }
    if let Some(value) = &args.bg_color {
        style.bg_color = value.clone();
    }
    if args.transparent_bg {
        style.transparent_bg = true;
    }
    if args.no_gradient {
        style.gradient = None;
    }
    let wants_gradient =
        args.gradient.is_some() || args.gradient_color1.is_some() || args.gradient_color2.is_some();
    if wants_gradient {
        let mut gradient = style.gradient.clone().unwrap_or_default();
        if let Some(kind) = &args.gradient {
            gradient.kind = match kind.to_ascii_lowercase().as_str() {
                "linear" | "lineal" => GradientKind::Linear,
                "radial" => GradientKind::Radial,
                other => bail!("degradado desconocido: {other} (usa linear o radial)"),
            };
        }
        if let Some(value) = &args.gradient_color1 {
            gradient.color1 = value.clone();
        }
        if let Some(value) = &args.gradient_color2 {
            gradient.color2 = value.clone();
        }
        if let Some(value) = args.angle {
            gradient.angle = value;
        }
        if gradient.color1 == gradient.color2 {
            bail!("los dos colores del degradado son iguales");
        }
        style.gradient = Some(gradient);
    }
    if let Some(value) = args.quiet_zone {
        style.quiet_zone = value;
    }
    if let Some(value) = &args.ecc {
        style.ecc = value.parse::<EccLevel>().map_err(anyhow::Error::msg)?;
    }
    if let Some(path) = &args.logo {
        let bytes = std::fs::read(path)
            .with_context(|| format!("no se pudo leer el logo {}", path.display()))?;
        let mime = mime_from_path(path);
        let (data, mime) = qrstyle_core::svg::encode_logo(&bytes, mime)
            .with_context(|| format!("logo inválido: {}", path.display()))?;
        let mut logo = style.logo.take().unwrap_or_default();
        logo.data = data;
        logo.mime = mime;
        style.logo = Some(logo);
    }
    if let Some(logo) = style.logo.as_mut() {
        if let Some(value) = args.logo_size {
            logo.size_pct = value;
        }
        if let Some(value) = args.logo_margin {
            logo.clear_margin = value;
        }
        if let Some(value) = &args.clear_shape {
            logo.clear_shape = value.parse::<ClearShape>().map_err(anyhow::Error::msg)?;
        }
        if args.logo_bg {
            logo.bg_enabled = true;
        }
        if let Some(value) = &args.logo_bg_color {
            logo.bg_color = value.clone();
            logo.bg_enabled = true;
        }
        if let Some(value) = &args.logo_clip {
            logo.clip = value.parse::<LogoClip>().map_err(anyhow::Error::msg)?;
        }
    }
    Ok(style.normalized()?)
}

fn mime_from_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Svg,
    Png,
    Both,
}

impl Format {
    fn parse(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "svg" => Ok(Self::Svg),
            "png" => Ok(Self::Png),
            "both" | "ambos" => Ok(Self::Both),
            other => bail!("formato desconocido: {other} (usa svg, png o both)"),
        }
    }
}

fn parse_sizes(value: &str) -> Result<Vec<u32>> {
    let mut sizes = Vec::new();
    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let size: u32 = part
            .parse()
            .with_context(|| format!("tamaño PNG inválido: {part}"))?;
        if !(16..=8192).contains(&size) {
            bail!("tamaño PNG fuera de rango (16–8192): {size}");
        }
        if !sizes.contains(&size) {
            sizes.push(size);
        }
    }
    if sizes.is_empty() {
        bail!("indica al menos un tamaño PNG");
    }
    Ok(sizes)
}

fn base_without_extension(base: &Path) -> PathBuf {
    let mut base = base.to_path_buf();
    base.set_extension("");
    base
}

fn svg_path(base: &Path) -> PathBuf {
    base_without_extension(base).with_extension("svg")
}

fn png_path(base: &Path, size: u32, multiple: bool) -> PathBuf {
    let base = base_without_extension(base);
    if multiple {
        let name = format!(
            "{}-{size}.png",
            base.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("qrstyle")
        );
        base.with_file_name(name)
    } else {
        base.with_extension("png")
    }
}

fn write_outputs(qr: &GeneratedQr, base: &Path, format: &Format, sizes: &[u32]) -> Result<()> {
    if matches!(format, Format::Svg | Format::Both) {
        let path = svg_path(base);
        qrstyle_core::preset::ensure_parent(&path)?;
        std::fs::write(&path, &qr.svg)
            .with_context(|| format!("no se pudo escribir {}", path.display()))?;
        println!("svg: {}", path.display());
    }
    if matches!(format, Format::Png | Format::Both) {
        for size in sizes {
            let path = png_path(base, *size, sizes.len() > 1);
            qrstyle_core::preset::ensure_parent(&path)?;
            let png = qrstyle_core::raster::render_png(&qr.svg, *size)?;
            std::fs::write(&path, png)
                .with_context(|| format!("no se pudo escribir {}", path.display()))?;
            println!("png: {} ({size}×{size})", path.display());
        }
    }
    Ok(())
}

fn report(qr: &GeneratedQr, do_verify: bool) {
    eprintln!(
        "contenido: {} bytes · versión {} · {}×{} módulos · ECC {}",
        qr.byte_len,
        qr.version,
        qr.width,
        qr.width,
        qr.ecc.id()
    );
    for warning in &qr.warnings {
        let tag = match warning.severity {
            WarningSeverity::Info => "info",
            WarningSeverity::Warning => "aviso",
            WarningSeverity::Error => "error",
        };
        eprintln!("{tag}: {}", warning.message);
    }
    if do_verify {
        let verification = verify(qr);
        if verification.ok {
            eprintln!("verificación: OK — {}", verification.message);
        } else {
            eprintln!("verificación: FALLÓ — {}", verification.message);
            if let Some(cause) = verification.cause {
                eprintln!("  causa probable: {cause}");
            }
        }
    }
}

fn run_batch(
    csv_path: &Path,
    out_dir: &Path,
    style: &Style,
    format: &Format,
    sizes: &[u32],
    do_verify: bool,
) -> Result<()> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(csv_path)
        .with_context(|| format!("no se pudo abrir {}", csv_path.display()))?;
    std::fs::create_dir_all(out_dir)?;
    let mut total = 0usize;
    let mut failures = 0usize;
    for (index, record) in reader.records().enumerate() {
        let record = record.with_context(|| format!("fila {} del CSV", index + 2))?;
        let kind = record.get(0).unwrap_or("").trim();
        let value = record.get(1).unwrap_or("").trim();
        let file = record.get(2).unwrap_or("").trim();
        if kind.is_empty() && value.is_empty() {
            continue;
        }
        if file.is_empty() {
            bail!("fila {}: falta la columna archivo", index + 2);
        }
        let content = content_from_batch(kind, value)
            .with_context(|| format!("fila {} (tipo {kind})", index + 2))?;
        let qr = generate(&content, style)
            .with_context(|| format!("fila {}: no se pudo generar el QR", index + 2))?;
        let base = out_dir.join(file);
        write_outputs(&qr, &base, format, sizes)
            .with_context(|| format!("fila {}: no se pudo escribir la salida", index + 2))?;
        total += 1;
        if do_verify {
            let verification = verify(&qr);
            if verification.ok {
                println!("verificación: OK — {file}");
            } else {
                failures += 1;
                eprintln!("verificación: FALLÓ — {file}: {}", verification.message);
                if let Some(cause) = verification.cause {
                    eprintln!("  causa probable: {cause}");
                }
            }
        }
    }
    eprintln!("lote: {total} QR generados en {}", out_dir.display());
    if failures > 0 {
        bail!("{failures} QR no superaron la verificación");
    }
    Ok(())
}

fn content_from_batch(kind: &str, value: &str) -> Result<Content> {
    let kind = kind.to_ascii_lowercase();
    let parts = |count: usize| -> Vec<String> {
        let mut fields: Vec<String> = value.split('|').map(|s| s.trim().to_string()).collect();
        while fields.len() < count {
            fields.push(String::new());
        }
        fields
    };
    let content = match kind.as_str() {
        "url" => Content::Url {
            url: value.to_string(),
        },
        "text" | "texto" => Content::Text {
            text: value.to_string(),
        },
        "phone" | "tel" | "telefono" | "teléfono" => Content::Phone {
            number: value.to_string(),
        },
        "sms" => {
            let f = parts(2);
            Content::Sms {
                number: f[0].clone(),
                message: f[1].clone(),
            }
        }
        "whatsapp" | "wa" => {
            let f = parts(2);
            Content::Whatsapp {
                number: f[0].clone(),
                message: f[1].clone(),
            }
        }
        "email" | "correo" => {
            let f = parts(3);
            Content::Email {
                to: f[0].clone(),
                subject: f[1].clone(),
                body: f[2].clone(),
            }
        }
        "wifi" => {
            let f = parts(4);
            Content::Wifi {
                ssid: f[0].clone(),
                password: f[1].clone(),
                security: if f[2].is_empty() {
                    "WPA".into()
                } else {
                    f[2].clone()
                },
                hidden: matches!(f[3].to_ascii_lowercase().as_str(), "true" | "1" | "si" | "sí"),
            }
        }
        "geo" | "location" | "ubicacion" | "ubicación" => {
            let f = parts(2);
            Content::Location {
                lat: f[0].clone(),
                lon: f[1].clone(),
            }
        }
        "vcard" | "contacto" => {
            let row: VcardRow = serde_json::from_str(value)
                .context("el contenido vcard debe ser un objeto JSON válido")?;
            Content::Vcard {
                first_name: row.first_name,
                last_name: row.last_name,
                company: row.company,
                job_title: row.job_title,
                mobile: row.mobile,
                work_phone: row.work_phone,
                email: row.email,
                website: row.website,
                street: row.street,
                city: row.city,
                state: row.state,
                postal_code: row.postal_code,
                country: row.country,
                note: row.note,
            }
        }
        "event" | "evento" | "calendar" | "calendario" => {
            let row: EventRow = serde_json::from_str(value)
                .context("el contenido event debe ser un objeto JSON válido")?;
            Content::Event {
                title: row.title,
                start: row.start,
                end: row.end,
                location: row.location,
                description: row.description,
            }
        }
        other => bail!(
            "tipo desconocido: {other}. Usa url, text, phone, sms, whatsapp, email, wifi, geo, vcard o event"
        ),
    };
    Ok(content)
}

/// Fila de vcard para el CSV de lote. Los campos ausentes quedan vacíos.
#[derive(Debug, Default, serde::Deserialize)]
struct VcardRow {
    #[serde(default)]
    first_name: String,
    #[serde(default)]
    last_name: String,
    #[serde(default)]
    company: String,
    #[serde(default)]
    job_title: String,
    #[serde(default)]
    mobile: String,
    #[serde(default)]
    work_phone: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    website: String,
    #[serde(default)]
    street: String,
    #[serde(default)]
    city: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    postal_code: String,
    #[serde(default)]
    country: String,
    #[serde(default)]
    note: String,
}

/// Fila de evento para el CSV de lote. Los campos ausentes quedan vacíos.
#[derive(Debug, Default, serde::Deserialize)]
struct EventRow {
    #[serde(default)]
    title: String,
    #[serde(default)]
    start: String,
    #[serde(default)]
    end: String,
    #[serde(default)]
    location: String,
    #[serde(default)]
    description: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_accepts_partial_vcard_json() {
        let content =
            content_from_batch("vcard", r#"{"type":"vcard","first_name":"Ana"}"#).unwrap();
        match content {
            Content::Vcard {
                first_name,
                last_name,
                ..
            } => {
                assert_eq!(first_name, "Ana");
                assert_eq!(last_name, "");
            }
            other => panic!("se esperaba una vcard, llegó {other:?}"),
        }
    }

    #[test]
    fn batch_accepts_partial_event_json() {
        let content = content_from_batch(
            "event",
            r#"{"title":"Lanzamiento","start":"2026-12-07T18:00:00"}"#,
        )
        .unwrap();
        match content {
            Content::Event {
                title,
                end,
                location,
                ..
            } => {
                assert_eq!(title, "Lanzamiento");
                assert_eq!(end, "");
                assert_eq!(location, "");
            }
            other => panic!("se esperaba un evento, llegó {other:?}"),
        }
    }

    #[test]
    fn batch_splits_pipe_fields() {
        match content_from_batch("email", "a@b.c|Asunto|Cuerpo").unwrap() {
            Content::Email { to, subject, body } => {
                assert_eq!(to, "a@b.c");
                assert_eq!(subject, "Asunto");
                assert_eq!(body, "Cuerpo");
            }
            other => panic!("se esperaba un correo, llegó {other:?}"),
        }

        match content_from_batch("wifi", "Mi red|clave|WPA|true").unwrap() {
            Content::Wifi {
                ssid,
                password,
                security,
                hidden,
            } => {
                assert_eq!(ssid, "Mi red");
                assert_eq!(password, "clave");
                assert_eq!(security, "WPA");
                assert!(hidden);
            }
            other => panic!("se esperaba WiFi, llegó {other:?}"),
        }
    }

    #[test]
    fn batch_rejects_unknown_kind() {
        assert!(content_from_batch("barcode", "123").is_err());
    }
}
