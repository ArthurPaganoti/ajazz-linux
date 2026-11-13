mod app;
mod device_state;
mod system_layout;
mod theme;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::app::AjazzApplication;

rust_i18n::i18n!("locales", fallback = "en");

const WINDOW_WIDTH: f32 = 1240.0;
const WINDOW_HEIGHT: f32 = 820.0;

fn select_initial_language() {
    let system_locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    let language = if system_locale.starts_with("pt") {
        "pt-BR"
    } else {
        "en"
    };
    rust_i18n::set_locale(language);
}

fn main() {
    select_initial_language();
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
        let window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("AJAZZ Linux".into()),
                    ..Default::default()
                }),
                app_id: Some("ajazz-linux".to_owned()),
                ..Default::default()
            },
            |_, cx| cx.new(AjazzApplication::new),
        );
        if window.is_err() {
            eprintln!("could not open the main window");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}
