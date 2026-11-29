use penoos_macros::view;
use penoos_view::mount;
use penoos_view::testing::RecordingRenderer;

fn main() {
    let _ = mount(
        view! { <a on:touchstart.passive.prevent={|| {}}></a> },
        RecordingRenderer::new(),
    );
}
