mod app;

use std::borrow::Cow;

use gpui::{
    prelude::*, px, App, Application, AssetSource, Bounds, KeyBinding, Result, SharedString,
    WindowBounds, WindowOptions,
};
use gpui_component::{Root, Theme};

pub use app::QrApp;

/// Iconos SVG incrustados en el binario. Se usan en los botones de acción y
/// se cargan a través de la fuente de assets de GPUI.
struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            app::icons::EXPORT_SVG => include_bytes!("../assets/icons/download.svg"),
            app::icons::EXPORT_PNG => include_bytes!("../assets/icons/image-down.svg"),
            app::icons::COPY => include_bytes!("../assets/icons/copy.svg"),
            app::icons::FOLDER_OPEN => include_bytes!("../assets/icons/folder-open.svg"),
            app::icons::TRASH => include_bytes!("../assets/icons/trash.svg"),
            app::icons::SAVE => include_bytes!("../assets/icons/save.svg"),
            app::icons::SUN => include_bytes!("../assets/icons/sun.svg"),
            app::icons::MOON => include_bytes!("../assets/icons/moon.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-s", app::ExportSvg, None),
        KeyBinding::new("shift-cmd-s", app::ExportPng, None),
        KeyBinding::new("cmd-c", app::CopySvg, None),
        KeyBinding::new("cmd-q", app::Quit, None),
    ]);
}

fn main() {
    let app = Application::new().with_assets(Assets);
    app.run(|cx| {
        gpui_component::init(cx);
        Theme::sync_system_appearance(None, cx);
        bind_keys(cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    gpui::size(px(1240.), px(840.)),
                    cx,
                ))),
                window_min_size: Some(gpui::size(px(980.), px(640.))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("QR Style".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| QrApp::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .expect("no se pudo abrir la ventana");
        cx.activate(true);
    });
}
