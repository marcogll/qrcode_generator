//! Miniaturas SVG para los selectores visuales de la interfaz.
//
// La vista previa real y las exportaciones usan `crate::svg`; estas
// miniaturas reutilizan los mismos primitivos de dibujo para que la interfaz
// muestre exactamente la misma geometría que se va a generar.

use crate::matrix::{clear_region, MatrixInfo};
use crate::style::{BodyShape, ClearShape, EyeFrame, EyePupil, Gradient, Logo, LogoClip, Style};
use crate::svg::{
    eye_frame_path, eye_pupil_path, gradient_def, logo_clip_def, render_body, render_logo,
};

/// Patrón de muestra con módulos aislados, parejas y bloques para que las
/// distintas formas del cuerpo se distingan bien.
const SAMPLE: [&str; 7] = [
    "##.#.##", //
    "#..##.#", //
    ".#####.", //
    "##.#.##", //
    ".#####.", //
    "#.....#", //
    "##.#.##", //
];

/// Logo de muestra incrustado, solo para las miniaturas de recorte y área
/// despejada. Evita duplicar el logo real del usuario en cada miniatura.
const PLACEHOLDER_LOGO: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI2NCIgaGVpZ2h0PSI2NCIgdmlld0JveD0iMCAwIDY0IDY0Ij4KPGRlZnM+PGxpbmVhckdyYWRpZW50IGlkPSJnIiB4MT0iMCIgeTE9IjAiIHgyPSIxIiB5Mj0iMSI+PHN0b3Agb2Zmc2V0PSIwIiBzdG9wLWNvbG9yPSIjN0MzQUVEIi8+PHN0b3Agb2Zmc2V0PSIxIiBzdG9wLWNvbG9yPSIjRUM0ODk5Ii8+PC9saW5lYXJHcmFkaWVudD48L2RlZnM+CjxyZWN0IHdpZHRoPSI2NCIgaGVpZ2h0PSI2NCIgcng9IjE2IiBmaWxsPSJ1cmwoI2cpIi8+CjxjaXJjbGUgY3g9IjIyIiBjeT0iMjMiIHI9IjciIGZpbGw9IiNGRkZGRkYiIG9wYWNpdHk9IjAuOTIiLz4KPHBhdGggZD0iTTggNTIgTDI2IDMwIEw0MCA0NiBMNDggMzggTDU4IDUyIFoiIGZpbGw9IiNGRkZGRkYiIG9wYWNpdHk9IjAuOSIvPgo8L3N2Zz4K";

const LOGO_GRID: usize = 12;

fn header(view: f32) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"96\" height=\"96\" viewBox=\"0 0 {} {}\" shape-rendering=\"geometricPrecision\">",
        view, view
    )
}

fn sample_matrix() -> MatrixInfo {
    let width = SAMPLE[0].len();
    let active = SAMPLE
        .iter()
        .flat_map(|row| row.chars().map(|cell| cell == '#'))
        .collect();
    MatrixInfo {
        width,
        version: 1,
        active,
        original: Vec::new(),
        eyes: [crate::matrix::EyeRect {
            x: 0,
            y: 0,
            size: 0,
        }; 3],
        clear: None,
        cleared_count: 0,
        dark_cleared: 0,
        data_modules: 0,
    }
}

fn sample_style(shape: BodyShape, dot_scale: f32) -> Style {
    Style {
        shape,
        dot_scale,
        ..Style::default()
    }
}

/// Muestra la forma del cuerpo sobre fondo transparente.
pub fn body_svg(shape: BodyShape, dot_scale: f32, fill: &str) -> String {
    let matrix = sample_matrix();
    let body = render_body(&matrix, &sample_style(shape, dot_scale));
    format!(
        "{}<g fill=\"{}\" transform=\"translate(0.5 0.5)\">{}</g></svg>",
        header(8.0),
        fill,
        body
    )
}

/// Muestra del cuerpo con el degradado activo.
pub fn gradient_body_svg(shape: BodyShape, dot_scale: f32, gradient: &Gradient) -> String {
    let matrix = sample_matrix();
    let body = render_body(&matrix, &sample_style(shape, dot_scale));
    format!(
        "{}<defs>{}</defs><g fill=\"url(#bodyGradient)\" transform=\"translate(0.5 0.5)\">{}</g></svg>",
        header(8.0),
        gradient_def(gradient),
        body
    )
}

/// Muestra un ojo completo (marco + pupila) a tamaño ampliado.
pub fn eye_svg(frame: EyeFrame, pupil: EyePupil, frame_fill: &str, pupil_fill: &str) -> String {
    format!(
        "{}<path d=\"{}\" fill-rule=\"evenodd\" fill=\"{}\"/><path d=\"{}\" fill-rule=\"evenodd\" fill=\"{}\"/></svg>",
        header(7.0),
        eye_frame_path(frame, 0.0, 0.0),
        frame_fill,
        eye_pupil_path(pupil, 2.0, 2.0),
        pupil_fill
    )
}

fn placeholder_logo(clear: ClearShape, clip: LogoClip) -> Logo {
    Logo {
        data: PLACEHOLDER_LOGO.to_string(),
        mime: "image/svg+xml".into(),
        size_pct: 26.0,
        clear_margin: 1,
        clear_shape: clear,
        bg_enabled: false,
        bg_color: "#FFFFFF".into(),
        clip,
    }
}

/// Muestra un mosaico de módulos con el área despejada y el logo de ejemplo,
/// para elegir la forma del hueco y el recorte.
pub fn logo_svg(clear: ClearShape, clip: LogoClip, fill: &str) -> String {
    let logo = placeholder_logo(clear, clip);
    let region = clear_region(&logo, LOGO_GRID);
    let mut out = header(LOGO_GRID as f32);
    out.push_str("<defs>");
    if clip != LogoClip::None {
        out.push_str(&logo_clip_def(&logo, LOGO_GRID));
    }
    out.push_str("</defs>");
    out.push_str(&format!("<g fill=\"{}\">", fill));
    for y in 0..LOGO_GRID {
        for x in 0..LOGO_GRID {
            let cx = x as f32 + 0.5;
            let cy = y as f32 + 0.5;
            if region
                .as_ref()
                .is_some_and(|region| region.contains(cx, cy))
            {
                continue;
            }
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"0.72\" height=\"0.72\" rx=\"0.18\"/>",
                x as f32 + 0.14,
                y as f32 + 0.14
            ));
        }
    }
    out.push_str("</g>");
    out.push_str(&render_logo(&logo, LOGO_GRID, 0.0, true));
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::GradientKind;

    #[test]
    fn every_body_shape_renders() {
        for shape in BodyShape::ALL {
            let svg = body_svg(shape, 0.9, "#123456");
            assert!(svg.starts_with("<svg"), "{shape:?}");
            assert!(svg.contains("fill=\"#123456\""), "{shape:?}");
            assert!(svg.contains("<rect") || svg.contains("<circle") || svg.contains("<path"));
        }
    }

    #[test]
    fn every_frame_and_pupil_renders() {
        for frame in EyeFrame::ALL {
            assert!(eye_svg(frame, EyePupil::Circle, "#000000", "#FFFFFF").contains("<path"));
        }
        for pupil in EyePupil::ALL {
            assert!(eye_svg(EyeFrame::Square, pupil, "#000000", "#FFFFFF").contains("<path"));
        }
    }

    #[test]
    fn gradient_preview_uses_requested_kind() {
        let mut gradient = Gradient::default();
        gradient.kind = GradientKind::Radial;
        assert!(gradient_body_svg(BodyShape::Dots, 1.0, &gradient).contains("radialGradient"));
        gradient.kind = GradientKind::Linear;
        assert!(gradient_body_svg(BodyShape::Dots, 1.0, &gradient).contains("linearGradient"));
    }

    #[test]
    fn logo_preview_shows_clear_and_clip() {
        let svg = logo_svg(ClearShape::Circle, LogoClip::Rounded, "#0088CC");
        assert!(svg.contains("<image"));
        assert!(svg.contains("clipPath"));
        let open = logo_svg(ClearShape::None, LogoClip::None, "#0088CC");
        assert!(!open.contains("clipPath"));
    }
}
