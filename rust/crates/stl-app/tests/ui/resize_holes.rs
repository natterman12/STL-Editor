//! Resize Hole on several holes, and origin planes that can be clicked beside a part
//! (Nathan, 2026-12-04).
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use egui_kittest::Harness;
use serde_json::{Value, json};
use stl_app::app::StlApp;
use stl_app::engine_link::native::NativeLink;
use stl_app::viewport::pick::Hit;
use stl_engine::{Document, Registry};

use super::harness::{app_harness_ex, click_at, mesh_volume, open_tool, select_first_body, settle, wait_for};

const PI: f64 = std::f64::consts::PI;

/// A 60 x 20 x 10 plate centred on the origin (its base on the bed) with holes through it: Ø4
/// at x -20, -10 and 0, Ø6 at x 15.
fn plate() -> (Harness<'static, StlApp>, Arc<NativeLink>) {
    let mut d = Document::new(Registry::builtin());
    let obj = |v: Value| v.as_object().unwrap().clone();
    d.add_feature(
        "primitive",
        obj(json!({"shape":"box","length":60,"width":20,"height":10,"anchor":"base","plane":"XY","operation":"new"})),
        None,
    )
    .unwrap();
    d.add_feature(
        "sketch",
        obj(json!({"plane":{"origin":[0,0,10],"normal":[0,0,1]},"entities":[
        {"type":"circle","id":"a","cx":-20,"cy":0,"r":2},
        {"type":"circle","id":"b","cx":-10,"cy":0,"r":2},
        {"type":"circle","id":"c","cx":0,"cy":0,"r":2},
        {"type":"circle","id":"d","cx":15,"cy":0,"r":3}]})),
        None,
    )
    .unwrap();
    d.add_feature(
        "extrude",
        obj(json!({"sketch":"f2","operation":"cut","direction":"one","distance":10,"through_all":true,"targets":["f1"]})),
        None,
    )
    .unwrap();
    let dir = std::env::temp_dir().join(format!("stl-editor-resize-holes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("plate-{:?}.stlx", std::thread::current().id()).replace(['(', ')'], ""));
    stl_engine::stlx::save(&d, &path).unwrap();
    let (mut h, link) = app_harness_ex(Some(&path), egui::vec2(1280.0, 800.0));
    settle(&mut h, &link);
    let _ = std::fs::remove_file(&path);
    select_first_body(&mut h);
    (h, link)
}

/// A screen point on the wall of the hole at (`cx`, 0) with radius `r`: wall points just under
/// the top are tried until the click there lands on that wall.
fn wall_point(h: &Harness<'static, StlApp>, cx: f64, r: f64) -> egui::Pos2 {
    for z in [9.0, 8.0, 7.0, 6.0] {
        for k in 0..72 {
            let a = k as f64 * PI / 36.0;
            let at = h.state().viewport.world_to_screen([cx + r * a.cos(), r * a.sin(), z]);
            if let Some(Hit::Body { point, .. }) = h.state().viewport.pick(at, true, false)
                && ((point[0] - cx).hypot(point[1]) - r).abs() < 0.05
                && point[2] < 9.9
            {
                return at;
            }
        }
    }
    panic!("no visible wall point on the hole at x = {cx}");
}

fn tool_value(h: &Harness<'static, StlApp>, key: &str) -> Value {
    h.state()
        .tool()
        .and_then(|t| t.values.get(key).cloned())
        .unwrap_or(Value::Null)
}

fn plate_volume(ds: [f64; 4]) -> f64 {
    12000.0 - ds.iter().map(|d| PI * d * d / 4.0 * 10.0).sum::<f64>()
}

#[test]
fn several_holes_are_picked_and_loosened_together() {
    let (mut h, link) = plate();
    assert!(open_tool(&mut h, "resizehole"));
    let first = wall_point(&h, -20.0, 2.0);
    click_at(&mut h, first);
    settle(&mut h, &link);
    assert_eq!(tool_value(&h, "points").as_array().map(Vec::len), Some(1));
    assert_eq!(
        tool_value(&h, "diameter"),
        json!(4.0),
        "the first hole's size is filled in"
    );
    // the field stays open: a second hole joins the list
    let second = wall_point(&h, 15.0, 3.0);
    click_at(&mut h, second);
    settle(&mut h, &link);
    let items = tool_value(&h, "face")["items"].clone();
    assert_eq!(items.as_array().map(Vec::len), Some(2), "{items}");
    assert_eq!(items[1]["label"], json!("Hole Ø6 mm × 10 mm deep"));
    assert_eq!(h.state().viewport.tool_highlight_tags(), ["face"]);
    // the same hole clicked again comes off
    click_at(&mut h, second);
    settle(&mut h, &link);
    assert_eq!(tool_value(&h, "points").as_array().map(Vec::len), Some(1));
    click_at(&mut h, second);
    settle(&mut h, &link);
    // every hole of the first one's size, and all loosened by 0.3
    {
        let t = h.state_mut().tool_mut().unwrap();
        t.values.insert("all_same".into(), json!(true));
        t.values.insert("mode".into(), json!("clearance"));
        t.values.insert("clearance".into(), json!(0.3));
        t.schedule_preview(0);
    }
    wait_for(&mut h, &link, "the preview of four holes", |h| {
        h.state()
            .tool()
            .is_some_and(|t| t.last_result["info"]["count"] == json!(4))
    });
    let msg = h.state().tool().and_then(|t| t.msg.as_ref().map(|m| m.text.clone()));
    assert_eq!(msg.as_deref(), Some("Changes 4 holes: 3 × Ø4 mm, 1 × Ø6 mm."));
    h.state_mut().tool_ok();
    settle(&mut h, &link);
    assert!(h.state().tool().is_none(), "OK closed the tool");
    let v = mesh_volume(&h.state().bodies[0].mesh);
    let want = plate_volume([4.3, 4.3, 4.3, 6.3]);
    assert!((v - want).abs() < want * 0.003, "{v} vs {want}");
}

#[test]
fn an_origin_plane_is_clicked_beside_the_part_and_the_part_wins_over_it() {
    let (mut h, link) = plate();
    assert!(open_tool(&mut h, "mirror"));
    settle(&mut h, &link);
    assert!(h.state().viewport.base_planes_visible());
    // each origin plane reaches past the plate (60 x 20 x 10 about the origin) on every side
    for (id, f, side) in h.state().viewport.shown_planes().into_iter().take(3) {
        let half = side / 2.0;
        for (u, v) in [(-half, -half), (half, -half), (half, half), (-half, half)] {
            let c = [0, 1, 2].map(|k| f[0][k] + f[1][k] * u + f[2][k] * v);
            let outside = c[0].abs() > 30.0 || c[1].abs() > 10.0 || c[2] < 0.0 || c[2] > 10.0;
            assert!(outside, "{id}: corner {c:?} is inside the plate");
        }
    }
    // a point of the XZ plane beside the plate's end is a click on that plane
    let vp = &h.state().viewport;
    let beside = vp.world_to_screen([36.0, 0.0, 5.0]);
    match vp.pick(beside, true, true) {
        Some(Hit::Plane { id, .. }) => assert!(id == "XZ" || id == "XY", "{id}"),
        other => panic!("beside the plate: {other:?}"),
    }
    // the XZ plane also stands above the plate, in front of its top from here: the plate wins
    let top = vp.world_to_screen([25.0, 6.0, 10.0]);
    assert!(
        matches!(vp.pick(top, true, true), Some(Hit::Body { .. })),
        "a click on the plate's top picks the plate"
    );
}
