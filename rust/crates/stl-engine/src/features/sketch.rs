//! 1.x `f_sketch`: store a sketch (its plane, entities and part-edge references) for later
//! features to use.

use serde_json::{Map, Value};
use stl_sketch::entities::parse_entities;

use super::common::{SketchRec, links};
use crate::{Ctx, FeatureError, FeatureResult, Registry, State};

fn sketch(
    state: &mut State,
    fid: &str,
    p: &Map<String, Value>,
    res: &mut FeatureResult,
    _ctx: &Ctx<'_>,
) -> Result<(), FeatureError> {
    let frame = state.frame(p.get("plane"))?;
    let name = match p.get("name") {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        _ => "Sketch".to_string(),
    };
    let list: Vec<Value> = match p.get("entities") {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    let mut entities = parse_entities(&list).map_err(FeatureError)?;
    let mut refs: Vec<Value> = match p.get("refs") {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    // shapes tied to another sketch follow it when it has changed since this one was drawn
    if let Some(f) = links::follow(&state.sketches, &frame, &entities, &refs, p.get("constraints")) {
        if f.failed {
            res.warning = Some(
                "A sketch this one is lined up with has changed, and this sketch could not follow it. Open the sketch to fix its relations."
                    .into(),
            );
        }
        entities = f.entities;
        refs = f.refs;
    }
    let body = p
        .get("plane")
        .and_then(|v| v.get("body"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    state.sketches.insert(
        fid.to_string(),
        SketchRec {
            name,
            frame,
            entities,
            refs,
            body,
        },
    );
    res.created_sketch = Some(fid.to_string());
    Ok(())
}

pub fn register(r: Registry) -> Registry {
    r.with("sketch", sketch)
}
