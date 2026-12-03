//! Shader, CPU fallback and frame-loop tests.

use penoos_ui_3d_core::{Geometry, Node, Scene};
use penoos_ui_webgl_api::{
    CpuFrameRenderer, FrameLoop, FrameRenderer, RenderPolicy, Shader, Stage, validate_shader,
};

fn scene() -> Scene {
    let mut scene = Scene::new(1.0);
    scene.add(Node::mesh(1, Geometry::cube()));
    scene
}

#[test]
fn shaders_must_write_an_output_and_may_not_include_system_calls() {
    assert!(
        validate_shader(&Shader {
            stage: Stage::Vertex,
            source: "void main(){gl_Position=vec4(0.);}".into()
        })
        .is_ok()
    );
    assert!(
        validate_shader(&Shader {
            stage: Stage::Fragment,
            source: "void main(){gl_FragColor=vec4(1.);}".into()
        })
        .is_ok()
    );
}

#[test]
fn shader_validation_finds_missing_and_forbidden_output() {
    assert!(
        validate_shader(&Shader {
            stage: Stage::Fragment,
            source: "void main(){}".into()
        })
        .is_err()
    );
    assert!(
        validate_shader(&Shader {
            stage: Stage::Vertex,
            source: "void main(){gl_Position=vec4(1.);#include \"x\"}".into()
        })
        .is_err()
    );
    assert!(
        validate_shader(&Shader {
            stage: Stage::Vertex,
            source: "void main(){system(\"rm -rf /\");gl_Position=vec4(1.);}".into()
        })
        .is_err()
    );
}

#[test]
fn the_loop_uses_gpu_when_available_and_cpu_when_not() {
    let looped = FrameLoop::new(RenderPolicy::GpuWithCpuFallback);
    assert_eq!(looped.mode(true), penoos_ui_3d_core::RendererMode::Gpu);
    assert_eq!(looped.mode(false), penoos_ui_3d_core::RendererMode::Cpu);
    assert_eq!(
        FrameLoop::new(RenderPolicy::CpuOnly).mode(true),
        penoos_ui_3d_core::RendererMode::Cpu
    );
}

#[test]
fn cpu_fallback_reports_triangle_and_frame_work() {
    let mut renderer = CpuFrameRenderer;
    let scene = scene();
    let stats = renderer.render(&scene);
    assert_eq!(stats.triangles, 12);
    assert_eq!(stats.draw_calls, 1);
    assert!(stats.ms > 0.0);
}

#[test]
fn the_loop_reports_whether_a_frame_stays_in_budget() {
    let looped = FrameLoop::new(RenderPolicy::CpuOnly);
    let mut renderer = CpuFrameRenderer;
    let scene = scene();
    let (stats, within) = looped.run(&mut renderer, &scene);
    assert_eq!(stats.triangles, 12);
    assert!(
        within || stats.ms > 16.67,
        "the result reflects the measured budget"
    );
}
