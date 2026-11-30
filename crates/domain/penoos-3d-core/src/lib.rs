//! Dependency-free 3D scene core.
//!
//! It owns the scene graph, cameras, geometry kinds and frame budgets. Painting is a backend:
//! WebGL, Vulkan/Metal/native GPU or a CPU rasterizer all consume the same `Scene` and `Camera`.
//! The core contains no unsafe code and no graphics API dependency.

use std::fmt;

/// A 3D vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// X.
    pub x: f32,
    /// Y.
    pub y: f32,
    /// Z.
    pub z: f32,
}

impl Vec3 {
    /// A vector.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Euler angles in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotation {
    /// Rotation around X.
    pub x: f32,
    /// Rotation around Y.
    pub y: f32,
    /// Rotation around Z.
    pub z: f32,
}

/// A node transform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// Position.
    pub position: Vec3,
    /// Rotation.
    pub rotation: Rotation,
    /// Scale.
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::default(),
            rotation: Rotation::default(),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}

/// A simple mesh vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// Position.
    pub position: Vec3,
    /// Normal.
    pub normal: Vec3,
    /// UV coordinate.
    pub uv: (f32, f32),
}

/// Geometry that a backend can upload.
#[derive(Clone, Debug, PartialEq)]
pub struct Geometry {
    /// The vertices.
    pub vertices: Vec<Vertex>,
    /// Triangle indices.
    pub indices: Vec<u32>,
}

impl Geometry {
    /// An empty geometry.
    pub fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// A unit cube split into triangles.
    pub fn cube() -> Self {
        let positions = [
            (-1.0, -1.0, -1.0),
            (1.0, -1.0, -1.0),
            (1.0, 1.0, -1.0),
            (-1.0, 1.0, -1.0),
            (-1.0, -1.0, 1.0),
            (1.0, -1.0, 1.0),
            (1.0, 1.0, 1.0),
            (-1.0, 1.0, 1.0),
        ];
        let vertices = positions
            .iter()
            .map(|(x, y, z)| Vertex {
                position: Vec3::new(*x, *y, *z),
                normal: Vec3::new(*x, *y, *z),
                uv: ((x + 1.0) * 0.5, (y + 1.0) * 0.5),
            })
            .collect();
        let indices = vec![
            0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6, 0, 4, 5, 0, 5, 1, 3, 2, 6, 3, 6, 7, 1, 5, 6, 1, 6,
            2, 0, 3, 7, 0, 7, 4,
        ];
        Self { vertices, indices }
    }

    /// Triangle count.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// A renderable node.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Stable node id.
    pub id: u64,
    /// Transform.
    pub transform: Transform,
    /// Geometry. `None` is a group node.
    pub geometry: Option<Geometry>,
    /// Child nodes.
    pub children: Vec<Node>,
}

impl Node {
    /// A group node.
    pub fn group(id: u64) -> Self {
        Self {
            id,
            transform: Transform::default(),
            geometry: None,
            children: Vec::new(),
        }
    }

    /// A mesh node.
    pub fn mesh(id: u64, geometry: Geometry) -> Self {
        Self {
            id,
            transform: Transform::default(),
            geometry: Some(geometry),
            children: Vec::new(),
        }
    }
}

/// A camera.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// Eye position.
    pub position: Vec3,
    /// Point it looks at.
    pub target: Vec3,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Aspect ratio.
    pub aspect: f32,
    /// Near plane.
    pub near: f32,
    /// Far plane.
    pub far: f32,
}

impl Camera {
    /// A perspective camera.
    pub fn perspective(aspect: f32) -> Self {
        Self {
            position: Vec3::new(3.0, 2.0, 5.0),
            target: Vec3::default(),
            fov_y: 45.0_f32.to_radians(),
            aspect,
            near: 0.01,
            far: 100.0,
        }
    }
}

/// Renderer policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererMode {
    /// GPU rendering.
    Gpu,
    /// CPU fallback. It stays correct when WebGL or a GPU is unavailable.
    Cpu,
}

/// Frame and performance budget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameBudget {
    /// Target milliseconds per frame.
    pub ms: f64,
    /// Maximum draw calls.
    pub draw_calls: usize,
    /// Maximum triangles.
    pub triangles: usize,
}

impl Default for FrameBudget {
    fn default() -> Self {
        Self {
            ms: 16.67,
            draw_calls: 2_000,
            triangles: 1_000_000,
        }
    }
}

/// A profiling frame.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameStats {
    /// Milliseconds spent.
    pub ms: f64,
    /// Draw calls.
    pub draw_calls: usize,
    /// Triangles drawn.
    pub triangles: usize,
}

impl FrameStats {
    /// Returns true when the frame stays inside `budget`.
    pub fn within(&self, budget: FrameBudget) -> bool {
        self.ms <= budget.ms
            && self.draw_calls <= budget.draw_calls
            && self.triangles <= budget.triangles
    }
}

/// A scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Root nodes.
    pub roots: Vec<Node>,
    /// Camera.
    pub camera: Camera,
    /// Preferred renderer mode.
    pub preferred: RendererMode,
}

impl Scene {
    /// A scene with one camera and no nodes.
    pub fn new(aspect: f32) -> Self {
        Self {
            roots: Vec::new(),
            camera: Camera::perspective(aspect),
            preferred: RendererMode::Gpu,
        }
    }

    /// Adds `node` and returns a reference-free index.
    pub fn add(&mut self, node: Node) {
        self.roots.push(node);
    }

    /// Counts every triangle in every mesh.
    pub fn triangle_count(&self) -> usize {
        fn walk(node: &Node) -> usize {
            node.geometry.as_ref().map_or(0, Geometry::triangle_count)
                + node.children.iter().map(walk).sum::<usize>()
        }
        self.roots.iter().map(walk).sum()
    }
}

/// A scene error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneError {
    /// A node id was used twice.
    DuplicateId(u64),
    /// A geometry has no vertices or unaligned indices.
    InvalidGeometry(String),
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate scene node id {id}"),
            Self::InvalidGeometry(m) => write!(f, "invalid geometry: {m}"),
        }
    }
}

impl std::error::Error for SceneError {}

/// One animation keyframe.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    /// Time in milliseconds.
    pub time_ms: f64,
    /// Transform at this time.
    pub transform: Transform,
}

/// A property animation clip.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationClip {
    /// Node that is animated.
    pub node_id: u64,
    /// Ordered keyframes.
    pub keyframes: Vec<Keyframe>,
}

impl AnimationClip {
    /// Samples the transform at `time_ms`.
    pub fn sample(&self, time_ms: f64) -> Transform {
        if self.keyframes.is_empty() {
            return Transform::default();
        }
        if time_ms <= self.keyframes[0].time_ms {
            return self.keyframes[0].transform;
        }
        for pair in self.keyframes.windows(2) {
            if time_ms <= pair[1].time_ms {
                let span = (pair[1].time_ms - pair[0].time_ms).max(f64::EPSILON);
                let t = ((time_ms - pair[0].time_ms) / span).clamp(0.0, 1.0) as f32;
                let a = pair[0].transform;
                let b = pair[1].transform;
                let mix = |x: f32, y: f32| x + (y - x) * t;
                return Transform {
                    position: Vec3::new(
                        mix(a.position.x, b.position.x),
                        mix(a.position.y, b.position.y),
                        mix(a.position.z, b.position.z),
                    ),
                    rotation: Rotation {
                        x: mix(a.rotation.x, b.rotation.x),
                        y: mix(a.rotation.y, b.rotation.y),
                        z: mix(a.rotation.z, b.rotation.z),
                    },
                    scale: Vec3::new(
                        mix(a.scale.x, b.scale.x),
                        mix(a.scale.y, b.scale.y),
                        mix(a.scale.z, b.scale.z),
                    ),
                };
            }
        }
        self.keyframes
            .last()
            .map_or(Transform::default(), |k| k.transform)
    }
}

/// Progressive model update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamChunk {
    /// Byte offset.
    pub offset: u64,
    /// Chunk length.
    pub length: u64,
    /// Whether this is the final chunk.
    pub final_chunk: bool,
}

/// Validates the scene graph and every geometry.
pub fn validate(scene: &Scene) -> Result<(), SceneError> {
    fn walk(node: &Node, seen: &mut Vec<u64>) -> Result<(), SceneError> {
        if seen.contains(&node.id) {
            return Err(SceneError::DuplicateId(node.id));
        }
        seen.push(node.id);
        if let Some(geometry) = &node.geometry {
            if geometry.vertices.is_empty() || !geometry.indices.len().is_multiple_of(3) {
                return Err(SceneError::InvalidGeometry(format!("node {}", node.id)));
            }
            if geometry
                .indices
                .iter()
                .any(|i| *i as usize >= geometry.vertices.len())
            {
                return Err(SceneError::InvalidGeometry(format!(
                    "node {} has an out-of-range index",
                    node.id
                )));
            }
        }
        for child in &node.children {
            walk(child, seen)?;
        }
        Ok(())
    }

    /// One animation keyframe.
    #[allow(dead_code)]
    #[derive(Clone, Debug, PartialEq)]
    pub struct Keyframe {
        /// Time in milliseconds.
        pub time_ms: f64,
        /// Transform at this time.
        pub transform: Transform,
    }

    /// A property animation clip.
    #[allow(dead_code)]
    #[derive(Clone, Debug, PartialEq)]
    pub struct AnimationClip {
        /// Node that is animated.
        pub node_id: u64,
        /// Ordered keyframes.
        pub keyframes: Vec<Keyframe>,
    }

    #[allow(dead_code)]
    impl AnimationClip {
        /// The transform at `time_ms`, linear between keyframes.
        pub fn sample(&self, time_ms: f64) -> Transform {
            if self.keyframes.is_empty() {
                return Transform::default();
            }
            if time_ms <= self.keyframes[0].time_ms {
                return self.keyframes[0].transform;
            }
            for pair in self.keyframes.windows(2) {
                if time_ms <= pair[1].time_ms {
                    let span = (pair[1].time_ms - pair[0].time_ms).max(f64::EPSILON);
                    let t = ((time_ms - pair[0].time_ms) / span).clamp(0.0, 1.0) as f32;
                    let a = pair[0].transform;
                    let b = pair[1].transform;
                    let mix = |x: f32, y: f32| x + (y - x) * t;
                    return Transform {
                        position: Vec3::new(
                            mix(a.position.x, b.position.x),
                            mix(a.position.y, b.position.y),
                            mix(a.position.z, b.position.z),
                        ),
                        rotation: Rotation {
                            x: mix(a.rotation.x, b.rotation.x),
                            y: mix(a.rotation.y, b.rotation.y),
                            z: mix(a.rotation.z, b.rotation.z),
                        },
                        scale: Vec3::new(
                            mix(a.scale.x, b.scale.x),
                            mix(a.scale.y, b.scale.y),
                            mix(a.scale.z, b.scale.z),
                        ),
                    };
                }
            }
            self.keyframes
                .last()
                .map_or(Transform::default(), |k| k.transform)
        }
    }

    /// Progressive model update.
    #[allow(dead_code)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct StreamChunk {
        /// Byte offset.
        pub offset: u64,
        /// Chunk length.
        pub length: u64,
        /// Whether this is the final chunk.
        pub final_chunk: bool,
    }
    let mut seen = Vec::new();
    for root in &scene.roots {
        walk(root, &mut seen)?;
    }
    Ok(())
}
