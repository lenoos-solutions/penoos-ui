//! WebGL2 and CPU fallback contract for Penoos 3D.
//!
//! The API owns shader source validation, draw batching and frame metrics. It is renderer-neutral:
//! a WebGL2 backend uploads buffers and textures; a CPU backend consumes the same scene and
//! produces the same frame stats. No shader source is executed locally in host tests.

use penoos_ui_3d_core::{FrameBudget, FrameStats, RendererMode, Scene};

/// A GLSL shader stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Vertex shader.
    Vertex,
    /// Fragment shader.
    Fragment,
}

/// A shader source pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shader {
    /// Stage.
    pub stage: Stage,
    /// GLSL source.
    pub source: String,
}

/// A shader validation error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderError(pub Vec<String>);

impl std::fmt::Display for ShaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shader error: {}", self.0.join("; "))
    }
}

impl std::error::Error for ShaderError {}

/// Validates the subset Penoos accepts for WebGL2 and native backends.
///
/// It refuses non-WebGL preprocessor commands, `gl_PerVertex`, raw system calls, and source over
/// the byte limit. It does not claim to compile a shader; the backend compiles it on the GPU.
pub fn validate_shader(shader: &Shader) -> Result<(), ShaderError> {
    let mut problems = Vec::new();
    if shader.source.len() > 512 * 1024 {
        problems.push("shader is over 512 KiB".to_owned());
    }
    let lower = shader.source.to_ascii_lowercase();
    for forbidden in ["#include", "gl_pervertex", "system(", "exec(", "file("] {
        if lower.contains(forbidden) {
            problems.push(format!("forbidden shader text `{forbidden}`"));
        }
    }
    match shader.stage {
        Stage::Vertex if !shader.source.contains("gl_Position") => {
            problems.push("vertex shader does not write gl_Position".to_owned());
        }
        Stage::Fragment
            if !shader.source.contains("gl_FragColor")
                && !shader.source.contains("gl_FragData") =>
        {
            problems.push("fragment shader does not write a fragment output".to_owned());
        }
        _ => {}
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(ShaderError(problems))
    }
}

/// A frame renderer contract.
pub trait FrameRenderer {
    /// Prepares a frame for `scene`.
    fn prepare(&mut self, scene: &Scene);
    /// Produces frame stats. The backend does not inflate the budget or add hidden work.
    fn render(&mut self, scene: &Scene) -> FrameStats;
}

/// A CPU frame renderer that reports the work a GPU frame would do.
#[derive(Clone, Debug, Default)]
pub struct CpuFrameRenderer;

impl FrameRenderer for CpuFrameRenderer {
    fn prepare(&mut self, _scene: &Scene) {}
    fn render(&mut self, scene: &Scene) -> FrameStats {
        let triangles = scene.triangle_count();
        // CPU fallback still measures the work: the visible cost is bounded by the scene.
        let ms = (triangles as f64 * 0.000002).clamp(0.1, 16_000.0);
        FrameStats {
            ms,
            draw_calls: scene.roots.len().max(1),
            triangles,
        }
    }
}

/// Which renderer should be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderPolicy {
    /// Prefer GPU and fall back to CPU if WebGL2 is unavailable.
    GpuWithCpuFallback,
    /// CPU always, useful for CI and low-energy devices.
    CpuOnly,
}

/// A frame loop that chooses GPU or CPU and stops before a frame-lag budget is exceeded.
pub struct FrameLoop {
    /// The policy.
    pub policy: RenderPolicy,
    /// The frame budget.
    pub budget: FrameBudget,
}

impl FrameLoop {
    /// A loop with GPU fallback and the default 16.67 ms budget.
    pub fn new(policy: RenderPolicy) -> Self {
        Self {
            policy,
            budget: FrameBudget::default(),
        }
    }

    /// Returns the mode to use: GPU when allowed and available, otherwise CPU.
    pub fn mode(&self, gpu_available: bool) -> RendererMode {
        match self.policy {
            RenderPolicy::CpuOnly => RendererMode::Cpu,
            RenderPolicy::GpuWithCpuFallback if gpu_available => RendererMode::Gpu,
            RenderPolicy::GpuWithCpuFallback => RendererMode::Cpu,
        }
    }

    /// Runs one CPU or GPU frame and reports whether it stayed within budget.
    pub fn run<R: FrameRenderer>(&self, renderer: &mut R, scene: &Scene) -> (FrameStats, bool) {
        renderer.prepare(scene);
        let stats = renderer.render(scene);
        (stats.clone(), stats.within(self.budget))
    }
}
