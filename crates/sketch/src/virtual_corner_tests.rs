#![allow(clippy::unwrap_used, clippy::panic)]

use crate::{Constraint, ConstraintKind, CurveKind, Sketch};
use cad_values::Vec2;
use solidcraft_geom::Vec2Geom;

fn point(sk: &mut Sketch, x: f64, y: f64) -> usize {
    sk.add_point(Vec2::new(x, y), None).unwrap()
}

fn on(sk: &mut Sketch, p: usize, c: usize) {
    sk.add_constraint(ConstraintKind::PointOnCurve { p, c }, None).unwrap();
}

#[test]
fn virtual_corner_extensions_keep_constraint_order_and_distinct_curves() {
    let mut sk = Sketch::new();
    let p = point(&mut sk, 10., 10.);
    let horizontal = sk.add_line(Vec2::new(0., 10.), Vec2::new(8., 10.), None, None, None).unwrap();
    let vertical = sk.add_line(Vec2::new(10., 0.), Vec2::new(10., 7.), None, None, None).unwrap();
    on(&mut sk, p, vertical);
    on(&mut sk, p, vertical);
    assert!(sk.virtual_corners().is_empty(), "one curve is not a sharp corner even with duplicate constraints");
    on(&mut sk, p, horizontal);
    assert_eq!(sk.virtual_corners(), vec![(p, vec![(Vec2::new(10., 10.), Vec2::new(10., 7.)), (Vec2::new(10., 10.), Vec2::new(8., 10.))])]);
    let copy = serde_json::from_str::<Sketch>(&serde_json::to_string(&sk).unwrap()).unwrap();
    assert_eq!(copy.virtual_corners(), sk.virtual_corners());
}

#[test]
fn virtual_corner_inside_lines_stays_visible_without_extensions_and_origin_is_excluded() {
    let mut sk = Sketch::new();
    let p = point(&mut sk, 1., 1.);
    let a = sk.add_line(Vec2::new(0., 1.), Vec2::new(2., 1.), None, None, None).unwrap();
    let b = sk.add_line(Vec2::new(1., 0.), Vec2::new(1., 2.), None, None, None).unwrap();
    for c in [a, b] {
        on(&mut sk, p, c);
        on(&mut sk, 0, c);
    }
    assert_eq!(sk.virtual_corners(), vec![(p, vec![])]);
}

#[test]
fn curve_centres_and_spline_interior_points_are_used_and_invalid_incidence_is_safe() {
    let mut sk = Sketch::new();
    let centre = point(&mut sk, 10., 10.);
    let interior = point(&mut sk, 20., 20.);
    let a = sk.add_line(Vec2::new(0., 10.), Vec2::new(8., 10.), None, None, None).unwrap();
    let b = sk.add_line(Vec2::new(10., 0.), Vec2::new(10., 8.), None, None, None).unwrap();
    sk.add_arc(Vec2::new(10., 10.), Vec2::new(11., 10.), Vec2::new(10., 11.), [Some(centre), None, None], None).unwrap();
    let first = point(&mut sk, 19., 19.);
    let last = point(&mut sk, 21., 21.);
    let mut spline = sk.curves[a].clone();
    spline.id = "interior_spline".into();
    spline.kind =
        CurveKind::Spline { pts: vec![first, interior, last], control: false, degree: 3, periodic: false, nurbs: None, handles: Vec::new() };
    sk.curves.push(spline);
    for p in [centre, interior] {
        for c in [a, b] {
            on(&mut sk, p, c);
        }
    }
    for (p, c) in [(usize::MAX, a), (centre, usize::MAX)] {
        sk.constraints.push(Constraint {
            id: format!("damaged{p}{c}"),
            kind: ConstraintKind::PointOnCurve { p, c },
            param: None,
            driven: false,
            driven_param: None,
            text: None,
            tolerance: None,
            role: Default::default(),
            count: None,
        });
    }
    assert!(sk.virtual_corners().is_empty());
}

#[test]
fn many_virtual_corners_are_indexed_in_point_order() {
    let mut sk = Sketch::new();
    let mut expected = Vec::new();
    for i in 0..3500 {
        let x = i as f64 * 3. + 1.;
        let p = point(&mut sk, x, 1.);
        let a = sk.add_line(Vec2::new(x - 1., 1.), Vec2::new(x - 0.5, 1.), None, None, None).unwrap();
        let b = sk.add_line(Vec2::new(x, 0.), Vec2::new(x, 0.5), None, None, None).unwrap();
        on(&mut sk, p, a);
        on(&mut sk, p, b);
        expected.push((p, vec![(Vec2::new(x, 1.), Vec2::new(x - 0.5, 1.)), (Vec2::new(x, 1.), Vec2::new(x, 0.5))]));
    }
    assert_eq!(sk.virtual_corners(), expected);
}

#[test]
fn oversized_reference_input_is_refused_without_scanning_or_mutating_it() {
    let mut sk = Sketch::new();
    let a = sk.add_line(Vec2::new(0., 1.), Vec2::new(2., 1.), None, None, None).unwrap();
    let before = sk.points.clone();
    sk.curves[a].kind =
        CurveKind::Spline { pts: vec![usize::MAX; 1_000_001], control: false, degree: 3, periodic: false, nurbs: None, handles: Vec::new() };
    assert!(sk.virtual_corners().is_empty());
    assert_eq!(sk.points, before);
    assert_eq!(sk.curves[a].kind.point_ids().len(), 1_000_001);
}

#[test]
fn point_on_arc_and_line_draws_no_arc_extension() {
    let mut sk = Sketch::new();
    let arc = sk.add_arc(Vec2::ZERO, Vec2::new(0., -6.), Vec2::new(0., 6.), [None, None, None], None).unwrap();
    let center_line = sk.add_line(Vec2::new(-20., 0.), Vec2::new(10., 0.), None, None, None).unwrap();
    let tip = point(&mut sk, 6., 0.);
    on(&mut sk, tip, arc);
    on(&mut sk, tip, center_line);
    assert_eq!(sk.virtual_corner_polylines(), vec![(tip, vec![])]);
    assert_eq!(sk.virtual_corners(), vec![(tip, vec![])]);

    // A point near the arc's end (within float rounding) on the arc and past a short line's end
    // gets only the line extension, never an extension across the arc.
    let near_end = point(&mut sk, 6. * (-std::f64::consts::FRAC_PI_2 + 1e-13).cos(), 6. * (-std::f64::consts::FRAC_PI_2 + 1e-13).sin());
    let short_line = sk.add_line(Vec2::new(-10., -6.), Vec2::new(-3., -6.), None, None, None).unwrap();
    on(&mut sk, near_end, arc);
    on(&mut sk, near_end, short_line);
    assert_eq!(sk.virtual_corner_polylines(), vec![(tip, vec![]), (near_end, vec![vec![sk.point(near_end).unwrap(), Vec2::new(-3., -6.)]])]);

    // A point on a full-circle arc and a >180° arc gets no arc extension either.
    let mut sk = Sketch::new();
    let full = sk.add_arc(Vec2::ZERO, Vec2::new(5., 0.), Vec2::new(5., 0.), [None, None, None], None).unwrap();
    let wide = sk.add_arc(Vec2::ZERO, Vec2::new(10., 0.), Vec2::new(0., -10.), [None, None, None], None).unwrap();
    let cut = sk.add_line(Vec2::new(-12., 0.), Vec2::new(12., 0.), None, None, None).unwrap();
    let p_full = point(&mut sk, -5., 0.);
    let p_wide = point(&mut sk, -10., 0.);
    on(&mut sk, p_full, full);
    on(&mut sk, p_full, cut);
    on(&mut sk, p_wide, wide);
    on(&mut sk, p_wide, cut);
    assert_eq!(sk.virtual_corner_polylines(), vec![(p_full, vec![]), (p_wide, vec![])]);
}

#[test]
fn corner_past_arc_end_extends_round_the_arc_circle() {
    // Corner past the arc's end (`pb`) at (0, 10) on a radius-10 arc ending at (8, 6).
    let mut sk = Sketch::new();
    let arc = sk.add_arc(Vec2::ZERO, Vec2::new(10., 0.), Vec2::new(8., 6.), [None, None, None], None).unwrap();
    let line = sk.add_line(Vec2::new(-10., 10.), Vec2::new(-2., 10.), None, None, None).unwrap();
    let p = point(&mut sk, 0., 10.);
    on(&mut sk, p, arc);
    on(&mut sk, p, line);

    let vcs = sk.virtual_corner_polylines();
    assert_eq!(vcs.len(), 1);
    assert_eq!(vcs[0].0, p);
    assert_eq!(vcs[0].1.len(), 2);
    let arc_ext = &vcs[0].1[0];
    assert!(arc_ext.len() >= 3, "arc extension should follow the circle rather than a chord: {arc_ext:?}");
    assert_eq!(arc_ext.first().copied(), Some(Vec2::new(0., 10.)));
    assert_eq!(arc_ext.last().copied(), Some(Vec2::new(8., 6.)));
    assert!(arc_ext.iter().all(|q| (q.dist(Vec2::ZERO) - 10.0).abs() < 1e-9), "{arc_ext:?}");
    assert!(arc_ext.iter().all(|q| q.x >= -1e-9 && q.y >= 6.0 - 1e-9), "{arc_ext:?}");
    assert_eq!(vcs[0].1[1], vec![Vec2::new(0., 10.), Vec2::new(-2., 10.)]);

    // Corner before the arc's start (`pa`) at (10, 0) on an arc starting at (8, 6).
    let mut sk = Sketch::new();
    let arc = sk.add_arc(Vec2::ZERO, Vec2::new(8., 6.), Vec2::new(-10., 0.), [None, None, None], None).unwrap();
    let line = sk.add_line(Vec2::new(10., -5.), Vec2::new(10., -2.), None, None, None).unwrap();
    let p = point(&mut sk, 10., 0.);
    on(&mut sk, p, arc);
    on(&mut sk, p, line);
    let vcs = sk.virtual_corner_polylines();
    let arc_ext = &vcs[0].1[0];
    assert!(arc_ext.len() >= 3, "{arc_ext:?}");
    assert_eq!(arc_ext.first().copied(), Some(Vec2::new(10., 0.)));
    assert_eq!(arc_ext.last().copied(), Some(Vec2::new(8., 6.)));
    assert!(arc_ext.iter().all(|q| (q.dist(Vec2::ZERO) - 10.0).abs() < 1e-9 && q.x >= -1e-9 && q.y >= -1e-9), "{arc_ext:?}");

    // Corner in the 90° opening of a 270° arc: extends round the circle to the nearer end.
    let mut sk = Sketch::new();
    let wide = sk.add_arc(Vec2::ZERO, Vec2::new(10., 0.), Vec2::new(0., -10.), [None, None, None], None).unwrap();
    let ang = -std::f64::consts::FRAC_PI_3;
    let tip = Vec2::new(10. * ang.cos(), 10. * ang.sin());
    let line = sk.add_line(Vec2::new(0., tip.y), Vec2::new(2., tip.y), None, None, None).unwrap();
    let p = point(&mut sk, tip.x, tip.y);
    on(&mut sk, p, wide);
    on(&mut sk, p, line);
    let vcs = sk.virtual_corner_polylines();
    let arc_ext = &vcs[0].1[0];
    assert!(arc_ext.len() >= 3, "{arc_ext:?}");
    assert_eq!(arc_ext.first().copied(), Some(tip));
    assert_eq!(arc_ext.last().copied(), Some(Vec2::new(0., -10.)));
    assert!(arc_ext.iter().all(|q| (q.dist(Vec2::ZERO) - 10.0).abs() < 1e-9 && q.x >= -1e-9 && q.y <= 1e-9), "{arc_ext:?}");
}

#[test]
fn degenerate_and_extreme_arc_virtual_corners_do_not_panic_or_emit_nonfinite() {
    let mut sk = Sketch::new();
    let zero_r = sk.add_arc(Vec2::ZERO, Vec2::new(1., 0.), Vec2::new(0., 1.), [None, None, None], None).unwrap();
    let CurveKind::Arc { c: zc, a: za, b: zb } = sk.curves[zero_r].kind else { panic!("arc") };
    sk.points[zc].pos = Vec2::ZERO;
    sk.points[za].pos = Vec2::ZERO;
    sk.points[zb].pos = Vec2::ZERO;

    let valid_arc = sk.add_arc(Vec2::ZERO, Vec2::new(10., 0.), Vec2::new(0., 10.), [None, None, None], None).unwrap();
    let huge_arc = sk.add_arc(Vec2::ZERO, Vec2::new(10., 0.), Vec2::new(0., 10.), [None, None, None], None).unwrap();
    let CurveKind::Arc { c: hc, a: ha, b: hb } = sk.curves[huge_arc].kind else { panic!("arc") };
    sk.points[hc].pos = Vec2::new(-1e308, 0.);
    sk.points[ha].pos = Vec2::new(1e308, 0.);
    sk.points[hb].pos = Vec2::new(1e308, 1.);

    let line = sk.add_line(Vec2::new(-10., 0.), Vec2::new(10., 0.), None, None, None).unwrap();
    let at_center = point(&mut sk, 0., 0.);
    let p_off = point(&mut sk, 5., 0.);
    let p_huge = point(&mut sk, 10., -1.);
    sk.points[p_huge].pos = Vec2::new(1e308, -1.);
    for c in [zero_r, valid_arc, line] {
        on(&mut sk, at_center, c);
    }
    on(&mut sk, p_off, zero_r);
    on(&mut sk, p_off, line);
    on(&mut sk, p_huge, huge_arc);
    on(&mut sk, p_huge, line);

    for (_, ext) in sk.virtual_corner_polylines() {
        for poly in ext {
            assert!(poly.iter().all(|q| q.is_finite()), "{poly:?}");
        }
    }
    for (_, segs) in sk.virtual_corners() {
        for (a, b) in segs {
            assert!(a.is_finite() && b.is_finite(), "{a:?} {b:?}");
        }
    }
}
