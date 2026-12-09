use serde::{Deserialize, Serialize};

/// Forma de los módulos de datos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BodyShape {
    Square,
    #[default]
    Dots,
    Connected,
    BarsHorizontal,
    BarsVertical,
    Diamond,
    CutCorners,
    Liquid,
}

impl BodyShape {
    pub const ALL: [BodyShape; 8] = [
        Self::Square,
        Self::Dots,
        Self::Connected,
        Self::BarsHorizontal,
        Self::BarsVertical,
        Self::Diamond,
        Self::CutCorners,
        Self::Liquid,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Dots => "dots",
            Self::Connected => "connected",
            Self::BarsHorizontal => "bars_horizontal",
            Self::BarsVertical => "bars_vertical",
            Self::Diamond => "diamond",
            Self::CutCorners => "cut_corners",
            Self::Liquid => "liquid",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Cuadrado",
            Self::Dots => "Puntos",
            Self::Connected => "Redondeado conectado",
            Self::BarsHorizontal => "Barras horizontales",
            Self::BarsVertical => "Barras verticales",
            Self::Diamond => "Diamante",
            Self::CutCorners => "Esquinas cortadas",
            Self::Liquid => "Líquido",
        }
    }
}

impl std::str::FromStr for BodyShape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "square" | "cuadrado" => Ok(Self::Square),
            "dots" | "puntos" => Ok(Self::Dots),
            "connected" | "rounded" | "redondeado" => Ok(Self::Connected),
            "bars_horizontal" | "bars-horizontal" => Ok(Self::BarsHorizontal),
            "bars_vertical" | "bars-vertical" => Ok(Self::BarsVertical),
            "diamond" | "diamante" => Ok(Self::Diamond),
            "cut_corners" | "cut-corners" => Ok(Self::CutCorners),
            "liquid" | "liquido" | "líquido" => Ok(Self::Liquid),
            other => Err(format!("forma desconocida: {other}")),
        }
    }
}

/// Estilo del marco (anillo) de los ojos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EyeFrame {
    Square,
    Rounded,
    #[default]
    Circle,
    LeafTr,
    LeafTl,
    LeafBr,
    LeafBl,
    SquareHole,
}

impl EyeFrame {
    pub const ALL: [EyeFrame; 8] = [
        Self::Square,
        Self::Rounded,
        Self::Circle,
        Self::LeafTr,
        Self::LeafTl,
        Self::LeafBr,
        Self::LeafBl,
        Self::SquareHole,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Rounded => "rounded",
            Self::Circle => "circle",
            Self::LeafTr => "leaf_tr",
            Self::LeafTl => "leaf_tl",
            Self::LeafBr => "leaf_br",
            Self::LeafBl => "leaf_bl",
            Self::SquareHole => "square_hole",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Cuadrado",
            Self::Rounded => "Cuadrado redondeado",
            Self::Circle => "Círculo",
            Self::LeafTr => "Hoja arriba-derecha",
            Self::LeafTl => "Hoja arriba-izquierda",
            Self::LeafBr => "Hoja abajo-derecha",
            Self::LeafBl => "Hoja abajo-izquierda",
            Self::SquareHole => "Cuadrado con hueco circular",
        }
    }
}

impl std::str::FromStr for EyeFrame {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "square" | "cuadrado" => Ok(Self::Square),
            "rounded" | "redondeado" => Ok(Self::Rounded),
            "circle" | "circulo" | "círculo" => Ok(Self::Circle),
            "leaf_tr" | "leaf-tr" => Ok(Self::LeafTr),
            "leaf_tl" | "leaf-tl" => Ok(Self::LeafTl),
            "leaf_br" | "leaf-br" => Ok(Self::LeafBr),
            "leaf_bl" | "leaf-bl" => Ok(Self::LeafBl),
            "square_hole" | "square-hole" => Ok(Self::SquareHole),
            other => Err(format!("marco de ojo desconocido: {other}")),
        }
    }
}

/// Estilo de la pupila de los ojos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EyePupil {
    Square,
    #[default]
    Rounded,
    Circle,
    Diamond,
    Leaf,
}

impl EyePupil {
    pub const ALL: [EyePupil; 5] = [
        Self::Square,
        Self::Rounded,
        Self::Circle,
        Self::Diamond,
        Self::Leaf,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Rounded => "rounded",
            Self::Circle => "circle",
            Self::Diamond => "diamond",
            Self::Leaf => "leaf",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Cuadrado",
            Self::Rounded => "Redondeado",
            Self::Circle => "Círculo",
            Self::Diamond => "Diamante",
            Self::Leaf => "Hoja",
        }
    }
}

impl std::str::FromStr for EyePupil {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "square" | "cuadrado" => Ok(Self::Square),
            "rounded" | "redondeado" => Ok(Self::Rounded),
            "circle" | "circulo" | "círculo" => Ok(Self::Circle),
            "diamond" | "diamante" => Ok(Self::Diamond),
            "leaf" | "hoja" => Ok(Self::Leaf),
            other => Err(format!("pupila desconocida: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ClearShape {
    #[default]
    Circle,
    Rounded,
    Square,
    None,
}

impl ClearShape {
    pub const ALL: [ClearShape; 4] = [Self::Circle, Self::Rounded, Self::Square, Self::None];
    pub fn id(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Rounded => "rounded",
            Self::Square => "square",
            Self::None => "none",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Circle => "Círculo",
            Self::Rounded => "Cuadrado redondeado",
            Self::Square => "Cuadrado",
            Self::None => "Ninguna",
        }
    }
}

impl std::str::FromStr for ClearShape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "circle" | "circulo" => Ok(Self::Circle),
            "rounded" | "redondeado" => Ok(Self::Rounded),
            "square" | "cuadrado" => Ok(Self::Square),
            "none" | "ninguna" => Ok(Self::None),
            other => Err(format!("forma de área despejada desconocida: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LogoClip {
    #[default]
    None,
    Circle,
    Rounded,
}

impl LogoClip {
    pub const ALL: [LogoClip; 3] = [Self::None, Self::Circle, Self::Rounded];
    pub fn id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Circle => "circle",
            Self::Rounded => "rounded",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Sin recorte",
            Self::Circle => "Círculo",
            Self::Rounded => "Cuadrado redondeado",
        }
    }
}

impl std::str::FromStr for LogoClip {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "none" | "ninguno" => Ok(Self::None),
            "circle" | "circulo" => Ok(Self::Circle),
            "rounded" | "redondeado" => Ok(Self::Rounded),
            other => Err(format!("recorte de logo desconocido: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum EccLevel {
    L,
    #[default]
    M,
    Q,
    H,
}

impl EccLevel {
    pub const ALL: [EccLevel; 4] = [Self::L, Self::M, Self::Q, Self::H];
    pub fn id(self) -> &'static str {
        match self {
            Self::L => "L",
            Self::M => "M",
            Self::Q => "Q",
            Self::H => "H",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::L => "L — 7%",
            Self::M => "M — 15%",
            Self::Q => "Q — 25%",
            Self::H => "H — 30%",
        }
    }
    pub fn to_qrcode(self) -> qrcode::EcLevel {
        match self {
            Self::L => qrcode::EcLevel::L,
            Self::M => qrcode::EcLevel::M,
            Self::Q => qrcode::EcLevel::Q,
            Self::H => qrcode::EcLevel::H,
        }
    }
}

impl std::str::FromStr for EccLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "L" => Ok(Self::L),
            "M" => Ok(Self::M),
            "Q" => Ok(Self::Q),
            "H" => Ok(Self::H),
            other => Err(format!("nivel de corrección desconocido: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
}

impl GradientKind {
    pub const ALL: [GradientKind; 2] = [Self::Linear, Self::Radial];
    pub fn id(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Radial => "radial",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "Lineal",
            Self::Radial => "Radial",
        }
    }
}

/// Degradado del cuerpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gradient {
    pub kind: GradientKind,
    pub color1: String,
    pub color2: String,
    /// Ángulo en grados, 0–360. Solo se usa en el degradado lineal.
    pub angle: f32,
}

impl Default for Gradient {
    fn default() -> Self {
        Self {
            kind: GradientKind::Linear,
            color1: "#000000".into(),
            color2: "#7C3AED".into(),
            angle: 45.0,
        }
    }
}

/// Logo incrustado. `data` es siempre un data URI (`data:image/...;base64,...`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Logo {
    pub data: String,
    pub mime: String,
    /// Porcentaje del ancho del código (sin zona silenciosa): 10–30.
    pub size_pct: f32,
    /// Margen extra alrededor del logo: 0–3 módulos.
    pub clear_margin: u8,
    pub clear_shape: ClearShape,
    pub bg_enabled: bool,
    pub bg_color: String,
    pub clip: LogoClip,
}

impl Default for Logo {
    fn default() -> Self {
        Self {
            data: String::new(),
            mime: "image/png".into(),
            size_pct: 20.0,
            clear_margin: 1,
            clear_shape: ClearShape::Circle,
            bg_enabled: false,
            bg_color: "#FFFFFF".into(),
            clip: LogoClip::None,
        }
    }
}

impl Logo {
    pub fn is_empty(&self) -> bool {
        self.data.trim().is_empty()
    }
}

/// Ajustes de estilo. Todos los campos tienen valores por defecto razonables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub shape: BodyShape,
    /// Escala del punto, 0.6–1.0 (solo forma `Dots`).
    pub dot_scale: f32,
    pub eye_frame: EyeFrame,
    pub eye_pupil: EyePupil,
    pub body_color: String,
    /// Vacío = usar `body_color`.
    pub eye_frame_color: String,
    /// Vacío = usar `body_color`.
    pub eye_pupil_color: String,
    pub bg_color: String,
    pub transparent_bg: bool,
    pub gradient: Option<Gradient>,
    /// 0–6 módulos.
    pub quiet_zone: u8,
    pub ecc: EccLevel,
    pub logo: Option<Logo>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            shape: BodyShape::Dots,
            dot_scale: 1.0,
            eye_frame: EyeFrame::Circle,
            eye_pupil: EyePupil::Rounded,
            body_color: "#000000".into(),
            eye_frame_color: String::new(),
            eye_pupil_color: String::new(),
            bg_color: "#FFFFFF".into(),
            transparent_bg: false,
            gradient: None,
            quiet_zone: 2,
            ecc: EccLevel::M,
            logo: None,
        }
    }
}

impl Style {
    pub const MIN_QUIET_ZONE: u8 = 0;
    pub const MAX_QUIET_ZONE: u8 = 6;

    /// El nivel H se fuerza cuando hay logo.
    pub fn effective_ecc(&self) -> EccLevel {
        if self.logo.as_ref().is_some_and(|logo| !logo.is_empty()) {
            EccLevel::H
        } else {
            self.ecc
        }
    }

    pub fn effective_frame_color(&self) -> &str {
        if self.eye_frame_color.trim().is_empty() {
            &self.body_color
        } else {
            &self.eye_frame_color
        }
    }

    pub fn effective_pupil_color(&self) -> &str {
        if self.eye_pupil_color.trim().is_empty() {
            &self.body_color
        } else {
            &self.eye_pupil_color
        }
    }

    pub fn logo(&self) -> Option<&Logo> {
        self.logo.as_ref().filter(|logo| !logo.is_empty())
    }

    /// Normaliza y valida los ajustes. Devuelve error si algún color no es un hex válido.
    pub fn normalized(mut self) -> crate::Result<Self> {
        self.dot_scale = self.dot_scale.clamp(0.6, 1.0);
        self.quiet_zone = self
            .quiet_zone
            .clamp(Self::MIN_QUIET_ZONE, Self::MAX_QUIET_ZONE);
        self.body_color = crate::color::normalize_hex(&self.body_color)?;
        self.bg_color = crate::color::normalize_hex(&self.bg_color)?;
        if !self.eye_frame_color.trim().is_empty() {
            self.eye_frame_color = crate::color::normalize_hex(&self.eye_frame_color)?;
        }
        if !self.eye_pupil_color.trim().is_empty() {
            self.eye_pupil_color = crate::color::normalize_hex(&self.eye_pupil_color)?;
        }
        if let Some(gradient) = &mut self.gradient {
            gradient.color1 = crate::color::normalize_hex(&gradient.color1)?;
            gradient.color2 = crate::color::normalize_hex(&gradient.color2)?;
            gradient.angle = gradient.angle.rem_euclid(360.0);
        }
        if let Some(logo) = &mut self.logo {
            logo.size_pct = logo.size_pct.clamp(10.0, 30.0);
            logo.clear_margin = logo.clear_margin.min(3);
            logo.bg_color = crate::color::normalize_hex(&logo.bg_color)?;
            if logo.is_empty() {
                self.logo = None;
            } else {
                let (data, mime) = crate::svg::sanitize_logo_data(&logo.data, &logo.mime)?;
                logo.data = data;
                logo.mime = mime;
            }
        }
        Ok(self)
    }
}
