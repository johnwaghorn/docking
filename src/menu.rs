use gpui::{App, KeyBinding, Menu, MenuItem, actions};

actions!(docking, [Quit, CloseWindow]);

pub fn set_up(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &CloseWindow, cx| cx.defer(close_window));
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]);
    cx.set_menus([
        Menu::new("Docking").items([MenuItem::action("Quit Docking", Quit)]),
        Menu::new("Window").items([MenuItem::action("Close", CloseWindow)]),
    ]);
}

fn close_window(cx: &mut App) {
    if let Some(window) = cx.active_window()
        && let Err(e) = window.update(cx, |_, window, _| window.remove_window())
    {
        eprintln!("Couldn't close the window: {e}");
    }
}
