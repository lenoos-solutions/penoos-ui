//! 3D scene graph, camera and frame budget tests.

use penoos_ui_3d_core::{
    FrameBudget, FrameStats, Geometry, Node, RendererMode, Scene, SceneError, Transform, Vec3,
    validate,
};

#[test]
fn a_scene_has_a_perspective_camera_and_a_cube() {
    let mut scene = Scene::new(16.0 / 9.0);
    let cube = Node::mesh(1, Geometry::cube());
    scene.add(cube);
    assert_eq!(scene.triangle_count(), 12);
    assert_eq!(scene.camera.aspect, 16.0 / 9.0);
    assert_eq!(scene.preferred, RendererMode::Gpu);
    assert!(validate(&scene).is_ok());
}

#[test]
fn duplicate_ids_and_bad_indices_are_rejected() {
    let mut scene = Scene::new(1.0);
    scene.add(Node::mesh(1, Geometry::cube()));
    scene.add(Node::mesh(1, Geometry::cube()));
    assert_eq!(validate(&scene), Err(SceneError::DuplicateId(1)));

    let mut bad = Scene::new(1.0);
    bad.add(Node::mesh(
        2,
        Geometry {
            vertices: vec![],
            indices: vec![0, 1, 2],
        },
    ));
    assert!(matches!(
        validate(&bad),
        Err(SceneError::InvalidGeometry(_))
    ));
}

#[test]
fn groups_keep_children_and_transforms_are_explicit() {
    let mut group = Node::group(1);
    group.transform.position = Vec3::new(1.0, 2.0, 3.0);
    group.children.push(Node::mesh(2, Geometry::cube()));
    let mut scene = Scene::new(1.0);
    scene.add(group);
    assert_eq!(scene.triangle_count(), 12);
    assert_eq!(scene.roots[0].transform.position.z, 3.0);
    assert_eq!(Transform::default().scale, Vec3::new(1.0, 1.0, 1.0));
}

#[test]
fn frame_stats_enforce_ms_draw_calls_and_triangles() {
    let budget = FrameBudget {
        ms: 16.67,
        draw_calls: 100,
        triangles: 1_000,
    };
    assert!(
        FrameStats {
            ms: 16.0,
            draw_calls: 50,
            triangles: 900
        }
        .within(budget)
    );
    assert!(
        !FrameStats {
            ms: 17.0,
            draw_calls: 50,
            triangles: 900
        }
        .within(budget)
    );
    assert!(
        !FrameStats {
            ms: 16.0,
            draw_calls: 101,
            triangles: 900
        }
        .within(budget)
    );
    assert!(
        !FrameStats {
            ms: 16.0,
            draw_calls: 50,
            triangles: 1001
        }
        .within(budget)
    );
}

#[test]
fn animation_clips_interpolate_position_rotation_and_scale() {
    use penoos_ui_3d_core::{AnimationClip, Keyframe, Vec3};
    let a = Transform::default();
    let mut b = a;
    b.position = Vec3::new(10.0, 0.0, 0.0);
    b.rotation.y = 1.0;
    b.scale = Vec3::new(2.0, 2.0, 2.0);
    let clip = AnimationClip {
        node_id: 1,
        keyframes: vec![
            Keyframe {
                time_ms: 0.0,
                transform: a,
            },
            Keyframe {
                time_ms: 1000.0,
                transform: b,
            },
        ],
    };
    let mid = clip.sample(500.0);
    assert_eq!(mid.position.x, 5.0);
    assert_eq!(mid.rotation.y, 0.5);
    assert_eq!(mid.scale.x, 1.5);
}
