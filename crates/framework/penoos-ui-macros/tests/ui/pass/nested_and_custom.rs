use penoos_ui_macros::view;
use penoos_ui_view::mount;
use penoos_ui_view::testing::RecordingRenderer;

fn main() {
    let _ = mount(
        view! { <section><input type="text" /><custom:my-card>"x"</custom:my-card></section> },
        RecordingRenderer::new(),
    );
}
