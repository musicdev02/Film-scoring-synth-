//! Preset (de)serialisation and validation.

use super::json::Json;
use super::*;
use crate::tuning::Tuning;

#[derive(Default, Debug, Clone)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

fn param_value_json(def: &PDef, v: f32) -> Json {
    if def.scale == Scale::Choice {
        Json::Str(def.choices[(v.round() as usize).min(def.choices.len() - 1)].to_string())
    } else {
        Json::num(v)
    }
}

fn layer_sel_json(l: i8) -> Json {
    match l {
        -1 => Json::Str("global".into()),
        -2 => Json::Str("all".into()),
        n => Json::Num(n as f64),
    }
}

pub fn to_json(p: &Preset) -> String {
    let mut root = vec![
        ("format".to_string(), Json::Str(FORMAT_NAME.into())),
        ("version".to_string(), Json::Num(FORMAT_VERSION as f64)),
        ("name".to_string(), Json::Str(p.name.clone())),
        ("category".to_string(), Json::Str(p.category.clone())),
        ("author".to_string(), Json::Str(p.author.clone())),
        ("description".to_string(), Json::Str(p.description.clone())),
    ];
    if p.scl.is_some() {
        let mut t = vec![("scl".to_string(), Json::Str(p.scl.clone().unwrap()))];
        if let Some(k) = &p.kbm {
            t.push(("kbm".to_string(), Json::Str(k.clone())));
        }
        root.push(("tuning".into(), Json::Obj(t)));
    }
    let gd = global_defaults();
    let g: Vec<(String, Json)> = (0..NG)
        .filter(|&i| p.global[i] != gd[i])
        .map(|i| {
            (
                GLOBAL_PARAMS[i].id.to_string(),
                param_value_json(&GLOBAL_PARAMS[i], p.global[i]),
            )
        })
        .collect();
    root.push(("global".into(), Json::Obj(g)));
    let ld = layer_defaults();
    let mut layers = Vec::new();
    for l in &p.layers {
        let params: Vec<(String, Json)> = (0..NL)
            .filter(|&i| l.p[i] != ld[i])
            .map(|i| {
                (
                    LAYER_PARAMS[i].id.to_string(),
                    param_value_json(&LAYER_PARAMS[i], l.p[i]),
                )
            })
            .collect();
        let slots: Vec<Json> = l
            .slots
            .iter()
            .filter(|s| s.src != Src::None)
            .map(|s| {
                let mut o = vec![
                    ("src".to_string(), Json::Str(s.src.name().into())),
                    (
                        "dst".to_string(),
                        Json::Str(LAYER_PARAMS[s.dst as usize].id.into()),
                    ),
                    ("amount".to_string(), Json::num(s.amount)),
                ];
                if s.via != Src::None {
                    o.push(("via".into(), Json::Str(s.via.name().into())));
                }
                if s.curve != Curve::Linear {
                    o.push((
                        "curve".into(),
                        Json::Str(CURVE_NAMES[s.curve as usize].into()),
                    ));
                }
                Json::Obj(o)
            })
            .collect();
        layers.push(Json::Obj(vec![
            ("name".to_string(), Json::Str(l.name.clone())),
            ("params".to_string(), Json::Obj(params)),
            ("mod".to_string(), Json::Arr(slots)),
        ]));
    }
    root.push(("layers".into(), Json::Arr(layers)));
    if !p.macro_maps.is_empty() {
        let maps: Vec<Json> = p
            .macro_maps
            .iter()
            .map(|m| {
                let id = if m.layer == -1 {
                    GLOBAL_PARAMS[m.param as usize].id
                } else {
                    LAYER_PARAMS[m.param as usize].id
                };
                Json::Obj(vec![
                    (
                        "macro".to_string(),
                        Json::Str(MACRO_NAMES[m.macro_idx as usize].into()),
                    ),
                    ("layer".to_string(), layer_sel_json(m.layer)),
                    ("param".to_string(), Json::Str(id.into())),
                    ("amount".to_string(), Json::num(m.amount)),
                ])
            })
            .collect();
        root.push(("macro_map".into(), Json::Arr(maps)));
    }
    let def_art = default_articulations();
    let same = p.articulations.len() == def_art.len()
        && p.articulations
            .iter()
            .zip(def_art.iter())
            .all(|(a, b)| a.name == b.name && a.overrides == b.overrides);
    if !same {
        let arts: Vec<Json> = p
            .articulations
            .iter()
            .map(|a| {
                let set: Vec<Json> = a
                    .overrides
                    .iter()
                    .map(|o| {
                        let def = if o.layer == -1 {
                            &GLOBAL_PARAMS[o.param as usize]
                        } else {
                            &LAYER_PARAMS[o.param as usize]
                        };
                        Json::Obj(vec![
                            ("layer".to_string(), layer_sel_json(o.layer)),
                            ("param".to_string(), Json::Str(def.id.into())),
                            ("value".to_string(), param_value_json(def, o.value)),
                        ])
                    })
                    .collect();
                Json::Obj(vec![
                    ("name".to_string(), Json::Str(a.name.clone())),
                    ("set".to_string(), Json::Arr(set)),
                ])
            })
            .collect();
        root.push(("articulations".into(), Json::Arr(arts)));
    }
    if p.arp_steps != [ArpStep::default(); 16] {
        let steps: Vec<Json> = p
            .arp_steps
            .iter()
            .map(|s| {
                Json::Obj(vec![
                    ("on".to_string(), Json::Bool(s.on)),
                    ("gate".to_string(), Json::num(s.gate)),
                    ("vel".to_string(), Json::num(s.vel)),
                    ("transpose".to_string(), Json::Num(s.transpose as f64)),
                    ("prob".to_string(), Json::num(s.prob)),
                    ("tie".to_string(), Json::Bool(s.tie)),
                ])
            })
            .collect();
        root.push(("arp_steps".into(), Json::Arr(steps)));
    }
    Json::Obj(root).to_string_pretty()
}

fn read_value(def: &PDef, v: &Json, ctx: &str, rep: &mut Report) -> Option<f32> {
    match v {
        Json::Str(s) => {
            if def.scale == Scale::Choice {
                match def.choice_index(s) {
                    Some(i) => Some(i as f32),
                    None => {
                        rep.errors.push(format!(
                            "{ctx}: '{s}' is not a valid choice (one of {})",
                            def.choices.join(", ")
                        ));
                        None
                    }
                }
            } else {
                rep.errors.push(format!("{ctx}: expected a number"));
                None
            }
        }
        Json::Num(n) => {
            let n = *n as f32;
            if n < def.min - 1e-4 * (def.max - def.min).abs()
                || n > def.max + 1e-4 * (def.max - def.min).abs()
            {
                rep.errors.push(format!(
                    "{ctx}: value {n} out of range [{}, {}]",
                    def.min, def.max
                ));
                None
            } else {
                Some(def.clamp(n))
            }
        }
        Json::Bool(b) if def.scale == Scale::Choice && def.choices.len() == 2 => {
            Some(*b as u8 as f32)
        }
        _ => {
            rep.errors.push(format!("{ctx}: unsupported value type"));
            None
        }
    }
}

fn layer_sel(j: &Json, nlayers: usize, ctx: &str, rep: &mut Report) -> Option<i8> {
    match j {
        Json::Str(s) if s == "global" => Some(-1),
        Json::Str(s) if s == "all" => Some(-2),
        Json::Num(n) if *n >= 0.0 && (*n as usize) < nlayers && n.fract() == 0.0 => Some(*n as i8),
        _ => {
            rep.errors.push(format!(
                "{ctx}: invalid layer selector (use 0..{}, \"global\" or \"all\")",
                nlayers.max(1) - 1
            ));
            None
        }
    }
}

/// Parse and validate a preset. Errors accumulate in `rep`; the returned preset is best-effort.
pub fn parse_preset(src: &str, rep: &mut Report) -> Option<Preset> {
    let root = match Json::parse(src) {
        Ok(j) => j,
        Err(e) => {
            rep.errors.push(e);
            return None;
        }
    };
    if root.as_obj().is_none() {
        rep.errors.push("top level must be an object".into());
        return None;
    }
    match root.get("format").and_then(|f| f.as_str()) {
        Some(FORMAT_NAME) => {}
        Some(other) => rep.errors.push(format!("unknown format '{other}'")),
        None => rep.errors.push("missing 'format'".into()),
    }
    match root.get("version").and_then(|v| v.as_f64()) {
        Some(v) if v as u32 > FORMAT_VERSION => rep.errors.push(format!(
            "preset version {v} is newer than supported {FORMAT_VERSION}"
        )),
        Some(v) if v < 1.0 => rep.errors.push("invalid version".into()),
        Some(_) => {}
        None => rep.errors.push("missing 'version'".into()),
    }
    let known = [
        "format",
        "version",
        "name",
        "category",
        "author",
        "description",
        "tuning",
        "global",
        "layers",
        "macro_map",
        "articulations",
        "arp_steps",
    ];
    for (k, _) in root.as_obj().unwrap() {
        if !known.contains(&k.as_str()) {
            rep.warnings.push(format!("unknown top-level key '{k}'"));
        }
    }
    let mut p = Preset::new("", "");
    p.articulations = default_articulations();
    p.name = root
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if p.name.is_empty() {
        rep.errors.push("preset needs a non-empty 'name'".into());
    }
    p.category = root
        .get("category")
        .and_then(|v| v.as_str())
        .unwrap_or("Uncategorised")
        .to_string();
    p.author = root
        .get("author")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    p.description = root
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if let Some(t) = root.get("tuning") {
        p.scl = t.get("scl").and_then(|v| v.as_str()).map(|s| s.to_string());
        p.kbm = t.get("kbm").and_then(|v| v.as_str()).map(|s| s.to_string());
        if let Some(scl) = &p.scl {
            if let Err(e) = Tuning::from_scl(scl, p.kbm.as_deref(), 440.0) {
                rep.errors.push(format!("tuning: {e}"));
            }
        }
    }
    if let Some(g) = root.get("global") {
        for (k, v) in g.as_obj().map(|o| o.as_slice()).unwrap_or(&[]) {
            match global_param_index(k) {
                Some(i) => {
                    if let Some(x) = read_value(&GLOBAL_PARAMS[i], v, &format!("global.{k}"), rep) {
                        p.global[i] = x;
                    }
                }
                None => rep.errors.push(format!("unknown global parameter '{k}'")),
            }
        }
    }
    let layers = root.get("layers").and_then(|l| l.as_arr());
    match layers {
        None => rep.errors.push("missing 'layers' array".into()),
        Some(ls) if ls.is_empty() => rep.errors.push("a preset needs at least one layer".into()),
        Some(ls) if ls.len() > MAX_LAYERS => rep
            .errors
            .push(format!("too many layers ({} > {MAX_LAYERS})", ls.len())),
        Some(ls) => {
            for (li, l) in ls.iter().enumerate() {
                let mut lp = LayerPatch {
                    name: l
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Layer")
                        .to_string(),
                    ..LayerPatch::default()
                };
                for (k, v) in l
                    .get("params")
                    .and_then(|v| v.as_obj())
                    .map(|o| o.as_slice())
                    .unwrap_or(&[])
                {
                    match layer_param_index(k) {
                        Some(i) => {
                            if let Some(x) = read_value(
                                &LAYER_PARAMS[i],
                                v,
                                &format!("layers[{li}].params.{k}"),
                                rep,
                            ) {
                                lp.p[i] = x;
                            }
                        }
                        None => rep
                            .errors
                            .push(format!("layers[{li}]: unknown parameter '{k}'")),
                    }
                }
                if lp.p[L::KeyLo as usize] > lp.p[L::KeyHi as usize] {
                    rep.errors.push(format!("layers[{li}]: key_lo > key_hi"));
                }
                if lp.p[L::VelLo as usize] > lp.p[L::VelHi as usize] {
                    rep.errors.push(format!("layers[{li}]: vel_lo > vel_hi"));
                }
                if lp.p[L::E3LoopStart as usize] > lp.p[L::E3LoopEnd as usize]
                    && lp.p[L::E3Loop as usize] > 0.5
                {
                    rep.warnings
                        .push(format!("layers[{li}]: env3 loop start after loop end"));
                }
                let mods = l
                    .get("mod")
                    .and_then(|v| v.as_arr())
                    .cloned()
                    .unwrap_or_default();
                if mods.len() > NSLOTS {
                    rep.errors
                        .push(format!("layers[{li}]: more than {NSLOTS} mod slots"));
                }
                for (si, m) in mods.iter().take(NSLOTS).enumerate() {
                    let ctx = format!("layers[{li}].mod[{si}]");
                    let src = m
                        .get("src")
                        .and_then(|v| v.as_str())
                        .and_then(Src::from_name);
                    let via = match m.get("via").and_then(|v| v.as_str()) {
                        None => Some(Src::None),
                        Some(s) => Src::from_name(s),
                    };
                    let dst = m
                        .get("dst")
                        .and_then(|v| v.as_str())
                        .and_then(layer_param_index);
                    let curve = match m.get("curve").and_then(|v| v.as_str()) {
                        None => Some(Curve::Linear),
                        Some(s) => Curve::from_name(s),
                    };
                    let amount = m.get("amount").and_then(|v| v.as_f64());
                    match (src, via, dst, curve, amount) {
                        (Some(_), Some(_), Some(dst), Some(_), Some(_)) if !is_modulatable(dst) => {
                            rep.errors.push(format!("{ctx}: '{}' cannot be a mod-matrix target (per-voice only)", LAYER_PARAMS[dst].id));
                        }
                        (Some(src), Some(via), Some(dst), Some(curve), Some(a)) => {
                            if a.abs() > 4.0 {
                                rep.warnings.push(format!("{ctx}: very large amount {a}"));
                            }
                            lp.slots[si] = ModSlot { src, via, dst: dst as u16, amount: a as f32, curve };
                        }
                        _ => rep.errors.push(format!("{ctx}: needs valid 'src', 'dst' and 'amount' (and valid optional 'via'/'curve')")),
                    }
                }
                p.layers.push(lp);
            }
        }
    }
    let nl = p.layers.len();
    if let Some(maps) = root.get("macro_map").and_then(|m| m.as_arr()) {
        for (mi, m) in maps.iter().enumerate() {
            let ctx = format!("macro_map[{mi}]");
            let mname = m.get("macro").and_then(|v| v.as_str());
            let midx =
                mname.and_then(|n| MACRO_NAMES.iter().position(|x| x.eq_ignore_ascii_case(n)));
            let layer = m.get("layer").and_then(|j| layer_sel(j, nl, &ctx, rep));
            let amount = m.get("amount").and_then(|v| v.as_f64());
            let pname = m.get("param").and_then(|v| v.as_str());
            match (midx, layer, amount, pname) {
                (Some(mi_), Some(layer), Some(a), Some(pn)) => {
                    let idx = if layer == -1 {
                        global_param_index(pn)
                    } else {
                        layer_param_index(pn)
                    };
                    match idx {
                        Some(i) => p.macro_maps.push(MacroMap {
                            macro_idx: mi_ as u8,
                            layer,
                            param: i as u16,
                            amount: a as f32,
                        }),
                        None => rep.errors.push(format!("{ctx}: unknown parameter '{pn}'")),
                    }
                }
                _ => rep.errors.push(format!(
                    "{ctx}: needs valid 'macro', 'layer', 'param', 'amount'"
                )),
            }
        }
    }
    if let Some(arts) = root.get("articulations").and_then(|a| a.as_arr()) {
        if arts.len() > NUM_ARTICULATIONS {
            rep.errors
                .push(format!("at most {NUM_ARTICULATIONS} articulations"));
        }
        p.articulations.clear();
        for (ai, a) in arts.iter().take(NUM_ARTICULATIONS).enumerate() {
            let mut art = Articulation {
                name: a
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("articulation")
                    .to_string(),
                overrides: Vec::new(),
            };
            for (oi, o) in a
                .get("set")
                .and_then(|v| v.as_arr())
                .cloned()
                .unwrap_or_default()
                .iter()
                .enumerate()
            {
                let ctx = format!("articulations[{ai}].set[{oi}]");
                let layer = o.get("layer").and_then(|j| layer_sel(j, nl, &ctx, rep));
                let pn = o.get("param").and_then(|v| v.as_str());
                if let (Some(layer), Some(pn), Some(val)) = (layer, pn, o.get("value")) {
                    let (idx, def) = if layer == -1 {
                        (
                            global_param_index(pn),
                            global_param_index(pn).map(|i| &GLOBAL_PARAMS[i]),
                        )
                    } else {
                        (
                            layer_param_index(pn),
                            layer_param_index(pn).map(|i| &LAYER_PARAMS[i]),
                        )
                    };
                    match (idx, def) {
                        (Some(i), Some(def)) => {
                            if let Some(x) = read_value(def, val, &ctx, rep) {
                                art.overrides.push(ArtOverride {
                                    layer,
                                    param: i as u16,
                                    value: x,
                                });
                            }
                        }
                        _ => rep.errors.push(format!("{ctx}: unknown parameter '{pn}'")),
                    }
                } else {
                    rep.errors
                        .push(format!("{ctx}: needs 'layer', 'param', 'value'"));
                }
            }
            p.articulations.push(art);
        }
        while p.articulations.len() < NUM_ARTICULATIONS {
            let d = default_articulations();
            p.articulations.push(d[p.articulations.len()].clone());
        }
    }
    if let Some(steps) = root.get("arp_steps").and_then(|a| a.as_arr()) {
        if steps.len() > 16 {
            rep.errors.push("arp_steps: at most 16 steps".into());
        }
        for (i, s) in steps.iter().take(16).enumerate() {
            let mut st = ArpStep::default();
            if let Some(b) = s.get("on").and_then(|v| v.as_bool()) {
                st.on = b;
            }
            if let Some(v) = s.get("gate").and_then(|v| v.as_f64()) {
                st.gate = (v as f32).clamp(0.05, 2.0);
            }
            if let Some(v) = s.get("vel").and_then(|v| v.as_f64()) {
                st.vel = (v as f32).clamp(0.0, 1.5);
            }
            if let Some(v) = s.get("transpose").and_then(|v| v.as_f64()) {
                if v.abs() > 48.0 {
                    rep.errors
                        .push(format!("arp_steps[{i}]: transpose out of range"));
                }
                st.transpose = v.clamp(-48.0, 48.0) as i8;
            }
            if let Some(v) = s.get("prob").and_then(|v| v.as_f64()) {
                st.prob = (v as f32).clamp(0.0, 1.0);
            }
            if let Some(b) = s.get("tie").and_then(|v| v.as_bool()) {
                st.tie = b;
            }
            p.arp_steps[i] = st;
        }
    }
    Some(p)
}

pub fn from_json(src: &str) -> Result<Preset, String> {
    let mut rep = Report::default();
    let p = parse_preset(src, &mut rep);
    match (p, rep.errors.is_empty()) {
        (Some(p), true) => Ok(p),
        _ => Err(rep.errors.join("; ")),
    }
}

pub fn validate(src: &str) -> Report {
    let mut rep = Report::default();
    parse_preset(src, &mut rep);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_preserves_everything() {
        let mut p = Preset::new("Test", "Pads");
        p.description = "A \"quoted\" description".into();
        p.set("rev.decay", 12.5)
            .choose("dly.mode", "mono")
            .map_global("tension", "rev.shimmer", 0.4);
        let l = p.add_layer("Main");
        l.set("osc.mode", 1.0)
            .choose("wt.table", "choir")
            .set("f1.cutoff", 1234.5);
        l.modulate("lfo1", "f1.cutoff", 0.25);
        l.modulate_full("env3", "modwheel", "wt.pos", -0.5, "exp");
        p.map_layer("darkness", None, "f1.cutoff", -0.5);
        p.set_articulation(1, |a| {
            a.set_layer(Some(0), "amp.s", 0.1);
        });
        p.arp_steps[2].on = false;
        p.arp_steps[3].transpose = 7;
        p.scl = Some("t\n2\n700.\n2/1\n".into());
        let s = to_json(&p);
        let q = from_json(&s).unwrap_or_else(|e| panic!("{e}\n{s}"));
        assert_eq!(q.name, p.name);
        assert_eq!(q.description, p.description);
        assert_eq!(q.global, p.global);
        assert_eq!(q.layers[0].p, p.layers[0].p);
        assert_eq!(q.layers[0].slots[0].dst, p.layers[0].slots[0].dst);
        assert_eq!(q.layers[0].slots[1].via, Src::ModWheel);
        assert_eq!(q.layers[0].slots[1].curve, Curve::Exp);
        assert_eq!(q.macro_maps, p.macro_maps);
        assert_eq!(q.articulations[1].overrides, p.articulations[1].overrides);
        assert_eq!(q.arp_steps, p.arp_steps);
        assert_eq!(q.scl, p.scl);
        // writing again is stable
        assert_eq!(to_json(&q), s);
    }

    #[test]
    fn validation_catches_problems() {
        let bad = r#"{"format":"filmsynth-preset","version":1,"name":"x","global":{"nope.param":1,"rev.decay":9999,"dly.mode":"wrong"},
            "layers":[{"params":{"layer.key_lo":100,"layer.key_hi":10,"osc.mode":"banana"},"mod":[{"src":"zzz","dst":"f1.cutoff","amount":1}]}]}"#;
        let r = validate(bad);
        assert!(r.errors.iter().any(|e| e.contains("nope.param")));
        assert!(r.errors.iter().any(|e| e.contains("out of range")));
        assert!(r.errors.iter().any(|e| e.contains("not a valid choice")));
        assert!(r.errors.iter().any(|e| e.contains("key_lo > key_hi")));
        assert!(r.errors.iter().any(|e| e.contains("mod[0]")));
        assert!(!validate("not json").ok());
        assert!(!validate(
            r#"{"format":"filmsynth-preset","version":99,"name":"a","layers":[{}]}"#
        )
        .ok());
        assert!(
            validate(r#"{"format":"filmsynth-preset","version":1,"name":"a","layers":[{}]}"#).ok()
        );
    }
}
