use serde_json::{Value, json};

use crate::FeatureKind;

fn kind(v: Value) -> FeatureKind {
    serde_json::from_value(v).unwrap()
}

#[test]
fn an_old_coil_saves_unchanged() {
    let old = json!({
        "type": "coil",
        "base": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0],
        "diameter": "40",
        "pitch": "8",
        "turns": "4",
        "section_size": "3",
        "section": "circular",
        "operation": "new_body"
    });
    assert_eq!(serde_json::to_value(kind(old.clone())).unwrap(), old);
}

#[test]
fn a_coil_cut_square_saves_its_end_cut() {
    let v = json!({
        "type": "coil",
        "base": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0],
        "diameter": "20",
        "pitch": "7",
        "turns": "4",
        "section_size": "2",
        "section": "circular",
        "end_cut": "square",
        "operation": "new_body"
    });
    assert_eq!(serde_json::to_value(kind(v.clone())).unwrap(), v);
}

#[test]
fn a_coil_from_a_sketch_saves_its_sketch_and_profiles() {
    let v = json!({
        "type": "coil",
        "base": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0],
        "sketch": 7,
        "profiles": {"type": "indices", "indices": [0]},
        "pitch": "8",
        "turns": "4",
        "section": "circular",
        "operation": "new_body"
    });
    assert_eq!(serde_json::to_value(kind(v.clone())).unwrap(), v);
}

#[test]
fn all_profiles_are_omitted() {
    let v = json!({
        "type": "coil",
        "base": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0],
        "sketch": 7,
        "pitch": "8",
        "turns": "4",
        "section": "circular",
        "operation": "new_body"
    });
    let saved = serde_json::to_value(kind(v.clone())).unwrap();
    assert_eq!(saved, v);
    assert!(saved.get("profiles").is_none());
}

#[test]
fn a_triangle_coil_from_an_end_face_saves_without_a_diameter() {
    let v = json!({
        "type": "coil",
        "base": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0],
        "axis_ref": {"type": "model", "geo": {"type": "face", "at": [5.0, 5.0, 40.0]}},
        "pitch": "8",
        "turns": "3",
        "section_size": "2",
        "section": "triangle",
        "operation": "cut"
    });
    assert_eq!(serde_json::to_value(kind(v.clone())).unwrap(), v);
}

#[test]
fn coil_size_by_height_and_height_measure_round_trip() {
    let mut doc = crate::Document::default();
    let id_hp = doc
        .add_feature(
            crate::FeatureKind::Coil {
                base: crate::point_expr(cad_values::Vec3::ZERO),
                axis: crate::dir_expr(cad_values::Vec3::Z),
                axis_ref: None,
                reversed: false,
                sketch: None,
                profiles: crate::ProfileSel::All,
                diameter: Some("20".into()),
                pitch: "10".into(),
                turns: "(H) / (10)".into(),
                size_by: crate::CoilSizeBy::HeightAndPitch,
                height: Some("H".into()),
                height_measure: crate::CoilHeightMeasure::CenterLine,
                section_size: Some("2".into()),
                section: Default::default(),
                position: 0,
                start_angle: None,
                clockwise: false,
                end_cut: Default::default(),
                operation: crate::Operation::NewBody,
                targets: Vec::new(),
            },
            Some("CoilHP"),
        )
        .unwrap();
    let id_hr = doc
        .add_feature(
            crate::FeatureKind::Coil {
                base: crate::point_expr(cad_values::Vec3::ZERO),
                axis: crate::dir_expr(cad_values::Vec3::Z),
                axis_ref: None,
                reversed: false,
                sketch: None,
                profiles: crate::ProfileSel::All,
                diameter: Some("20".into()),
                pitch: "((50 mm) - (4 mm)) / (4)".into(),
                turns: "4".into(),
                size_by: crate::CoilSizeBy::HeightAndRevolutions,
                height: Some("50 mm".into()),
                height_measure: crate::CoilHeightMeasure::Overall,
                section_size: Some("4".into()),
                section: Default::default(),
                position: 0,
                start_angle: None,
                clockwise: false,
                end_cut: Default::default(),
                operation: crate::Operation::NewBody,
                targets: Vec::new(),
            },
            Some("CoilHR"),
        )
        .unwrap();
    let id_rp = doc
        .add_feature(
            crate::FeatureKind::Coil {
                base: crate::point_expr(cad_values::Vec3::ZERO),
                axis: crate::dir_expr(cad_values::Vec3::Z),
                axis_ref: None,
                reversed: false,
                sketch: None,
                profiles: crate::ProfileSel::All,
                diameter: Some("20".into()),
                pitch: "8".into(),
                turns: "3".into(),
                size_by: crate::CoilSizeBy::RevolutionsAndPitch,
                height: None,
                height_measure: crate::CoilHeightMeasure::CenterLine,
                section_size: Some("2".into()),
                section: Default::default(),
                position: 0,
                start_angle: None,
                clockwise: false,
                end_cut: Default::default(),
                operation: crate::Operation::NewBody,
                targets: Vec::new(),
            },
            Some("CoilRP"),
        )
        .unwrap();

    let json = doc.to_json();
    let val: serde_json::Value = serde_json::from_str(&json).unwrap();
    let features = val["features"].as_array().unwrap();

    let f_hp = features.iter().find(|f| f["name"] == "CoilHP").unwrap();
    assert_eq!(f_hp["size_by"], "height_and_pitch");
    assert_eq!(f_hp["height"], "H");
    assert!(f_hp.get("height_measure").is_none());

    let f_hr = features.iter().find(|f| f["name"] == "CoilHR").unwrap();
    assert_eq!(f_hr["size_by"], "height_and_revolutions");
    assert_eq!(f_hr["height"], "50 mm");
    assert_eq!(f_hr["height_measure"], "overall");

    let f_rp = features.iter().find(|f| f["name"] == "CoilRP").unwrap();
    assert!(f_rp.get("size_by").is_none());
    assert!(f_rp.get("height").is_none());
    assert!(f_rp.get("height_measure").is_none());

    let reopened = crate::Document::from_json(&json).unwrap();
    assert_eq!(reopened.feature(id_hp).unwrap().kind, doc.feature(id_hp).unwrap().kind);
    assert_eq!(reopened.feature(id_hr).unwrap().kind, doc.feature(id_hr).unwrap().kind);
    assert_eq!(reopened.feature(id_rp).unwrap().kind, doc.feature(id_rp).unwrap().kind);
}

#[test]
fn coil_eval_uses_height_directly_when_size_by_height() {
    let mut doc = crate::Document::default();
    let id = doc
        .add_feature(
            crate::FeatureKind::Coil {
                base: crate::point_expr(cad_values::Vec3::ZERO),
                axis: crate::dir_expr(cad_values::Vec3::Z),
                axis_ref: None,
                reversed: false,
                sketch: None,
                profiles: crate::ProfileSel::All,
                diameter: Some("20".into()),
                pitch: "10".into(),
                turns: "(40) / (10)".into(),
                size_by: crate::CoilSizeBy::HeightAndPitch,
                height: Some("40".into()),
                height_measure: crate::CoilHeightMeasure::CenterLine,
                section_size: Some("2".into()),
                section: Default::default(),
                position: 0,
                start_angle: None,
                clockwise: false,
                end_cut: Default::default(),
                operation: crate::Operation::NewBody,
                targets: Vec::new(),
            },
            Some("Coil1"),
        )
        .unwrap();

    let eval_vol = |d: &crate::Document| -> f64 {
        let mut model = crate::Model::new();
        model.evaluate(d);
        assert!(model.results.iter().all(|r| r.error.is_none()), "{:?}", model.results);
        model.state().bodies[0].body.volume_at(1e-3).unwrap()
    };

    let vol_40 = eval_vol(&doc);
    // Changing `height` directly (as model parameter edits do) must resize the coil without
    // needing `turns` rewritten first.
    let crate::FeatureKind::Coil { height, .. } = &mut doc.feature_mut(id).unwrap().kind else {
        panic!("expected a coil");
    };
    *height = Some("80".into());
    let vol_80 = eval_vol(&doc);
    assert!((vol_80 / vol_40 - 2.0).abs() < 0.05, "vol_40={vol_40}, vol_80={vol_80}");

    // And HeightAndRevolutions adjusts pitch from height directly (changing Z span with fixed turns).
    let eval_z_span = |d: &crate::Document| -> f64 {
        let mut model = crate::Model::new();
        model.evaluate(d);
        assert!(model.results.iter().all(|r| r.error.is_none()), "{:?}", model.results);
        let bb = model.state().bodies[0].body.exact_bounds().unwrap();
        bb.max.z - bb.min.z
    };
    let crate::FeatureKind::Coil { size_by, turns, pitch, height, .. } = &mut doc.feature_mut(id).unwrap().kind else {
        panic!("expected a coil");
    };
    *size_by = crate::CoilSizeBy::HeightAndRevolutions;
    *turns = "2".into();
    *pitch = "(20) / (2)".into();
    *height = Some("20".into());
    let span_20 = eval_z_span(&doc);
    let crate::FeatureKind::Coil { height, .. } = &mut doc.feature_mut(id).unwrap().kind else {
        panic!("expected a coil");
    };
    *height = Some("60".into());
    let span_60 = eval_z_span(&doc);
    assert!((span_20 - 22.0).abs() < 0.2, "span_20={span_20}");
    assert!((span_60 - 62.0).abs() < 0.2, "span_60={span_60}");
}
