use std::path::PathBuf;

use qrstyle_core::{
    generate, verify, BodyShape, ClearShape, Content, EyeFrame, EyePupil, Logo, LogoClip, Style,
};

fn snapshots_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
}

fn logo_svg() -> Logo {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="30" fill="#229ED9"/><path d="M46 18 18 31l12 4 2 13 6-9 10 7z" fill="#fff"/></svg>"##;
    let (data, mime) = qrstyle_core::svg::sanitize_logo_data(svg, "image/svg+xml").unwrap();
    Logo {
        data,
        mime,
        size_pct: 20.0,
        clear_margin: 1,
        clear_shape: ClearShape::Circle,
        bg_enabled: true,
        bg_color: "#FFFFFF".into(),
        clip: LogoClip::Circle,
    }
}

#[test]
fn svg_snapshots_for_each_shape() {
    let update = std::env::var("UPDATE_SNAPSHOTS").is_ok();
    std::fs::create_dir_all(snapshots_dir()).unwrap();
    for shape in BodyShape::ALL {
        let style = Style {
            shape,
            logo: None,
            ..Default::default()
        };
        let qr = generate(
            &Content::Url {
                url: "https://soul23.mx".into(),
            },
            &style,
        )
        .unwrap();
        let path = snapshots_dir().join(format!("shape_{}.svg", shape.id()));
        if update {
            std::fs::write(&path, &qr.svg).unwrap();
        } else {
            let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
                panic!(
                    "falta {}; ejecuta UPDATE_SNAPSHOTS=1 cargo test",
                    path.display()
                )
            });
            assert_eq!(qr.svg, expected, "snapshot distinto: {}", path.display());
        }
    }
}

#[test]
fn roundtrip_shapes_frames_and_logo() {
    let content = Content::Text {
        text: "https://soul23.mx".into(),
    };
    for shape in BodyShape::ALL {
        for frame in EyeFrame::ALL {
            for with_logo in [false, true] {
                let style = Style {
                    shape,
                    eye_frame: frame,
                    eye_pupil: EyePupil::Rounded,
                    logo: with_logo.then(logo_svg),
                    ..Default::default()
                };
                let qr = generate(&content, &style).unwrap();
                let result = verify(&qr);
                assert!(
                    result.ok,
                    "no se pudo leer shape={} frame={} logo={} -> {:?}",
                    shape.id(),
                    frame.id(),
                    with_logo,
                    result.cause
                );
            }
        }
    }
}

#[test]
fn roundtrip_pupils() {
    let content = Content::Text {
        text: "https://soul23.mx".into(),
    };
    for pupil in EyePupil::ALL {
        for frame in EyeFrame::ALL {
            let style = Style {
                eye_pupil: pupil,
                eye_frame: frame,
                ..Default::default()
            };
            let qr = generate(&content, &style).unwrap();
            let result = verify(&qr);
            assert!(
                result.ok,
                "no se pudo leer frame={} pupil={} -> {:?}",
                frame.id(),
                pupil.id(),
                result.cause
            );
        }
    }
}
