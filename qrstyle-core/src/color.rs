use crate::Error;

/// Color RGB de 8 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const WHITE: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };
    pub const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

    /// Luminancia relativa WCAG.
    pub fn relative_luminance(self) -> f32 {
        fn channel(v: u8) -> f32 {
            let c = v as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

/// Acepta `#RGB` y `#RRGGBB` (con o sin `#`) y devuelve `#RRGGBB` en mayúsculas.
pub fn normalize_hex(input: &str) -> crate::Result<String> {
    parse_hex(input).map(Rgb::hex)
}

pub fn parse_hex(input: &str) -> crate::Result<Rgb> {
    let raw = input.trim().trim_start_matches('#');
    let expand = |c: u8| c * 17;
    let (r, g, b) = match raw.len() {
        3 => {
            let bytes = raw.as_bytes();
            (
                expand(hex_digit(bytes[0])?),
                expand(hex_digit(bytes[1])?),
                expand(hex_digit(bytes[2])?),
            )
        }
        6 => {
            let bytes = raw.as_bytes();
            (
                hex_digit(bytes[0])? * 16 + hex_digit(bytes[1])?,
                hex_digit(bytes[2])? * 16 + hex_digit(bytes[3])?,
                hex_digit(bytes[4])? * 16 + hex_digit(bytes[5])?,
            )
        }
        _ => return Err(Error::InvalidColor(input.to_string())),
    };
    Ok(Rgb { r, g, b })
}

fn hex_digit(b: u8) -> crate::Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::InvalidColor(format!(
            "carácter no hex: {}",
            b as char
        ))),
    }
}

pub fn is_valid_hex(input: &str) -> bool {
    parse_hex(input).is_ok()
}

/// Ratio de contraste WCAG entre dos colores hex. El fondo transparente se
/// evalúa contra blanco, que es lo que asumen la mayoría de escáneres.
pub fn contrast_ratio(a: &str, b: &str) -> f32 {
    let parse = |s: &str| parse_hex(s).unwrap_or(Rgb::WHITE);
    contrast_between(parse(a), parse(b))
}

pub fn contrast_between(a: Rgb, b: Rgb) -> f32 {
    let la = a.relative_luminance();
    let lb = b.relative_luminance();
    let (light, dark) = if la >= lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

/// Mezcla un color con blanco según alpha (0–255), útil para fondos transparentes.
pub fn blend_over_white(color: Rgb, alpha: u8) -> Rgb {
    let a = alpha as f32 / 255.0;
    let mix = |c: u8| ((c as f32 * a) + (255.0 * (1.0 - a))).round() as u8;
    Rgb {
        r: mix(color.r),
        g: mix(color.g),
        b: mix(color.b),
    }
}
