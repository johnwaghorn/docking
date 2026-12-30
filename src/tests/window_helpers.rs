use crate::ui::SettingsView;
use gpui::{Modifiers, TestAppContext, VisualTestContext};

pub fn open_settings(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let (_view, cx) = cx.add_window_view(SettingsView::new);
    cx
}

pub fn click(cx: &mut VisualTestContext, button: &'static str) {
    cx.run_until_parked();
    let bounds = cx.debug_bounds(button);
    assert!(bounds.is_some(), "couldn't find the button '{button}'");
    if let Some(bounds) = bounds {
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    }
}
