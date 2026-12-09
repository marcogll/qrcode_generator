use crate::style::{ClearShape, Logo, Style};

/// Máscara de vecinos. Cada bit indica que el módulo vecino está pintado.
pub const N: u8 = 1 << 0;
pub const NE: u8 = 1 << 1;
pub const E: u8 = 1 << 2;
pub const SE: u8 = 1 << 3;
pub const S: u8 = 1 << 4;
pub const SW: u8 = 1 << 5;
pub const W: u8 = 1 << 6;
pub const NW: u8 = 1 << 7;

/// Devuelve la máscara de los 8 vecinos de `(x, y)`.
///
/// Los vecinos fuera de la matriz cuentan como vacíos.
pub fn neighbors(grid: &[bool], width: usize, x: usize, y: usize) -> u8 {
    let mut mask = 0;
    let get = |dx: isize, dy: isize| -> bool {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        if nx < 0 || ny < 0 || nx >= width as isize || ny >= width as isize {
            return false;
        }
        grid[ny as usize * width + nx as usize]
    };
    if get(0, -1) {
        mask |= N;
    }
    if get(1, -1) {
        mask |= NE;
    }
    if get(1, 0) {
        mask |= E;
    }
    if get(1, 1) {
        mask |= SE;
    }
    if get(0, 1) {
        mask |= S;
    }
    if get(-1, 1) {
        mask |= SW;
    }
    if get(-1, 0) {
        mask |= W;
    }
    if get(-1, -1) {
        mask |= NW;
    }
    mask
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EyeRect {
    pub x: usize,
    pub y: usize,
    /// Siempre 7 en QR estándar.
    pub size: usize,
}

impl EyeRect {
    pub fn contains(&self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x + self.size && y >= self.y && y < self.y + self.size
    }
}

/// Región central despejada para el logo, en coordenadas de módulo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClearRegion {
    pub cx: f32,
    pub cy: f32,
    pub half: f32,
    pub shape: ClearShape,
}

impl ClearRegion {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        if self.shape == ClearShape::None {
            return false;
        }
        let dx = (x - self.cx).abs();
        let dy = (y - self.cy).abs();
        match self.shape {
            ClearShape::None => false,
            ClearShape::Square => dx <= self.half && dy <= self.half,
            ClearShape::Circle => dx * dx + dy * dy <= self.half * self.half,
            ClearShape::Rounded => {
                let r = self.half * 0.45;
                let ix = (self.half - r).max(0.0);
                if dx <= ix || dy <= ix {
                    dx <= self.half && dy <= self.half
                } else {
                    let cx = dx - ix;
                    let cy = dy - iy_for(dy, ix);
                    let _ = (cx, cy);
                    let px = dx - ix;
                    let py = dy - ix;
                    px * px + py * py <= r * r
                }
            }
        }
    }
}

fn iy_for(_dy: f32, _ix: f32) -> f32 {
    0.0
}

#[derive(Debug, Clone)]
pub struct MatrixInfo {
    pub width: usize,
    pub version: u8,
    /// Matriz activa: módulos oscuros, ya sin ojos ni zona despejada del logo.
    pub active: Vec<bool>,
    /// Matriz original completa (incluye ojos).
    pub original: Vec<bool>,
    pub eyes: [EyeRect; 3],
    pub clear: Option<ClearRegion>,
    /// Número de módulos (ocupados o no) dentro del área despejada.
    pub cleared_count: usize,
    /// Módulos oscuros que se omitieron por el logo.
    pub dark_cleared: usize,
    /// Módulos de datos totales, sin contar los tres ojos.
    pub data_modules: usize,
}

impl MatrixInfo {
    pub fn neighbors(&self, x: usize, y: usize) -> u8 {
        neighbors(&self.active, self.width, x, y)
    }

    pub fn is_active(&self, x: usize, y: usize) -> bool {
        self.active[y * self.width + x]
    }

    pub fn clear_ratio(&self) -> f32 {
        if self.data_modules == 0 {
            0.0
        } else {
            self.cleared_count as f32 / self.data_modules as f32
        }
    }
}

pub fn build_matrix(text: &str, style: &Style) -> crate::Result<MatrixInfo> {
    let code = qrcode::QrCode::with_error_correction_level(
        text.as_bytes(),
        style.effective_ecc().to_qrcode(),
    )
    .map_err(|err| match err {
        qrcode::types::QrError::DataTooLong => crate::Error::ContentTooLong,
        other => crate::Error::Qr(other.to_string()),
    })?;
    let width = code.width();
    let version = match code.version() {
        qrcode::Version::Normal(v) => v as u8,
        qrcode::Version::Micro(v) => v as u8,
    };
    let original: Vec<bool> = code
        .to_colors()
        .into_iter()
        .map(|c| c == qrcode::Color::Dark)
        .collect();

    let eyes = [
        EyeRect {
            x: 0,
            y: 0,
            size: 7,
        },
        EyeRect {
            x: width - 7,
            y: 0,
            size: 7,
        },
        EyeRect {
            x: 0,
            y: width - 7,
            size: 7,
        },
    ];

    let mut active = original.clone();
    for eye in &eyes {
        for y in eye.y..eye.y + eye.size {
            for x in eye.x..eye.x + eye.size {
                active[y * width + x] = false;
            }
        }
    }

    let clear = style.logo().and_then(|logo| clear_region(logo, width));
    let mut cleared_count = 0;
    let mut dark_cleared = 0;
    if let Some(region) = clear {
        if region.shape != ClearShape::None {
            for y in 0..width {
                for x in 0..width {
                    if !region.contains(x as f32 + 0.5, y as f32 + 0.5) {
                        continue;
                    }
                    if eyes.iter().any(|eye| eye.contains(x, y)) {
                        continue;
                    }
                    cleared_count += 1;
                    if active[y * width + x] {
                        dark_cleared += 1;
                        active[y * width + x] = false;
                    }
                }
            }
        }
    }

    let data_modules = width * width - 3 * 7 * 7;
    Ok(MatrixInfo {
        width,
        version,
        active,
        original,
        eyes,
        clear,
        cleared_count,
        dark_cleared,
        data_modules,
    })
}

pub(crate) fn clear_region(logo: &Logo, width: usize) -> Option<ClearRegion> {
    if logo.clear_shape == ClearShape::None {
        return None;
    }
    let size = width as f32 * (logo.size_pct.clamp(10.0, 30.0) / 100.0)
        + 2.0 * logo.clear_margin.min(3) as f32;
    let half = size / 2.0;
    Some(ClearRegion {
        cx: width as f32 / 2.0,
        cy: width as f32 / 2.0,
        half,
        shape: logo.clear_shape,
    })
}

/// Posición y tamaño del logo en coordenadas de módulo (sin zona silenciosa).
pub fn logo_rect(logo: &Logo, width: usize) -> (f32, f32, f32) {
    let size = width as f32 * (logo.size_pct.clamp(10.0, 30.0) / 100.0);
    let cx = width as f32 / 2.0;
    (cx - size / 2.0, cx - size / 2.0, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::LogoClip;

    fn grid(rows: &[&str]) -> (Vec<bool>, usize) {
        let width = rows[0].len();
        let cells = rows
            .iter()
            .flat_map(|row| row.chars().map(|c| c == '#'))
            .collect();
        (cells, width)
    }

    #[test]
    fn neighbor_bitmask_is_correct() {
        let (grid, width) = grid(&[
            "###", //
            "#.#", //
            "###", //
        ]);
        assert_eq!(
            neighbors(&grid, width, 1, 1),
            N | NE | E | SE | S | SW | W | NW
        );
        assert_eq!(neighbors(&grid, width, 0, 0), E | S);
        assert_eq!(neighbors(&grid, width, 2, 2), N | W);
        assert_eq!(neighbors(&grid, width, 1, 0), E | W | SE | SW);
    }

    #[test]
    fn logo_clears_center_but_not_eyes() {
        let style = Style {
            logo: Some(Logo {
                data: "data:image/png;base64,iVBORw0KGgo=".into(),
                mime: "image/png".into(),
                size_pct: 20.0,
                clear_margin: 1,
                clear_shape: ClearShape::Circle,
                bg_enabled: false,
                bg_color: "#FFFFFF".into(),
                clip: LogoClip::None,
            }),
            ..Default::default()
        };
        let matrix = build_matrix("https://soul23.mx", &style).unwrap();
        let w = matrix.width;
        let center = w / 2;
        assert!(!matrix.is_active(center, center));
        assert!(matrix.cleared_count > 0);
        for eye in matrix.eyes {
            assert_eq!(
                matrix.active[eye.y * w + eye.x + 3 * w + 3],
                false,
                "los ojos se renderizan aparte"
            );
        }
        assert!(matrix.clear_ratio() > 0.0);
    }

    #[test]
    fn no_logo_no_clear() {
        let matrix = build_matrix("hola", &Style::default()).unwrap();
        assert_eq!(matrix.cleared_count, 0);
        assert!(matrix.clear.is_none());
    }

    #[test]
    fn clear_region_shapes() {
        let circle = ClearRegion {
            cx: 10.0,
            cy: 10.0,
            half: 3.0,
            shape: ClearShape::Circle,
        };
        assert!(circle.contains(10.0, 10.0));
        assert!(circle.contains(12.9, 10.0));
        assert!(!circle.contains(13.1, 13.1));
        let square = ClearRegion {
            cx: 10.0,
            cy: 10.0,
            half: 3.0,
            shape: ClearShape::Square,
        };
        assert!(square.contains(12.9, 12.9));
        assert!(!square.contains(13.1, 10.0));
        let rounded = ClearRegion {
            cx: 10.0,
            cy: 10.0,
            half: 3.0,
            shape: ClearShape::Rounded,
        };
        assert!(rounded.contains(10.0, 10.0));
        assert!(!rounded.contains(12.99, 12.99));
    }
}
