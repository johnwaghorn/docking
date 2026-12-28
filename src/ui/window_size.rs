use gpui::{Pixels, Size, px, size};

use super::banner::Problem;

const WIDTH: Pixels = px(420.);
const HEIGHT: Pixels = px(366.);
const HEIGHT_WITH_BANNER: Pixels = px(420.);

pub fn window_size(problem: Option<Problem>) -> Size<Pixels> {
    let height = if problem.is_some() {
        HEIGHT_WITH_BANNER
    } else {
        HEIGHT
    };
    size(WIDTH, height)
}
