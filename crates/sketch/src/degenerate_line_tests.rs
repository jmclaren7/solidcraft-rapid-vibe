//! Dragging a sketch whose construction line has collapsed to (near) zero length (#7635).
//!
//! The reporter's design: `l1` with its midpoint pinned at the fixed origin, `l2` perpendicular
//! to `l1` at the origin, and a construction line `l3` coincident with the origin, constrained
//! horizontal, with a 50-degree angle dimension between `l3` and `l1`. `l3`'s ends sit on top of
//! each other, so its angle row's entries on `l3` are ~1e7 while the same row's entries on `l1`
//! are ~1. Dragging an endpoint of `l1` must keep the sketch solved: the cursor may not leave the
//! constraint manifold, and the rank analysis may not hide `l1`'s coupling below its tolerance.

use cad_values::Vec2;
use solidcraft_geom::prelude::*;

use crate::{Analysis, ConstraintKind, Hold, Sketch, move_point_towards, solve_with};

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The reporter's sketch, at the pose saved in `Sketch bug.solidcraft`: `l3` is a construction
/// line whose ends are ~1e-6 apart at the origin.
fn collapsed_construction_sketch() -> Sketch {
    let mut sk = Sketch::new();
    let s1 = sk.add_point(v(-6.616478376301535, -7.876608451910095), Some("l1.start")).unwrap();
    let e1 = sk.add_point(v(6.616478376301535, 7.876608451910095), Some("l1.end")).unwrap();
    let e2 = sk.add_point(v(-10.656000978748368, 8.951213010548841), Some("l2.end")).unwrap();
    let s3 = sk.add_point(v(2.814486877637019e-13, -1.946249554158009e-16), Some("l3.start")).unwrap();
    let e3 = sk.add_point(v(9.597991615339335e-7, -5.159859446747845e-10), Some("l3.end")).unwrap();
    let l1 = sk.add_line_pts(s1, e1, Some("l1")).unwrap();
    let l2 = sk.add_line_pts(0, e2, Some("l2")).unwrap();
    let l3 = sk.add_line_pts(s3, e3, Some("l3")).unwrap();
    sk.add_constraint(ConstraintKind::PointOnCurve { p: 0, c: l1 }, None).unwrap();
    sk.add_constraint(ConstraintKind::Midpoint { p: 0, l: l1 }, None).unwrap();
    sk.add_constraint(ConstraintKind::Perpendicular { a: l2, b: l1 }, None).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { l: l3 }, None).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { p: s3, q: 0 }, None).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: l3, b: l1, value: 50f64.to_radians(), flip: false }, None).unwrap();
    sk
}

/// The pose the reporter saved solves.
#[test]
fn the_saved_pose_solves() {
    let mut sk = collapsed_construction_sketch();
    let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
    assert!(rep.ok(), "the saved pose no longer solves: {:?}", rep.failing);
}

/// Dragging `l1.end` off the 50-degree line: the exact target is unreachable (the midpoint and
/// the angle dimension pin `l1`'s inclination), so the cursor must stay on the manifold: the
/// sketch solves afterwards and `l1.end` keeps the inclination the constraints pin.
#[test]
fn dragging_the_midpoint_line_end_keeps_the_sketch_solved() {
    let mut sk = collapsed_construction_sketch();
    let e1 = 2; // l1.end
    let ok = move_point_towards(&mut sk, e1, v(10.0, 4.0), 2.0, None, |_, _| true);
    assert!(ok, "the cursor gave up on a solved sketch");
    let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::StatusOnly, None);
    assert!(rep.ok(), "the drag broke the sketch: {:?}", rep.failing);
    // `l1.end` stayed on the 50-degree line through the origin: the angle dimension held.
    let at = sk.points[e1].pos;
    let off = (at.y.atan2(at.x) - 50f64.to_radians()).abs();
    assert!(off < 1e-3, "l1.end went to {at:?} (off its line by {off} rad)");
}

/// An infinite reference can have very close defining points in a saved sketch. Its
/// horizontal/vertical constraint still fixes its visible direction, not just the tiny
/// distance between the defining points (#11001).
#[test]
fn an_angle_keeps_a_short_infinite_reference_horizontal_or_vertical() {
    for (vertical, sign, origin) in [
        (false, 1.0, v(0.0, 0.0)),
        (true, 1.0, v(0.0, 0.0)),
        (false, -1.0, v(0.0, 0.0)),
        (true, -1.0, v(0.0, 0.0)),
        (false, 1.0, v(25.0, -17.0)),
        (true, 1.0, v(25.0, -17.0)),
    ] {
        for length in [6.36e-8, 1.0] {
            let mut sk = Sketch::new();
            sk.points[0].pos = origin;
            let direction = (if vertical { v(0.0, 1.0) } else { v(1.0, 0.0) }) * sign;
            let end = sk.add_point(origin + direction * length, None).unwrap();
            let arm_end = sk.add_point(origin + (if vertical { v(-10.0, 12.0) } else { v(12.0, 10.0) }) * sign, None).unwrap();
            let axis = sk.add_line_pts(0, end, Some("axis")).unwrap();
            sk.curves[axis].infinite = true;
            sk.curves[axis].construction = true;
            let arm = sk.add_line_pts(0, arm_end, Some("arm")).unwrap();
            let constraint = if vertical { ConstraintKind::Vertical { l: axis } } else { ConstraintKind::Horizontal { l: axis } };
            sk.add_constraint(constraint, None).unwrap();
            sk.add_constraint(ConstraintKind::Angle { a: axis, b: arm, value: 30f64.to_radians(), flip: false }, None).unwrap();

            let report = crate::solve(&mut sk);
            assert!(report.ok(), "vertical={vertical}, length={length}: {report:?}");
            let actual = (sk.points[end].pos - origin).normalized().expect("the reference retains a direction");
            assert!(actual.dist(direction) < 1e-6, "vertical={vertical}, length={length}: reference rotated to {actual:?}");
            let arm_direction = (sk.points[arm_end].pos - origin).normalized().unwrap();
            let angle = actual.cross(arm_direction).atan2(actual.dot(arm_direction));
            assert!((angle - 30f64.to_radians()).abs() < 1e-6, "the free line must satisfy the angle: {angle}");
        }
    }
}

/// Infinite construction lines have no length and only contribute normal/rotational degrees of
/// freedom, never spurious along-line degrees of freedom on their defining endpoints (#28843).
#[test]
fn infinite_lines_do_not_require_a_length_dimension() {
    // Repro #28843: vertical infinite line constrained to pass through the origin.
    {
        let mut sk = Sketch::new();
        let a = sk.add_point(v(5.0, 10.0), None).unwrap();
        let b = sk.add_point(v(5.0, -10.0), None).unwrap();
        let l = sk.add_line_pts(a, b, Some("axis")).unwrap();
        sk.curves[l].infinite = true;
        sk.curves[l].construction = true;
        let unconstrained = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(unconstrained.ok());
        assert_eq!(unconstrained.dof, 2, "a free infinite line has 2 DOF: {unconstrained:?}");
        assert!(!unconstrained.curve_determined[l]);

        sk.add_constraint(ConstraintKind::Vertical { l }, None).unwrap();
        let vertical_only = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(vertical_only.ok());
        assert_eq!(vertical_only.dof, 1, "a vertical infinite line has 1 offset DOF: {vertical_only:?}");
        assert!(!vertical_only.curve_determined[l]);

        sk.add_constraint(ConstraintKind::PointOnCurve { p: 0, c: l }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "vertical + origin must fully constrain the infinite line: {rep:?}");
        assert!(rep.point_determined[a] && rep.point_determined[b] && rep.curve_determined[l], "{rep:?}");
        assert!(rep.redundant.is_empty(), "{rep:?}");
    }

    // Coincident endpoint + Vertical (0 DOF).
    {
        let mut sk = Sketch::new();
        let a = sk.add_point(v(4.0, 2.0), None).unwrap();
        let b = sk.add_point(v(6.0, 12.0), None).unwrap();
        let l = sk.add_line_pts(a, b, Some("axis")).unwrap();
        sk.curves[l].infinite = true;
        sk.curves[l].construction = true;
        sk.add_constraint(ConstraintKind::Coincident { p: a, q: 0 }, None).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { l }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "{rep:?}");
        assert!(rep.curve_determined[l], "{rep:?}");
    }

    // PointOnCurve(origin) alone leaves 1 rotational DOF; adding LineAngle fully constrains it.
    {
        let mut sk = Sketch::new();
        let a = sk.add_point(v(3.0, 1.0), None).unwrap();
        let b = sk.add_point(v(7.0, 5.0), None).unwrap();
        let l = sk.add_line_pts(a, b, Some("axis")).unwrap();
        sk.curves[l].infinite = true;
        sk.curves[l].construction = true;
        sk.add_constraint(ConstraintKind::PointOnCurve { p: 0, c: l }, None).unwrap();
        let pivoted = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(pivoted.ok());
        assert_eq!(pivoted.dof, 1, "origin-pivoted infinite line has 1 angular DOF: {pivoted:?}");
        assert!(!pivoted.curve_determined[l]);

        sk.add_constraint(ConstraintKind::LineAngle { l, value: 45f64.to_radians() }, None).unwrap();
        let angled = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(angled.ok(), "{angled:?}");
        assert_eq!(angled.dof, 0, "{angled:?}");
        assert!(angled.curve_determined[l], "{angled:?}");
    }

    // Offset construction patterns: Horizontal + DistanceY, Vertical + DistanceX, Parallel + PointLineDistance.
    {
        let mut sk = Sketch::new();
        let h_a = sk.add_point(v(2.0, 6.0), None).unwrap();
        let h_b = sk.add_point(v(12.0, 6.0), None).unwrap();
        let hl = sk.add_line_pts(h_a, h_b, None).unwrap();
        sk.curves[hl].infinite = true;
        sk.add_constraint(ConstraintKind::Horizontal { l: hl }, None).unwrap();
        sk.add_constraint(ConstraintKind::DistanceY { p: 0, q: h_a, value: 6.0 }, None).unwrap();

        let v_a = sk.add_point(v(4.0, 1.0), None).unwrap();
        let v_b = sk.add_point(v(4.0, 9.0), None).unwrap();
        let vl = sk.add_line_pts(v_a, v_b, None).unwrap();
        sk.curves[vl].infinite = true;
        sk.add_constraint(ConstraintKind::Vertical { l: vl }, None).unwrap();
        sk.add_constraint(ConstraintKind::DistanceX { p: 0, q: v_a, value: 4.0 }, None).unwrap();

        let pl_a = sk.add_point(v(3.0, 11.0), None).unwrap();
        let pl_b = sk.add_point(v(15.0, 11.0), None).unwrap();
        let pl = sk.add_line_pts(pl_a, pl_b, None).unwrap();
        sk.curves[pl].infinite = true;
        sk.add_constraint(ConstraintKind::Parallel { a: pl, b: hl }, None).unwrap();
        sk.add_constraint(ConstraintKind::PointLineDistance { p: pl_a, l: hl, value: 5.0 }, None).unwrap();

        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "offset infinite lines need no length dimension: {rep:?}");
        assert!(rep.curve_determined[hl] && rep.curve_determined[vl] && rep.curve_determined[pl], "{rep:?}");
    }

    // Tangent to two fixed circles fully determines an infinite line.
    {
        let mut sk = Sketch::new();
        let c1 = sk.add_circle(v(0.0, 0.0), 5.0, None, None).unwrap();
        let c2 = sk.add_circle(v(20.0, 0.0), 5.0, None, None).unwrap();
        sk.curves[c1].fixed = true;
        sk.curves[c2].fixed = true;
        let a = sk.add_point(v(0.0, 5.0), None).unwrap();
        let b = sk.add_point(v(20.0, 5.0), None).unwrap();
        let l = sk.add_line_pts(a, b, None).unwrap();
        sk.curves[l].infinite = true;
        sk.add_constraint(ConstraintKind::Tangent { a: l, b: c1 }, None).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: l, b: c2 }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "{rep:?}");
        assert!(rep.curve_determined[l], "{rep:?}");
    }

    // Floating component with XY anchor and Normal endpoint exercises Pin::Floating translation removal.
    {
        let mut sk = Sketch::new();
        let f1 = sk.add_point(v(10.0, 10.0), None).unwrap();
        let f2 = sk.add_point(v(20.0, 10.0), None).unwrap();
        let seg = sk.add_line_pts(f1, f2, None).unwrap();
        sk.add_constraint(ConstraintKind::Length { l: seg, value: 10.0 }, None).unwrap();
        let ia = sk.add_point(v(10.0, 10.0), None).unwrap();
        let ib = sk.add_point(v(10.0, 20.0), None).unwrap();
        let inf = sk.add_line_pts(ia, ib, None).unwrap();
        sk.curves[inf].infinite = true;
        sk.add_constraint(ConstraintKind::Coincident { p: ia, q: f1 }, None).unwrap();
        sk.add_constraint(ConstraintKind::Perpendicular { a: inf, b: seg }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 3, "rigid floating assembly has 3 DOF (tx, ty, theta): {rep:?}");
        assert!(!rep.curve_determined[inf], "{rep:?}");
    }

    // Redundant constraint on an infinite line is still flagged.
    {
        let mut sk = Sketch::new();
        let a = sk.add_point(v(0.0, 5.0), None).unwrap();
        let b = sk.add_point(v(0.0, -5.0), None).unwrap();
        let l = sk.add_line_pts(a, b, None).unwrap();
        sk.curves[l].infinite = true;
        sk.add_constraint(ConstraintKind::Vertical { l }, None).unwrap();
        sk.add_constraint(ConstraintKind::PointOnCurve { p: 0, c: l }, None).unwrap();
        let dup = sk.add_constraint(ConstraintKind::LineAngle { l, value: std::f64::consts::FRAC_PI_2 }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "{rep:?}");
        assert!(rep.redundant.contains(&dup), "implied angle constraint must be flagged redundant: {rep:?}");
    }

    // Short (6.36e-8 mm) infinite line keeps exact Jacobian derivatives.
    {
        let mut sk = Sketch::new();
        let end = sk.add_point(v(0.0, 6.36e-8), None).unwrap();
        let l = sk.add_line_pts(0, end, None).unwrap();
        sk.curves[l].infinite = true;
        sk.add_constraint(ConstraintKind::Vertical { l }, None).unwrap();
        let rep = solve_with(&mut sk, &Hold::default(), None, Analysis::Full, None);
        assert!(rep.ok(), "{rep:?}");
        assert_eq!(rep.dof, 0, "{rep:?}");
        assert!(rep.curve_determined[l], "{rep:?}");
    }
}
