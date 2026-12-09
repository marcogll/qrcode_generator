use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::style::{BodyShape, ClearShape, EccLevel, EyeFrame, EyePupil, Logo, LogoClip, Style};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub style: Style,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub created_at: u64,
    pub content: Content,
    pub style: Style,
    pub summary: String,
}

pub fn support_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("qrstyle")
}

pub fn presets_dir() -> PathBuf {
    support_dir().join("presets")
}

pub fn history_path() -> PathBuf {
    support_dir().join("history.json")
}

fn ensure_presets_dir() -> crate::Result<PathBuf> {
    let dir = presets_dir();
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

const PAPER_PLANE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240">
<path d="M226 20 14 108l70 22 12 82 34-52 58 42z" fill="#229ED9"/>
<path d="M226 20 84 130l12 82 34-52z" fill="#1B8CC4"/>
<path d="m226 20-91 64 69 9z" fill="#5CC4EE"/>
</svg>"##;

fn paper_plane_data_uri() -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(PAPER_PLANE_SVG.as_bytes());
    format!("data:image/svg+xml;base64,{encoded}")
}

/// Presets incluidos con la app.
pub fn builtin_presets() -> Vec<Preset> {
    vec![Preset {
        name: "Telegram".into(),
        style: Style {
            shape: BodyShape::Dots,
            dot_scale: 0.92,
            eye_frame: EyeFrame::Circle,
            eye_pupil: EyePupil::Circle,
            body_color: "#0088CC".into(),
            eye_frame_color: String::new(),
            eye_pupil_color: String::new(),
            bg_color: "#FFFFFF".into(),
            transparent_bg: false,
            gradient: None,
            quiet_zone: 2,
            ecc: EccLevel::H,
            logo: Some(Logo {
                data: paper_plane_data_uri(),
                mime: "image/svg+xml".into(),
                size_pct: 20.0,
                clear_margin: 1,
                clear_shape: ClearShape::Circle,
                // Sin fondo blanco: al exportar con fondo transparente el
                // logo no debe arrastrar un círculo opaco.
                bg_enabled: false,
                bg_color: "#FFFFFF".into(),
                clip: LogoClip::Circle,
            }),
        },
    }]
}

pub fn list_presets() -> crate::Result<Vec<Preset>> {
    let mut presets = builtin_presets();
    let dir = ensure_presets_dir()?;
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    for path in files {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(preset) = serde_json::from_str::<Preset>(&text) {
                if !presets
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(&preset.name))
                {
                    presets.push(preset);
                }
            }
        }
    }
    Ok(presets)
}

pub fn load_preset(name: &str) -> crate::Result<Style> {
    if let Some(preset) = builtin_presets()
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(name.trim()))
    {
        return Ok(preset.style);
    }
    let dir = presets_dir();
    if dir.exists() {
        let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        files.sort();
        for path in files {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(preset) = serde_json::from_str::<Preset>(&text) {
                    if preset.name.eq_ignore_ascii_case(name.trim()) {
                        return Ok(preset.style);
                    }
                }
            }
        }
    }
    Err(crate::Error::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("no existe el preset «{name}»"),
    )))
}

pub fn save_preset(name: &str, style: &Style) -> crate::Result<PathBuf> {
    let name = name.trim();
    if name.is_empty() {
        return Err(crate::Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "el nombre del preset no puede estar vacío",
        )));
    }
    if builtin_presets()
        .iter()
        .any(|p| p.name.eq_ignore_ascii_case(name))
    {
        return Err(crate::Error::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "ese nombre está reservado por un preset incluido",
        )));
    }
    let dir = ensure_presets_dir()?;
    let path = dir.join(format!("{}.json", slug(name)));
    let preset = Preset {
        name: name.to_string(),
        style: style.clone(),
    };
    fs::write(&path, serde_json::to_string_pretty(&preset)?)?;
    Ok(path)
}

pub fn delete_preset(name: &str) -> crate::Result<bool> {
    let dir = presets_dir();
    if !dir.exists() {
        return Ok(false);
    }
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "json") {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(preset) = serde_json::from_str::<Preset>(&text) {
                    if preset.name.eq_ignore_ascii_case(name.trim()) {
                        fs::remove_file(&path)?;
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_alphanumeric() {
            out.push(ch);
        } else if ch == '-' || ch == '_' || ch.is_whitespace() {
            if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "preset".into()
    } else {
        out
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn load_history() -> crate::Result<Vec<HistoryEntry>> {
    let path = history_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

pub fn record_history(content: &Content, style: &Style, summary: &str) -> crate::Result<()> {
    let mut history = load_history()?;
    // Evita duplicados consecutivos del mismo contenido + estilo.
    if let Some(first) = history.first() {
        if &first.content == content && &first.style == style {
            return Ok(());
        }
    }
    let created_at = now_secs();
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(created_at);
    history.insert(
        0,
        HistoryEntry {
            id,
            created_at,
            content: content.clone(),
            style: style.clone(),
            summary: summary.to_string(),
        },
    );
    history.truncate(20);
    fs::create_dir_all(support_dir())?;
    fs::write(history_path(), serde_json::to_string_pretty(&history)?)?;
    Ok(())
}

pub fn clear_history() -> crate::Result<()> {
    let path = history_path();
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// Ruta de exportación sugerida dentro de `~/Downloads` si existe.
pub fn suggested_export_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn ensure_parent(path: &Path) -> crate::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telegram_preset_is_complete() {
        let preset = builtin_presets().pop().unwrap();
        assert_eq!(preset.name, "Telegram");
        assert_eq!(preset.style.shape, BodyShape::Dots);
        assert_eq!(preset.style.eye_frame, EyeFrame::Circle);
        assert_eq!(preset.style.body_color, "#0088CC");
        let logo = preset.style.logo.as_ref().unwrap();
        // El logo no debe llevar un círculo blanco automático: al exportar con
        // fondo transparente quedaría un fondo opaco visible.
        assert!(!logo.bg_enabled);
        assert_eq!(preset.style.effective_ecc(), EccLevel::H);
    }

    #[test]
    fn slug_is_safe() {
        assert_eq!(slug("Mi estilo / 2026"), "mi-estilo-2026");
        assert_eq!(slug("  "), "preset");
        assert_eq!(slug("Telegram"), "telegram");
    }
}
