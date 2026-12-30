use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*};
mod dock;
mod menu;
mod ui;

#[cfg(test)]
mod tests;

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        menu::set_up(cx);
        let bounds = Bounds::centered(None, ui::window_size(None), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Docking".into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        let window = cx.open_window(options, |window, cx| {
            cx.new(|cx| ui::SettingsView::new(window, cx))
        });
        cx.spawn(async move |_cx| {
            if let Err(e) = window.await {
                eprintln!("Couldn't open the window: {e:?}");
            }
        })
        .detach();
        cx.activate(true);
    });
}
