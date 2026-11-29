use penoos_macros::view;
use penoos_view::mount;
use penoos_view::testing::RecordingRenderer;

fn main() {
    let _ = mount(view! { <ul><For each={vec![1]} key={|n| *n}><li>"x"</li></For></ul> }, RecordingRenderer::new());
}
