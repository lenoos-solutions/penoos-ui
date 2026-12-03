use penoos_ui_macros::view;
use penoos_ui_view::mount;
use penoos_ui_view::testing::RecordingRenderer;

fn main() {
    let _ = mount(view! { <div></div><span></span> }, RecordingRenderer::new());
}
