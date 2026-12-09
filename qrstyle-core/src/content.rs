use serde::{Deserialize, Serialize};

/// Contenido que se codifica en el QR.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Content {
    Url {
        url: String,
    },
    Text {
        text: String,
    },
    Vcard {
        first_name: String,
        last_name: String,
        company: String,
        job_title: String,
        mobile: String,
        work_phone: String,
        email: String,
        website: String,
        street: String,
        city: String,
        state: String,
        postal_code: String,
        country: String,
        note: String,
    },
    Wifi {
        ssid: String,
        password: String,
        /// WPA, WEP o nopass.
        security: String,
        hidden: bool,
    },
    Email {
        to: String,
        subject: String,
        body: String,
    },
    Phone {
        number: String,
    },
    Sms {
        number: String,
        message: String,
    },
    Whatsapp {
        number: String,
        message: String,
    },
    Location {
        lat: String,
        lon: String,
    },
    Event {
        title: String,
        start: String,
        end: String,
        location: String,
        description: String,
    },
}

impl Content {
    /// Construye la cadena final que se codifica en el QR.
    pub fn build(&self) -> crate::Result<String> {
        let text = match self {
            Content::Url { url } => normalize_url(url),
            Content::Text { text } => text.trim().to_string(),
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
            } => build_vcard(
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
            ),
            Content::Wifi {
                ssid,
                password,
                security,
                hidden,
            } => build_wifi(ssid, password, security, *hidden),
            Content::Email { to, subject, body } => build_email(to, subject, body),
            Content::Phone { number } => format!("tel:{}", number.trim()),
            Content::Sms { number, message } => {
                format!("SMSTO:{}:{}", number.trim(), message.trim())
            }
            Content::Whatsapp { number, message } => build_whatsapp(number, message),
            Content::Location { lat, lon } => {
                format!("geo:{},{}", lat.trim(), lon.trim())
            }
            Content::Event {
                title,
                start,
                end,
                location,
                description,
            } => build_event(title, start, end, location, description),
        };

        if text.trim().is_empty() {
            return Err(crate::Error::EmptyContent);
        }
        Ok(text)
    }

    pub fn type_id(&self) -> &'static str {
        match self {
            Content::Url { .. } => "url",
            Content::Text { .. } => "text",
            Content::Vcard { .. } => "vcard",
            Content::Wifi { .. } => "wifi",
            Content::Email { .. } => "email",
            Content::Phone { .. } => "phone",
            Content::Sms { .. } => "sms",
            Content::Whatsapp { .. } => "whatsapp",
            Content::Location { .. } => "location",
            Content::Event { .. } => "event",
        }
    }
}

pub fn build_content(content: &Content) -> crate::Result<String> {
    content.build()
}

fn normalize_url(input: &str) -> String {
    let url = input.trim();
    if url.is_empty() {
        return String::new();
    }
    if has_scheme(url) {
        url.to_string()
    } else if url.starts_with("//") {
        format!("https:{url}")
    } else {
        format!("https://{url}")
    }
}

fn has_scheme(url: &str) -> bool {
    let Some(colon) = url.find(':') else {
        return false;
    };
    let scheme = &url[..colon];
    !scheme.is_empty()
        && scheme.chars().enumerate().all(|(i, c)| {
            c.is_ascii_alphabetic() || (i > 0 && (c.is_ascii_digit() || "+-.".contains(c)))
        })
}

fn escape_vcard(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.replace("\r\n", "\n").replace('\r', "\n").chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn push_vcard_optional(lines: &mut Vec<String>, prefix: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        lines.push(format!("{prefix}:{}", escape_vcard(value)));
    }
}

#[allow(clippy::too_many_arguments)]
fn build_vcard(
    first_name: &str,
    last_name: &str,
    company: &str,
    job_title: &str,
    mobile: &str,
    work_phone: &str,
    email: &str,
    website: &str,
    street: &str,
    city: &str,
    state: &str,
    postal_code: &str,
    country: &str,
    note: &str,
) -> String {
    let first = first_name.trim();
    let last = last_name.trim();
    let mut lines = vec![
        "BEGIN:VCARD".to_string(),
        "VERSION:3.0".to_string(),
        format!("N:{};{};;;", escape_vcard(last), escape_vcard(first)),
        format!("FN:{}", escape_vcard(format!("{first} {last}").trim())),
    ];

    push_vcard_optional(&mut lines, "ORG", company);
    push_vcard_optional(&mut lines, "TITLE", job_title);
    push_vcard_optional(&mut lines, "TEL;TYPE=CELL", mobile);
    push_vcard_optional(&mut lines, "TEL;TYPE=WORK", work_phone);
    push_vcard_optional(&mut lines, "EMAIL", email);
    push_vcard_optional(&mut lines, "URL", website);
    if [street, city, state, postal_code, country]
        .iter()
        .any(|v| !v.trim().is_empty())
    {
        lines.push(format!(
            "ADR;TYPE=WORK:;;{};{};{};{};{}",
            escape_vcard(street.trim()),
            escape_vcard(city.trim()),
            escape_vcard(state.trim()),
            escape_vcard(postal_code.trim()),
            escape_vcard(country.trim())
        ));
    }
    push_vcard_optional(&mut lines, "NOTE", note);
    lines.push("END:VCARD".into());
    lines.join("\r\n") + "\r\n"
}

fn escape_wifi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            ':' => out.push_str("\\:"),
            '"' => out.push_str("\\\""),
            _ => out.push(ch),
        }
    }
    out
}

fn build_wifi(ssid: &str, password: &str, security: &str, hidden: bool) -> String {
    let security = match security.trim().to_ascii_lowercase().as_str() {
        "wep" => "WEP",
        "nopass" | "none" | "abierta" => "nopass",
        _ => "WPA",
    };
    let mut out = format!("WIFI:T:{security};S:{};", escape_wifi(ssid.trim()));
    if security != "nopass" {
        out.push_str(&format!("P:{};", escape_wifi(password)));
    }
    out.push_str(&format!("H:{};;", if hidden { "true" } else { "false" }));
    out
}

fn percent_encode(input: &str, extra_allowed: &[u8]) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || extra_allowed.contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn build_email(to: &str, subject: &str, body: &str) -> String {
    let mut out = format!("mailto:{}", percent_encode(to.trim(), b"@,._+-"));
    let mut query = Vec::new();
    if !subject.trim().is_empty() {
        query.push(format!("subject={}", percent_encode(subject, b"")));
    }
    if !body.trim().is_empty() {
        query.push(format!("body={}", percent_encode(body, b"")));
    }
    if !query.is_empty() {
        out.push('?');
        out.push_str(&query.join("&"));
    }
    out
}

fn build_whatsapp(number: &str, message: &str) -> String {
    let digits: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
    let message = message.trim();
    if message.is_empty() {
        format!("https://wa.me/{digits}")
    } else {
        format!(
            "https://wa.me/{digits}?text={}",
            percent_encode(message, b"")
        )
    }
}

fn escape_ical(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.replace("\r\n", "\n").replace('\r', "\n").chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

/// Convierte fechas de formulario (`2026-06-01`, `2026-06-01T10:30`)
/// al formato iCalendar. Devuelve `(valor, es_fecha_sin_hora)`.
fn normalize_ical_date(input: &str) -> (String, bool) {
    let cleaned: String = input
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == 'T' || *c == 'Z')
        .collect();
    if cleaned.is_empty() {
        return (String::new(), false);
    }
    if let Some((date, time)) = cleaned.split_once('T') {
        let mut time = time.trim_end_matches('Z').to_string();
        if time.len() == 4 {
            time.push_str("00");
        }
        (format!("{date}T{time}"), false)
    } else if cleaned.len() > 8 {
        (cleaned, false)
    } else {
        (cleaned, true)
    }
}

fn build_event(title: &str, start: &str, end: &str, location: &str, description: &str) -> String {
    let (start_value, start_is_date) = normalize_ical_date(start);
    let (end_value, end_is_date) = normalize_ical_date(end);
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//qrstyle//ES".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("SUMMARY:{}", escape_ical(title.trim())),
    ];
    if !start_value.is_empty() {
        if start_is_date {
            lines.push(format!("DTSTART;VALUE=DATE:{start_value}"));
        } else {
            lines.push(format!("DTSTART:{start_value}"));
        }
    }
    if !end_value.is_empty() {
        if end_is_date {
            lines.push(format!("DTEND;VALUE=DATE:{end_value}"));
        } else {
            lines.push(format!("DTEND:{end_value}"));
        }
    }
    if !location.trim().is_empty() {
        lines.push(format!("LOCATION:{}", escape_ical(location.trim())));
    }
    if !description.trim().is_empty() {
        lines.push(format!("DESCRIPTION:{}", escape_ical(description.trim())));
    }
    lines.push("END:VEVENT".into());
    lines.push("END:VCALENDAR".into());
    lines.join("\r\n") + "\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_adds_scheme() {
        let c = Content::Url {
            url: "soul23.mx".into(),
        };
        assert_eq!(c.build().unwrap(), "https://soul23.mx");
        let c = Content::Url {
            url: "http://example.com/a?b=1".into(),
        };
        assert_eq!(c.build().unwrap(), "http://example.com/a?b=1");
        let c = Content::Url {
            url: "mailto:hola@example.com".into(),
        };
        assert_eq!(c.build().unwrap(), "mailto:hola@example.com");
    }

    #[test]
    fn text_preserves_newlines_and_accents() {
        let c = Content::Text {
            text: "Hola, ¿qué tal?\nLínea 2".into(),
        };
        assert_eq!(c.build().unwrap(), "Hola, ¿qué tal?\nLínea 2");
    }

    #[test]
    fn vcard_escapes_special_chars() {
        let c = Content::Vcard {
            first_name: "Marco; Antonio".into(),
            last_name: "Gallegos, Jr.".into(),
            company: "Soul 23\\Media".into(),
            job_title: "CEO".into(),
            mobile: "+52 55 1234 5678".into(),
            work_phone: String::new(),
            email: "marco@example.com".into(),
            website: "https://soul23.mx".into(),
            street: "Av. Reforma 1".into(),
            city: "CDMX".into(),
            state: "CDMX".into(),
            postal_code: "06000".into(),
            country: "México".into(),
            note: "Línea 1\nLínea 2".into(),
        };
        let text = c.build().unwrap();
        assert!(text.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\n"));
        assert!(text.contains("N:Gallegos\\, Jr.;Marco\\; Antonio;;;"));
        assert!(text.contains("ORG:Soul 23\\\\Media"));
        assert!(text.contains("NOTE:Línea 1\\nLínea 2"));
        assert!(text.ends_with("END:VCARD\r\n"));
        assert!(!text.contains("\n\n"));
    }

    #[test]
    fn wifi_escapes_all_reserved() {
        let c = Content::Wifi {
            ssid: "Café; \"5G\"".into(),
            password: "p:a,s\\s".into(),
            security: "WPA".into(),
            hidden: true,
        };
        assert_eq!(
            c.build().unwrap(),
            "WIFI:T:WPA;S:Café\\; \\\"5G\\\";P:p\\:a\\,s\\\\s;H:true;;"
        );
        let c = Content::Wifi {
            ssid: "Abierta".into(),
            password: "x".into(),
            security: "nopass".into(),
            hidden: false,
        };
        assert_eq!(c.build().unwrap(), "WIFI:T:nopass;S:Abierta;H:false;;");
    }

    #[test]
    fn email_url_encodes() {
        let c = Content::Email {
            to: "hola+qr@example.com".into(),
            subject: "Hola mundo & más".into(),
            body: "Línea 1\nLínea 2".into(),
        };
        assert_eq!(
            c.build().unwrap(),
            "mailto:hola+qr@example.com?subject=Hola%20mundo%20%26%20m%C3%A1s&body=L%C3%ADnea%201%0AL%C3%ADnea%202"
        );
    }

    #[test]
    fn phone_sms_whatsapp_location() {
        assert_eq!(
            Content::Phone {
                number: "+52 55 1234".into()
            }
            .build()
            .unwrap(),
            "tel:+52 55 1234"
        );
        assert_eq!(
            Content::Sms {
                number: "+521".into(),
                message: "Hola".into()
            }
            .build()
            .unwrap(),
            "SMSTO:+521:Hola"
        );
        assert_eq!(
            Content::Whatsapp {
                number: "+52 (55) 1234-5678".into(),
                message: "Hola, ¿qué tal?".into()
            }
            .build()
            .unwrap(),
            "https://wa.me/525512345678?text=Hola%2C%20%C2%BFqu%C3%A9%20tal%3F"
        );
        assert_eq!(
            Content::Location {
                lat: "19.4326".into(),
                lon: "-99.1332".into()
            }
            .build()
            .unwrap(),
            "geo:19.4326,-99.1332"
        );
    }

    #[test]
    fn event_builds_vcalendar() {
        let c = Content::Event {
            title: "Cumpleaños; de Ana".into(),
            start: "2026-06-01T10:30".into(),
            end: "2026-06-01T12:00".into(),
            location: "Casa, CDMX".into(),
            description: "Llevar regalo".into(),
        };
        let text = c.build().unwrap();
        assert!(text.contains("DTSTART:20260601T103000\r\n"));
        assert!(text.contains("DTEND:20260601T120000\r\n"));
        assert!(text.contains("SUMMARY:Cumpleaños\\; de Ana"));
        assert!(text.contains("LOCATION:Casa\\, CDMX"));
        assert!(text.ends_with("END:VCALENDAR\r\n"));
    }

    #[test]
    fn event_all_day() {
        let c = Content::Event {
            title: "Feriado".into(),
            start: "2026-06-01".into(),
            end: String::new(),
            location: String::new(),
            description: String::new(),
        };
        let text = c.build().unwrap();
        assert!(text.contains("DTSTART;VALUE=DATE:20260601"));
        assert!(!text.contains("DTEND"));
    }

    #[test]
    fn empty_content_is_error() {
        assert!(Content::Text { text: "   ".into() }.build().is_err());
    }
}
