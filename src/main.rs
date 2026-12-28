use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
mod dock;
mod ui;

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(420.), px(434.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Docking".into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        let window = cx.open_window(options, |_window, cx| cx.new(|_cx| ui::SettingsView::new()));
        cx.spawn(async move |_cx| {
            if let Err(e) = window.await {
                eprintln!("Couldn't open the window: {e:?}");
            }
        })
        .detach();
        cx.activate(true);
    });
}
