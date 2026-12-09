use base64::Engine as _;
use serde::Serialize;

use crate::color;
use crate::matrix::{self, logo_rect, MatrixInfo};
use crate::style::{
    BodyShape, ClearShape, EccLevel, EyeFrame, EyePupil, Gradient, GradientKind, LogoClip, Style,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Warning {
    pub code: String,
    pub severity: WarningSeverity,
    pub message: String,
}

impl Warning {
    fn new(code: &str, severity: WarningSeverity, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            severity,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GeneratedQr {
    pub svg: String,
    /// Variante del mismo código con el contorno exterior de los ojos cuadrado.
    /// Se usa solo para la verificación con rqrr, que exige esquinas rectas en
    /// los patrones localizadores. No se exporta.
    #[doc(hidden)]
    pub verification_svg: String,
    pub text: String,
    pub version: u8,
    pub width: usize,
    pub byte_len: usize,
    pub ecc: EccLevel,
    pub warnings: Vec<Warning>,
    /// Menor contraste relevante (cuerpo/degradado contra el fondo).
    pub contrast: f32,
    /// Proporción de módulos cubiertos por el área despejada.
    pub clear_ratio: f32,
}

/// Genera el SVG a partir de contenido estructurado.
pub fn generate(content: &crate::content::Content, style: &Style) -> crate::Result<GeneratedQr> {
    let text = content.build()?;
    generate_text(&text, style)
}

/// Genera el SVG a partir de una cadena ya construida.
pub fn generate_text(text: &str, style: &Style) -> crate::Result<GeneratedQr> {
    if text.trim().is_empty() {
        return Err(crate::Error::EmptyContent);
    }
    let style = style.clone().normalized()?;
    let matrix = matrix::build_matrix(text, &style)?;
    let svg = render_svg(&matrix, &style);
    let verification_svg = if style.eye_frame == EyeFrame::Square {
        svg.clone()
    } else {
        let mut canonical = style.clone();
        canonical.eye_frame = EyeFrame::Square;
        render_svg(&matrix, &canonical)
    };
    let (warnings, contrast) = build_warnings(&matrix, &style);
    Ok(GeneratedQr {
        svg,
        verification_svg,
        text: text.to_string(),
        version: matrix.version,
        width: matrix.width,
        byte_len: text.len(),
        ecc: style.effective_ecc(),
        warnings,
        contrast,
        clear_ratio: matrix.clear_ratio(),
    })
}

fn build_warnings(matrix: &MatrixInfo, style: &Style) -> (Vec<Warning>, f32) {
    let mut warnings = Vec::new();
    if matrix.version > 20 {
        warnings.push(Warning::new(
            "version_alta",
            WarningSeverity::Error,
            format!(
                "El contenido requiere versión {} (>20). El QR queda muy denso y puede costar leerlo.",
                matrix.version
            ),
        ));
    }
    if matrix.version >= 10 && matrix.version <= 20 {
        warnings.push(Warning::new(
            "version_media",
            WarningSeverity::Info,
            format!("Versión {}: QR moderadamente denso.", matrix.version),
        ));
    }

    let bg = if style.transparent_bg {
        "#FFFFFF".to_string()
    } else {
        style.bg_color.clone()
    };
    let mut contrast = color::contrast_ratio(&style.body_color, &bg);
    if let Some(Gradient { color1, color2, .. }) = &style.gradient {
        contrast = contrast.min(color::contrast_ratio(color1, &bg));
        contrast = contrast.min(color::contrast_ratio(color2, &bg));
    }
    if contrast < 3.0 {
        warnings.push(Warning::new(
            "contraste_bajo",
            WarningSeverity::Warning,
            format!(
                "Contraste bajo ({:.1}:1). Usa al menos 3:1 entre cuerpo y fondo.",
                contrast
            ),
        ));
    }
    if style.transparent_bg {
        let on_white = color::contrast_ratio(&style.body_color, "#FFFFFF");
        if on_white < 3.0 {
            warnings.push(Warning::new(
                "fondo_transparente",
                WarningSeverity::Warning,
                "Fondo transparente con cuerpo claro: sobre una página blanca el QR puede no leerse.",
            ));
        }
    }
    if style.transparent_bg && style.logo().is_some_and(|logo| logo.bg_enabled) {
        warnings.push(Warning::new(
            "logo_fondo_opaco",
            WarningSeverity::Info,
            "Con fondo transparente se omite el fondo del logo para no dejar un círculo opaco.",
        ));
    }
    if let Some(gradient) = &style.gradient {
        let c1 = color::contrast_ratio(&gradient.color1, &bg);
        let c2 = color::contrast_ratio(&gradient.color2, &bg);
        if c1 < 3.0 || c2 < 3.0 {
            warnings.push(Warning::new(
                "degradado_claro",
                WarningSeverity::Warning,
                "Una parte del degradado tiene poco contraste con el fondo.",
            ));
        }
    }
    if matrix.clear_ratio() > 0.30 {
        warnings.push(Warning::new(
            "logo_grande",
            WarningSeverity::Error,
            format!(
                "El área despejada del logo cubre {:.0}% de los módulos (>30%). El QR puede no leerse.",
                matrix.clear_ratio() * 100.0
            ),
        ));
    }
    if matrix.clear.is_some()
        && style
            .logo()
            .is_some_and(|l| l.clear_shape == ClearShape::None)
    {
        warnings.push(Warning::new(
            "logo_sin_area",
            WarningSeverity::Warning,
            "El logo se dibuja encima de los módulos sin área despejada.",
        ));
    }
    if style.quiet_zone < 2 {
        warnings.push(Warning::new(
            "quiet_zone",
            WarningSeverity::Info,
            "Una zona silenciosa de 2 módulos o más mejora la lectura.",
        ));
    }
    if style.logo().is_some() && style.ecc != EccLevel::H {
        warnings.push(Warning::new(
            "ecc_forzado",
            WarningSeverity::Info,
            "Se forzó corrección de errores H por el logo.",
        ));
    }
    (warnings, contrast)
}

fn n(value: f32) -> String {
    let mut s = format!("{value:.3}");
    while s.contains('.') && s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

fn render_svg(matrix: &MatrixInfo, style: &Style) -> String {
    let quiet = style.quiet_zone as f32;
    let total = matrix.width as f32 + quiet * 2.0;
    let body_fill = if style.gradient.is_some() {
        "url(#bodyGradient)".to_string()
    } else {
        style.body_color.clone()
    };
    let mut out = String::with_capacity(64 * 1024);
    out.push_str(&format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" shape-rendering=\"geometricPrecision\">\n",
        n(total * 10.0),
        n(total * 10.0),
        n(total),
        n(total)
    ));
    out.push_str("<defs>\n");
    if let Some(gradient) = &style.gradient {
        out.push_str(&gradient_def(gradient));
    }
    if let Some(logo) = style.logo() {
        if logo.clip != LogoClip::None {
            out.push_str(&logo_clip_def(logo, matrix.width));
        }
    }
    out.push_str("</defs>\n");

    if !style.transparent_bg {
        out.push_str(&format!(
            "<rect width=\"{}\" height=\"{}\" fill=\"{}\"/>\n",
            n(total),
            n(total),
            style.bg_color
        ));
    }

    out.push_str(&format!(
        "<g fill=\"{body_fill}\" transform=\"translate({} {})\">\n",
        n(quiet),
        n(quiet)
    ));
    out.push_str(&render_body(matrix, style));
    out.push_str("</g>\n");

    out.push_str("<g>\n");
    for eye in matrix.eyes {
        let x = eye.x + style.quiet_zone as usize;
        let y = eye.y + style.quiet_zone as usize;
        out.push_str(&format!(
            "<path d=\"{}\" fill-rule=\"evenodd\" fill=\"{}\"/>\n",
            eye_frame_path(style.eye_frame, x as f32, y as f32),
            style.effective_frame_color()
        ));
        out.push_str(&format!(
            "<path d=\"{}\" fill-rule=\"evenodd\" fill=\"{}\"/>\n",
            eye_pupil_path(style.eye_pupil, x as f32 + 2.0, y as f32 + 2.0),
            style.effective_pupil_color()
        ));
    }
    out.push_str("</g>\n");

    if let Some(logo) = style.logo() {
        out.push_str(&render_logo(
            logo,
            matrix.width,
            style.quiet_zone as f32,
            !style.transparent_bg,
        ));
    }
    out.push_str("</svg>\n");
    out
}

pub(crate) fn gradient_def(gradient: &Gradient) -> String {
    match gradient.kind {
        GradientKind::Linear => {
            let radians = gradient.angle.to_radians();
            let dx = radians.cos() * 0.5;
            let dy = radians.sin() * 0.5;
            format!(
                "<linearGradient id=\"bodyGradient\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">\n<stop offset=\"0%\" stop-color=\"{}\"/>\n<stop offset=\"100%\" stop-color=\"{}\"/>\n</linearGradient>\n",
                n(0.5 - dx),
                n(0.5 - dy),
                n(0.5 + dx),
                n(0.5 + dy),
                gradient.color1,
                gradient.color2
            )
        }
        GradientKind::Radial => format!(
            "<radialGradient id=\"bodyGradient\" cx=\"50%\" cy=\"50%\" r=\"65%\">\n<stop offset=\"0%\" stop-color=\"{}\"/>\n<stop offset=\"100%\" stop-color=\"{}\"/>\n</radialGradient>\n",
            gradient.color1, gradient.color2
        ),
    }
}

pub(crate) fn render_body(matrix: &MatrixInfo, style: &Style) -> String {
    let w = matrix.width;
    let mut out = String::new();
    match style.shape {
        BodyShape::Square => {
            for y in 0..w {
                for x in 0..w {
                    if matrix.is_active(x, y) {
                        out.push_str(&format!(
                            "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\"/>\n"
                        ));
                    }
                }
            }
        }
        BodyShape::Dots => {
            let r = style.dot_scale.clamp(0.6, 1.0) / 2.0;
            for y in 0..w {
                for x in 0..w {
                    if matrix.is_active(x, y) {
                        out.push_str(&format!(
                            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>\n",
                            n(x as f32 + 0.5),
                            n(y as f32 + 0.5),
                            n(r)
                        ));
                    }
                }
            }
        }
        BodyShape::Diamond => {
            for y in 0..w {
                for x in 0..w {
                    if matrix.is_active(x, y) {
                        let (x, y) = (x as f32, y as f32);
                        out.push_str(&format!(
                            "<path d=\"M{} {} L{} {} L{} {} L{} {} Z\"/>\n",
                            n(x + 0.5),
                            n(y),
                            n(x + 1.0),
                            n(y + 0.5),
                            n(x + 0.5),
                            n(y + 1.0),
                            n(x),
                            n(y + 0.5)
                        ));
                    }
                }
            }
        }
        BodyShape::CutCorners => {
            let c = 0.3;
            for y in 0..w {
                for x in 0..w {
                    if matrix.is_active(x, y) {
                        let (x, y) = (x as f32, y as f32);
                        out.push_str(&format!(
                            "<path d=\"M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z\"/>\n",
                            n(x + c),
                            n(y),
                            n(x + 1.0),
                            n(y),
                            n(x + 1.0),
                            n(y + 1.0 - c),
                            n(x + 1.0 - c),
                            n(y + 1.0),
                            n(x),
                            n(y + 1.0),
                            n(x),
                            n(y + c)
                        ));
                    }
                }
            }
        }
        BodyShape::BarsHorizontal => {
            for y in 0..w {
                let mut x = 0;
                while x < w {
                    if !matrix.is_active(x, y) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < w && matrix.is_active(x, y) {
                        x += 1;
                    }
                    let len = x - start;
                    out.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"1\" rx=\"0.5\"/>\n",
                        start, y, len
                    ));
                }
            }
        }
        BodyShape::BarsVertical => {
            for x in 0..w {
                let mut y = 0;
                while y < w {
                    if !matrix.is_active(x, y) {
                        y += 1;
                        continue;
                    }
                    let start = y;
                    while y < w && matrix.is_active(x, y) {
                        y += 1;
                    }
                    let len = y - start;
                    out.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"1\" height=\"{}\" rx=\"0.5\"/>\n",
                        x, start, len
                    ));
                }
            }
        }
        BodyShape::Connected | BodyShape::Liquid => {
            for y in 0..w {
                for x in 0..w {
                    if !matrix.is_active(x, y) {
                        continue;
                    }
                    let mask = matrix.neighbors(x, y);
                    let r = 0.5;
                    let tl = if mask & (matrix::N | matrix::W) == 0 {
                        r
                    } else {
                        0.0
                    };
                    let tr = if mask & (matrix::N | matrix::E) == 0 {
                        r
                    } else {
                        0.0
                    };
                    let br = if mask & (matrix::S | matrix::E) == 0 {
                        r
                    } else {
                        0.0
                    };
                    let bl = if mask & (matrix::S | matrix::W) == 0 {
                        r
                    } else {
                        0.0
                    };
                    out.push_str("<path d=\"");
                    out.push_str(&module_path(x as f32, y as f32, tl, tr, br, bl));
                    out.push_str("\"/>\n");
                }
            }
            if style.shape == BodyShape::Liquid {
                for y in 0..w.saturating_sub(1) {
                    for x in 0..w.saturating_sub(1) {
                        let nw = matrix.is_active(x, y);
                        let ne = matrix.is_active(x + 1, y);
                        let sw = matrix.is_active(x, y + 1);
                        let se = matrix.is_active(x + 1, y + 1);
                        if (nw && se && !ne && !sw) || (ne && sw && !nw && !se) {
                            out.push_str(&format!(
                                "<circle cx=\"{}\" cy=\"{}\" r=\"0.42\"/>\n",
                                n(x as f32 + 1.0),
                                n(y as f32 + 1.0)
                            ));
                        }
                    }
                }
            }
        }
    }
    out
}

fn module_path(x: f32, y: f32, tl: f32, tr: f32, br: f32, bl: f32) -> String {
    let mut d = String::new();
    d.push_str(&format!("M{} {}", n(x + tl), n(y)));
    d.push_str(&format!(" L{} {}", n(x + 1.0 - tr), n(y)));
    if tr > 0.0 {
        d.push_str(&format!(
            " Q{} {} {} {}",
            n(x + 1.0),
            n(y),
            n(x + 1.0),
            n(y + tr)
        ));
    }
    d.push_str(&format!(" L{} {}", n(x + 1.0), n(y + 1.0 - br)));
    if br > 0.0 {
        d.push_str(&format!(
            " Q{} {} {} {}",
            n(x + 1.0),
            n(y + 1.0),
            n(x + 1.0 - br),
            n(y + 1.0)
        ));
    }
    d.push_str(&format!(" L{} {}", n(x + bl), n(y + 1.0)));
    if bl > 0.0 {
        d.push_str(&format!(
            " Q{} {} {} {}",
            n(x),
            n(y + 1.0),
            n(x),
            n(y + 1.0 - bl)
        ));
    }
    d.push_str(&format!(" L{} {}", n(x), n(y + tl)));
    if tl > 0.0 {
        d.push_str(&format!(" Q{} {} {} {}", n(x), n(y), n(x + tl), n(y)));
    }
    d.push_str(" Z");
    d
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> String {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return format!(
            "M{} {} L{} {} L{} {} L{} {} Z",
            n(x),
            n(y),
            n(x + w),
            n(y),
            n(x + w),
            n(y + h),
            n(x),
            n(y + h)
        );
    }
    format!(
        "M{} {} L{} {} Q{} {} {} {} L{} {} Q{} {} {} {} L{} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z",
        n(x + r),
        n(y),
        n(x + w - r),
        n(y),
        n(x + w),
        n(y),
        n(x + w),
        n(y + r),
        n(x + w),
        n(y + h - r),
        n(x + w),
        n(y + h),
        n(x + w - r),
        n(y + h),
        n(x + r),
        n(y + h),
        n(x),
        n(y + h),
        n(x),
        n(y + h - r),
        n(x),
        n(y + r),
        n(x),
        n(y),
        n(x + r),
        n(y)
    )
}

fn circle_path(cx: f32, cy: f32, r: f32) -> String {
    format!(
        "M{} {} A{} {} 0 1 0 {} {} A{} {} 0 1 0 {} {} Z",
        n(cx - r),
        n(cy),
        n(r),
        n(r),
        n(cx + r),
        n(cy),
        n(r),
        n(r),
        n(cx - r),
        n(cy)
    )
}

pub(crate) fn eye_frame_path(frame: EyeFrame, x: f32, y: f32) -> String {
    let outer_rect = |r: f32| rounded_rect_path(x, y, 7.0, 7.0, r);
    let inner_rect = |r: f32| rounded_rect_path(x + 1.0, y + 1.0, 5.0, 5.0, r);
    match frame {
        EyeFrame::Square => format!("{} {}", outer_rect(0.0), inner_rect(0.0)),
        EyeFrame::Rounded => format!("{} {}", outer_rect(1.6), inner_rect(1.0)),
        EyeFrame::Circle => format!(
            "{} {}",
            circle_path(x + 3.5, y + 3.5, 3.5),
            circle_path(x + 3.5, y + 3.5, 2.5)
        ),
        EyeFrame::LeafTr => format!(
            "{} {}",
            leaf_rect_path(x, y, 7.0, 7.0, 3.5, Corner::Tr),
            leaf_rect_path(x + 1.0, y + 1.0, 5.0, 5.0, 2.5, Corner::Tr)
        ),
        EyeFrame::LeafTl => format!(
            "{} {}",
            leaf_rect_path(x, y, 7.0, 7.0, 3.5, Corner::Tl),
            leaf_rect_path(x + 1.0, y + 1.0, 5.0, 5.0, 2.5, Corner::Tl)
        ),
        EyeFrame::LeafBr => format!(
            "{} {}",
            leaf_rect_path(x, y, 7.0, 7.0, 3.5, Corner::Br),
            leaf_rect_path(x + 1.0, y + 1.0, 5.0, 5.0, 2.5, Corner::Br)
        ),
        EyeFrame::LeafBl => format!(
            "{} {}",
            leaf_rect_path(x, y, 7.0, 7.0, 3.5, Corner::Bl),
            leaf_rect_path(x + 1.0, y + 1.0, 5.0, 5.0, 2.5, Corner::Bl)
        ),
        EyeFrame::SquareHole => format!(
            "{} {}",
            rounded_rect_path(x, y, 7.0, 7.0, 0.0),
            circle_path(x + 3.5, y + 3.5, 2.5)
        ),
    }
}

enum Corner {
    Tl,
    Tr,
    Br,
    Bl,
}

/// Rectángulo con una sola esquina redondeada.
fn leaf_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32, corner: Corner) -> String {
    match corner {
        Corner::Tr => format!(
            "M{} {} L{} {} Q{} {} {} {} L{} {} L{} {} L{} {} Z",
            n(x),
            n(y),
            n(x + w - r),
            n(y),
            n(x + w),
            n(y),
            n(x + w),
            n(y + r),
            n(x + w),
            n(y + h),
            n(x),
            n(y + h),
            n(x),
            n(y)
        ),
        Corner::Tl => format!(
            "M{} {} Q{} {} {} {} L{} {} L{} {} L{} {} L{} {} Z",
            n(x + r),
            n(y),
            n(x),
            n(y),
            n(x),
            n(y + r),
            n(x),
            n(y + h),
            n(x + w),
            n(y + h),
            n(x + w),
            n(y),
            n(x + r),
            n(y)
        ),
        Corner::Br => format!(
            "M{} {} L{} {} L{} {} Q{} {} {} {} L{} {} L{} {} Z",
            n(x),
            n(y),
            n(x + w),
            n(y),
            n(x + w),
            n(y + h - r),
            n(x + w),
            n(y + h),
            n(x + w - r),
            n(y + h),
            n(x),
            n(y + h),
            n(x),
            n(y)
        ),
        Corner::Bl => format!(
            "M{} {} L{} {} L{} {} L{} {} Q{} {} {} {} L{} {} Z",
            n(x),
            n(y),
            n(x + w),
            n(y),
            n(x + w),
            n(y + h),
            n(x + r),
            n(y + h),
            n(x),
            n(y + h),
            n(x),
            n(y + h - r),
            n(x),
            n(y)
        ),
    }
}

pub(crate) fn eye_pupil_path(pupil: EyePupil, x: f32, y: f32) -> String {
    match pupil {
        EyePupil::Square => rounded_rect_path(x, y, 3.0, 3.0, 0.0),
        EyePupil::Rounded => rounded_rect_path(x, y, 3.0, 3.0, 0.8),
        EyePupil::Circle => circle_path(x + 1.5, y + 1.5, 1.5),
        EyePupil::Diamond => format!(
            "M{} {} L{} {} L{} {} L{} {} Z",
            n(x + 1.5),
            n(y),
            n(x + 3.0),
            n(y + 1.5),
            n(x + 1.5),
            n(y + 3.0),
            n(x),
            n(y + 1.5)
        ),
        EyePupil::Leaf => leaf_rect_path(x, y, 3.0, 3.0, 1.5, Corner::Tr),
    }
}

pub(crate) fn logo_clip_def(logo: &crate::style::Logo, width: usize) -> String {
    let (x, y, size) = logo_rect(logo, width);
    match logo.clip {
        LogoClip::None => String::new(),
        LogoClip::Circle => format!(
            "<clipPath id=\"logoClip\"><circle cx=\"{}\" cy=\"{}\" r=\"{}\"/></clipPath>\n",
            n(x + size / 2.0),
            n(y + size / 2.0),
            n(size / 2.0)
        ),
        LogoClip::Rounded => format!(
            "<clipPath id=\"logoClip\">{}</clipPath>\n",
            rounded_rect_path(x, y, size, size, size * 0.2)
        ),
    }
}

pub(crate) fn render_logo(
    logo: &crate::style::Logo,
    width: usize,
    quiet: f32,
    draw_background: bool,
) -> String {
    let (x, y, size) = logo_rect(logo, width);
    let (x, y) = (x + quiet, y + quiet);
    let mut out = String::new();
    out.push_str("<g>\n");
    if logo.bg_enabled && draw_background {
        let bg_shape = match logo.clip {
            LogoClip::Circle => circle_path(x + size / 2.0, y + size / 2.0, size / 2.0),
            LogoClip::Rounded => rounded_rect_path(x, y, size, size, size * 0.2),
            LogoClip::None => match logo.clear_shape {
                ClearShape::Circle => circle_path(x + size / 2.0, y + size / 2.0, size / 2.0),
                ClearShape::Rounded => rounded_rect_path(x, y, size, size, size * 0.18),
                _ => rounded_rect_path(x, y, size, size, 0.0),
            },
        };
        out.push_str(&format!(
            "<path d=\"{}\" fill=\"{}\"/>\n",
            bg_shape, logo.bg_color
        ));
    }
    let clip = match logo.clip {
        LogoClip::None => "",
        _ => " clip-path=\"url(#logoClip)\"",
    };
    out.push_str(&format!(
        "<image href=\"{}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid meet\"{} />\n",
        logo.data,
        n(x),
        n(y),
        n(size),
        n(size),
        clip
    ));
    out.push_str("</g>\n");
    out
}

const ALLOWED_MIME: [&str; 4] = ["image/png", "image/jpeg", "image/svg+xml", "image/webp"];

/// Valida y normaliza un logo a un data URI base64. Los SVG se sanean y se
/// rechazan si contienen scripts o referencias externas.
pub fn sanitize_logo_data(data: &str, mime: &str) -> crate::Result<(String, String)> {
    let trimmed = data.trim();
    if trimmed.is_empty() {
        return Err(crate::Error::InvalidLogo("el archivo está vacío".into()));
    }

    let (mime, payload, is_base64) = if let Some(rest) = trimmed.strip_prefix("data:") {
        let Some((header, payload)) = rest.split_once(',') else {
            return Err(crate::Error::InvalidLogo(
                "data URI mal formado (falta la coma)".into(),
            ));
        };
        let mut parts = header.split(';');
        let mime = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        let is_base64 = parts.any(|p| p.eq_ignore_ascii_case("base64"));
        (mime, payload.trim().to_string(), is_base64)
    } else if trimmed.starts_with('<') {
        ("image/svg+xml".to_string(), trimmed.to_string(), false)
    } else {
        let mime = normalize_mime(mime);
        (mime, trimmed.to_string(), true)
    };

    if !ALLOWED_MIME.contains(&mime.as_str()) {
        return Err(crate::Error::InvalidLogo(format!(
            "tipo no soportado: {mime}. Usa PNG, JPEG, WebP o SVG."
        )));
    }

    let bytes = if is_base64 {
        let cleaned: String = payload.chars().filter(|c| !c.is_whitespace()).collect();
        base64::engine::general_purpose::STANDARD
            .decode(cleaned.as_bytes())
            .map_err(|_| crate::Error::InvalidLogo("base64 inválido".into()))?
    } else if mime == "image/svg+xml" {
        payload.as_bytes().to_vec()
    } else {
        return Err(crate::Error::InvalidLogo(
            "el data URI debe estar en base64".into(),
        ));
    };

    if mime == "image/svg+xml" {
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| crate::Error::InvalidLogo("SVG no es UTF-8 válido".into()))?;
        sanitize_svg(text)?;
    }

    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok((format!("data:{mime};base64,{encoded}"), mime))
}

/// Convierte bytes de imagen en un data URI saneado. `mime` se deduce del
/// archivo (por ejemplo `image/png`); los SVG se validan.
pub fn encode_logo(bytes: &[u8], mime: &str) -> crate::Result<(String, String)> {
    let mime = normalize_mime(mime);
    if !ALLOWED_MIME.contains(&mime.as_str()) {
        return Err(crate::Error::InvalidLogo(format!(
            "tipo no soportado: {mime}. Usa PNG, JPEG, WebP o SVG."
        )));
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    sanitize_logo_data(&format!("data:{mime};base64,{encoded}"), &mime)
}

fn normalize_mime(mime: &str) -> String {
    let mime = mime.trim().to_ascii_lowercase();
    match mime.as_str() {
        "image/jpg" | "image/pjpeg" => "image/jpeg".into(),
        "image/svg" => "image/svg+xml".into(),
        _ => mime,
    }
}

/// Saneador deliberadamente conservador para SVG de logo.
pub fn sanitize_svg(svg: &str) -> crate::Result<()> {
    let lower = svg.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(crate::Error::InvalidLogo("el SVG no contiene <svg>".into()));
    }
    let forbidden = [
        "<script",
        "</script",
        "<foreignobject",
        "<!doctype",
        "<!entity",
        "javascript:",
        "data:text/html",
        "@import",
        "expression(",
    ];
    for needle in forbidden {
        if lower.contains(needle) {
            return Err(crate::Error::InvalidLogo(format!(
                "el SVG contiene contenido no permitido ({needle})"
            )));
        }
    }
    for event in [
        "onload",
        "onerror",
        "onclick",
        "onmouseover",
        "onmouseenter",
        "onfocus",
        "onbegin",
        "onend",
        "onrepeat",
        "onanimationstart",
    ] {
        if lower.contains(&format!("{event}=")) || lower.contains(&format!("{event} =")) {
            return Err(crate::Error::InvalidLogo(
                "el SVG contiene manejadores de eventos".into(),
            ));
        }
    }
    for attr in ["xlink:href", "href", "src"] {
        let mut search = lower.as_str();
        while let Some(ix) = search.find(attr) {
            let after = &search[ix + attr.len()..];
            let after = after.trim_start();
            let after = after.strip_prefix('=').unwrap_or("").trim_start();
            let value = after
                .strip_prefix('"')
                .and_then(|s| s.split('"').next())
                .or_else(|| after.strip_prefix('\'').and_then(|s| s.split('\'').next()));
            if let Some(value) = value {
                let value = value.trim().to_ascii_lowercase();
                if !(value.starts_with('#') || value.starts_with("data:image/")) {
                    return Err(crate::Error::InvalidLogo(
                        "el SVG referencia un recurso externo".into(),
                    ));
                }
            }
            search = &search[ix + attr.len()..];
        }
    }
    if lower.contains("url(http") || lower.contains("url('http") || lower.contains("url(\"http") {
        return Err(crate::Error::InvalidLogo(
            "el SVG referencia un recurso externo".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Content;

    #[test]
    fn produces_valid_svg_with_quiet_zone() {
        let qr = generate(
            &Content::Url {
                url: "https://soul23.mx".into(),
            },
            &Style::default(),
        )
        .unwrap();
        assert!(qr.svg.starts_with("<?xml"));
        assert!(qr.svg.contains("<svg"));
        assert!(qr.svg.contains("</svg>"));
        let total = qr.width as f32 + 4.0;
        assert!(qr.svg.contains(&format!("viewBox=\"0 0 {total} {total}\"")));
        assert_eq!(qr.ecc, EccLevel::M);
    }

    #[test]
    fn logo_forces_h_and_adds_image() {
        let style = Style {
            logo: Some(crate::style::Logo {
                data: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==".into(),
                mime: "image/png".into(),
                clip: LogoClip::Circle,
                bg_enabled: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        let qr = generate(
            &Content::Text {
                text: "hola".into(),
            },
            &style,
        )
        .unwrap();
        assert_eq!(qr.ecc, EccLevel::H);
        assert!(qr.svg.contains("<image href=\"data:image/png;base64,"));
        assert!(qr.svg.contains("clipPath"));
    }

    #[test]
    fn transparent_qr_omits_logo_background_even_with_gradient() {
        let style = Style {
            transparent_bg: true,
            gradient: Some(Gradient {
                color1: "#4F46E5".into(),
                color2: "#EC4899".into(),
                ..Default::default()
            }),
            logo: Some(crate::style::Logo {
                data: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==".into(),
                mime: "image/png".into(),
                bg_enabled: true,
                bg_color: "#FFFFFF".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let qr = generate(
            &Content::Text {
                text: "transparente".into(),
            },
            &style,
        )
        .unwrap();
        assert!(!qr.svg.contains("fill=\"#FFFFFF\""));
        assert!(qr.svg.contains("<image href=\"data:image/png;base64,"));
        assert!(qr.warnings.iter().any(|w| w.code == "logo_fondo_opaco"));
    }

    #[test]
    fn rejects_script_logo() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#;
        assert!(sanitize_logo_data(svg, "image/svg+xml").is_err());
    }

    #[test]
    fn rejects_external_ref_logo() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.com/a.png"/></svg>"#;
        assert!(sanitize_logo_data(svg, "image/svg+xml").is_err());
    }

    #[test]
    fn accepts_safe_svg_logo() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#0088cc"/></svg>"##;
        let (uri, mime) = sanitize_logo_data(svg, "image/svg+xml").unwrap();
        assert_eq!(mime, "image/svg+xml");
        assert!(uri.starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn shape_snapshot_outputs_differ() {
        let mut seen = Vec::new();
        for shape in BodyShape::ALL {
            let style = Style {
                shape,
                logo: None,
                ..Default::default()
            };
            let qr = generate(
                &Content::Text {
                    text: "snapshot".into(),
                },
                &style,
            )
            .unwrap();
            assert!(!seen.contains(&qr.svg), "forma repetida: {shape:?}");
            seen.push(qr.svg);
        }
        assert_eq!(seen.len(), 8);
    }
}
