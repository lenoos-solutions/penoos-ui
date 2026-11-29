use penoos_macros::view;
use penoos_view::mount;
use penoos_view::testing::RecordingRenderer;

fn main() {
    let _ = mount(view! { <div><span>"x"</div> }, RecordingRenderer::new());
}
