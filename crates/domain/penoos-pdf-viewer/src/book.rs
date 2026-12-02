//! Page kinds and the pure geometry of a page turned with the pointer.
//!
//! A soft leaf is drawn as a base that rotates about the spine, and a crease that runs from the
//! spine, at the height where the page was grabbed, to the pointer. The painter reflects the part
//! of the leaf beyond the crease across it, so the free corner curls over. This is a two-piece fold
//! that approximates a bent sheet. A hard or divider leaf is a rigid board: it rotates about the
//! spine and has no crease.

use std::f64::consts::PI;

use crate::flip::{sheet_geometry, Side};

/// Distance below which the pointer counts as sitting on the anchor, in device units.
const ANCHOR_EPSILON: f64 = 1e-9;

/// What a page is in a book turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageKind {
    /// A flexible sheet that bends with a curl. The default.
    #[default]
    Soft,
    /// A cover board. It turns as a rigid sheet and does not bend.
    Hard,
    /// A blank separator. It turns as a rigid sheet and takes no content.
    Divider,
}

impl PageKind {
    /// Whether a leaf with this page turns as a rigid board.
    pub fn is_rigid(self) -> bool {
        self != PageKind::Soft
    }
}

/// The pose of a soft leaf. Lengths are in device units, measured from the spine (x) and the top
/// of the page (y). The leaf's rest side is positive x, and a lifted leaf goes negative past the
/// spine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurlPose {
    /// Rotation of the base about the spine, from 0 at rest to pi fully turned.
    pub angle_rad: f64,
    /// The face toward the viewer.
    pub visible_side: Side,
    /// Apparent width of the base as a fraction of the page width, `|cos(angle)|`.
    pub width_scale: f64,
    /// Direction of the crease in the page plane, in `0..pi`. 0 is along the spine's horizontal.
    pub fold_angle_rad: f64,
    /// x of the crease midpoint, from the spine.
    pub fold_x: f64,
    /// y of the crease midpoint, from the top of the page.
    pub fold_y: f64,
}

/// The pose of a rigid leaf: a board that rotates about the spine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidPose {
    /// Rotation about the spine, from 0 at rest to pi fully turned.
    pub angle_rad: f64,
    /// The face toward the viewer.
    pub visible_side: Side,
}

/// The rigid pose at `progress` in 0..=1. Values outside the range are clamped.
pub fn rigid_geometry(progress: f64) -> RigidPose {
    let sheet = sheet_geometry(progress);
    RigidPose {
        angle_rad: sheet.angle_rad,
        visible_side: sheet.visible_side,
    }
}

/// The curl pose of a soft leaf at `progress` in 0..=1, for a page of `width` by `height` device
/// units. The base turns as [`rigid_geometry`] does, and the pointer sits on the leaf at
/// `(width * cos(angle), pointer_y)`. The crease runs from the spine at `anchor_y` to that point.
/// `anchor_y` and `pointer_y` are measured from the top of the page and clamped to it.
///
/// When the pointer sits on the anchor the crease has no direction, so it is taken as vertical.
pub fn curl_geometry(
    progress: f64,
    width: f64,
    height: f64,
    anchor_y: f64,
    pointer_y: f64,
) -> CurlPose {
    let sheet = sheet_geometry(progress);
    let anchor = (0.0, anchor_y.clamp(0.0, height));
    let pointer = (width * sheet.angle_rad.cos(), pointer_y.clamp(0.0, height));
    let (dx, dy) = (pointer.0 - anchor.0, pointer.1 - anchor.1);
    let fold_angle_rad = if dx.hypot(dy) <= ANCHOR_EPSILON {
        PI / 2.0
    } else {
        dy.atan2(dx).rem_euclid(PI)
    };
    CurlPose {
        angle_rad: sheet.angle_rad,
        visible_side: sheet.visible_side,
        width_scale: sheet.width_scale,
        fold_angle_rad,
        fold_x: (anchor.0 + pointer.0) / 2.0,
        fold_y: (anchor.1 + pointer.1) / 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f64 = 100.0;
    const H: f64 = 200.0;

    #[test]
    fn a_soft_leaf_at_rest_has_no_crease_along_the_grabbed_edge() {
        let pose = curl_geometry(0.0, W, H, H, H);
        assert!(
            pose.fold_angle_rad.abs() < 1e-9,
            "the crease lies on the bottom edge"
        );
        assert!((pose.fold_x - W / 2.0).abs() < 1e-9);
        assert!((pose.fold_y - H).abs() < 1e-9);
        assert!((pose.width_scale - 1.0).abs() < 1e-9);
        assert_eq!(pose.visible_side, Side::Front);
    }

    #[test]
    fn a_soft_leaf_at_half_turn_is_edge_on_with_a_vertical_crease_at_the_spine() {
        let pose = curl_geometry(0.5, W, H, H, H / 2.0);
        assert!(pose.width_scale < 1e-9, "edge on");
        assert!(
            (pose.fold_angle_rad - PI / 2.0).abs() < 1e-9,
            "vertical crease"
        );
        assert!(pose.fold_x.abs() < 1e-9, "the crease sits on the spine");
        assert!((pose.fold_y - 0.75 * H).abs() < 1e-9);
        assert_eq!(pose.visible_side, Side::Back);
    }

    #[test]
    fn a_soft_leaf_fully_turned_lies_flat_on_the_back_beyond_the_spine() {
        let pose = curl_geometry(1.0, W, H, H, H);
        assert!((pose.width_scale - 1.0).abs() < 1e-9);
        assert_eq!(pose.visible_side, Side::Back);
        assert!(pose.fold_angle_rad.abs() < 1e-9);
        assert!(
            (pose.fold_x + W / 2.0).abs() < 1e-9,
            "the crease is past the spine"
        );
    }

    #[test]
    fn a_crease_on_the_anchor_is_vertical_and_a_fold_stays_in_the_page() {
        let pose = curl_geometry(0.5, W, H, 0.0, 0.0);
        assert!((pose.fold_angle_rad - PI / 2.0).abs() < 1e-9);
        assert!(pose.fold_x.abs() < 1e-9, "the crease sits on the spine");

        let clamped = curl_geometry(0.25, W, H, -50.0, 900.0);
        assert!((0.0..=H).contains(&clamped.fold_y));
        assert!((0.0..PI).contains(&clamped.fold_angle_rad));
    }

    #[test]
    fn a_rigid_board_rotates_by_the_sheet_angle_without_a_crease() {
        let quarter = rigid_geometry(0.25);
        assert!((quarter.angle_rad - PI / 4.0).abs() < 1e-12);
        assert_eq!(quarter.visible_side, Side::Front);
        assert_eq!(rigid_geometry(1.0).visible_side, Side::Back);
        assert_eq!(rigid_geometry(2.0), rigid_geometry(1.0));
    }

    #[test]
    fn only_soft_pages_bend() {
        assert!(!PageKind::Soft.is_rigid());
        assert!(PageKind::Hard.is_rigid());
        assert!(PageKind::Divider.is_rigid());
        assert_eq!(PageKind::default(), PageKind::Soft);
    }
}
