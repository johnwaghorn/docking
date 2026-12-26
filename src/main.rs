use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
mod dock;
mod ui;

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_window_closed(|cx| {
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
        if let Err(e) = cx.open_window(options, |_window, cx| cx.new(|_cx| ui::SettingsView::new()))
        {
            eprintln!("Couldn't open the window: {e:?}");
        }
        cx.activate(true);
    });
}
