use serde::Serialize;

use crate::GeneratedQr;
use resvg::tiny_skia;

#[derive(Debug, Clone, Serialize)]
pub struct Verification {
    pub ok: bool,
    pub decoded: Option<String>,
    /// Mensaje legible en español.
    pub message: String,
    /// Causa probable cuando falla.
    pub cause: Option<String>,
    /// Aclaración cuando rqrr necesita el contorno canónico de los ojos.
    pub note: Option<String>,
    pub size: u32,
}

/// Rasteriza el SVG a PNG. Si `background_white` es true se compone sobre
/// blanco (útil para verificar fondos transparentes como los vería un lector).
pub fn render_png(svg: &str, size: u32) -> crate::Result<Vec<u8>> {
    render_png_with_background(svg, size, false)
}

pub fn render_png_with_background(
    svg: &str,
    size: u32,
    background_white: bool,
) -> crate::Result<Vec<u8>> {
    let size = size.clamp(16, 8192);
    let options = usvg::Options::default();
    let resolvers = usvg::Resolvers::default();
    let tree = usvg::Tree::from_str(svg, &options, &resolvers)
        .map_err(|e| crate::Error::Raster(e.to_string()))?;
    let source = tree.size();
    if source.width() <= 0.0 || source.height() <= 0.0 {
        return Err(crate::Error::Raster("SVG sin dimensiones".into()));
    }
    let scale_x = size as f32 / source.width();
    let scale_y = size as f32 / source.height();
    let mut pixmap = tiny_skia::Pixmap::new(size, size)
        .ok_or_else(|| crate::Error::Raster("no se pudo crear el lienzo".into()))?;
    if background_white {
        pixmap.fill(tiny_skia::Color::WHITE);
    }
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|e| crate::Error::Raster(e.to_string()))
}

/// Rasteriza y decodifica el QR con `rqrr`.
pub fn verify_svg(svg: &str, expected: &str, size: u32) -> Verification {
    let png = match render_png_with_background(svg, size, true) {
        Ok(png) => png,
        Err(err) => {
            return Verification {
                ok: false,
                decoded: None,
                message: "No se pudo rasterizar el SVG.".into(),
                cause: Some(err.to_string()),
                note: None,
                size,
            }
        }
    };
    verify_png(&png, expected, size)
}

pub fn verify(qr: &GeneratedQr) -> Verification {
    // rqrr exige esquinas rectas en los patrones localizadores, así que los
    // marcos circulares o en hoja se comprueban sobre `verification_svg`, que
    // conserva matriz, colores, cuerpo y logo y solo cuadra el contorno del ojo.
    let is_exact = qr.svg == qr.verification_svg;
    let mut result = verify_svg(&qr.verification_svg, &qr.text, 640);
    if result.ok && !is_exact {
        result.note = Some(
            "rqrr no reconoce el marco decorativo del ojo; lectores reales suelen aceptarlo."
                .into(),
        );
    }
    result
}

/// Decodifica un PNG y compara con el texto esperado.
pub fn verify_png(png: &[u8], expected: &str, size: u32) -> Verification {
    let image = match image::load_from_memory(png) {
        Ok(image) => image.to_luma8(),
        Err(err) => {
            return Verification {
                ok: false,
                decoded: None,
                message: "No se pudo leer el PNG generado.".into(),
                cause: Some(err.to_string()),
                note: None,
                size,
            }
        }
    };
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();
    if grids.is_empty() {
        return Verification {
            ok: false,
            decoded: None,
            message: "No se detectó ningún QR en el render.".into(),
            cause: Some(
                "Posible contraste bajo, logo demasiado grande o zona silenciosa insuficiente."
                    .into(),
            ),
            note: None,
            size,
        };
    }
    let mut first_decoded = None;
    for grid in grids {
        match grid.decode() {
            Ok((_meta, content)) => {
                if content == expected {
                    return Verification {
                        ok: true,
                        decoded: Some(content),
                        message: "Se lee y coincide con el contenido.".into(),
                        cause: None,
                        note: None,
                        size,
                    };
                }
                if first_decoded.is_none() {
                    first_decoded = Some(content);
                }
            }
            Err(_) => continue,
        }
    }
    if let Some(decoded) = first_decoded {
        Verification {
            ok: false,
            decoded: Some(decoded),
            message: "El QR se leyó, pero el texto no coincide.".into(),
            cause: Some(
                "El contenido decodificado es distinto del original. Revisa el logo y el contraste."
                    .into(),
            ),
            note: None,
            size,
        }
    } else {
        Verification {
            ok: false,
            decoded: None,
            message: "Se detectó un QR, pero no se pudo decodificar.".into(),
            cause: Some(
                "Contraste bajo, logo muy grande o módulos demasiado pequeños. Prueba corrección H."
                    .into(),
            ),
            note: None,
            size,
        }
    }
}

/// PNG en base64, cómodo para la vista previa o el portapapeles.
pub fn png_base64(svg: &str, size: u32) -> crate::Result<String> {
    use base64::Engine as _;
    let png = render_png(svg, size)?;
    Ok(base64::engine::general_purpose::STANDARD.encode(png))
}
