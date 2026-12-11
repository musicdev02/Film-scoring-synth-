//! Preset data model. JSON (de)serialisation lives in `json.rs` / `io.rs`, factory presets in
//! `factory.rs`.

pub mod factory;
pub mod io;
pub mod json;

use crate::params::*;
use crate::seq::ArpStep;

pub const FORMAT_NAME: &str = "filmsynth-preset";
pub const FORMAT_VERSION: u32 = 1;
pub const MAX_LAYERS: usize = 8;
pub const NUM_ARTICULATIONS: usize = 6;
pub const ARTICULATION_NAMES: [&str; NUM_ARTICULATIONS] = [
    "sustain", "staccato", "tremolo", "pulsing", "swell", "bright",
];

#[derive(Clone, Debug)]
pub struct LayerPatch {
    pub name: String,
    pub p: [f32; NL],
    pub slots: [ModSlot; NSLOTS],
}

impl Default for LayerPatch {
    fn default() -> Self {
        LayerPatch {
            name: "Layer".into(),
            p: layer_defaults(),
            slots: [ModSlot::default(); NSLOTS],
        }
    }
}

impl LayerPatch {
    pub fn set(&mut self, id: &str, v: f32) -> &mut Self {
        let i = layer_param_index(id).unwrap_or_else(|| panic!("unknown layer param '{id}'"));
        self.p[i] = LAYER_PARAMS[i].clamp(v);
        self
    }
    /// Set a choice parameter by name.
    pub fn choose(&mut self, id: &str, name: &str) -> &mut Self {
        let i = layer_param_index(id).unwrap_or_else(|| panic!("unknown layer param '{id}'"));
        let c = LAYER_PARAMS[i]
            .choice_index(name)
            .unwrap_or_else(|| panic!("unknown choice '{name}' for '{id}'"));
        self.p[i] = c as f32;
        self
    }
    /// Add a mod matrix slot in the first free position.
    pub fn modulate(&mut self, src: &str, dst: &str, amount: f32) -> &mut Self {
        self.modulate_full(src, "none", dst, amount, "linear")
    }
    pub fn modulate_full(
        &mut self,
        src: &str,
        via: &str,
        dst: &str,
        amount: f32,
        curve: &str,
    ) -> &mut Self {
        let slot = self
            .slots
            .iter_mut()
            .find(|s| s.src == Src::None)
            .expect("mod matrix full");
        slot.src = Src::from_name(src).unwrap_or_else(|| panic!("unknown source '{src}'"));
        slot.via = Src::from_name(via).unwrap_or_else(|| panic!("unknown via '{via}'"));
        slot.dst = layer_param_index(dst).unwrap_or_else(|| panic!("unknown dst '{dst}'")) as u16;
        assert!(
            is_modulatable(slot.dst as usize),
            "'{dst}' cannot be a mod-matrix target"
        );
        slot.amount = amount;
        slot.curve = Curve::from_name(curve).unwrap_or_else(|| panic!("unknown curve '{curve}'"));
        self
    }
}

/// Assign a macro (0..8) to a parameter: `layer` is -1 for global parameters, -2 for all layers,
/// otherwise a layer index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacroMap {
    pub macro_idx: u8,
    pub layer: i8,
    pub param: u16,
    pub amount: f32,
}

/// A patch variant applied while an articulation is active (`layer` as in `MacroMap`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtOverride {
    pub layer: i8,
    pub param: u16,
    pub value: f32,
}

#[derive(Clone, Debug)]
pub struct Articulation {
    pub name: String,
    pub overrides: Vec<ArtOverride>,
}

#[derive(Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub category: String,
    pub author: String,
    pub description: String,
    pub version: u32,
    pub global: [f32; NG],
    pub layers: Vec<LayerPatch>,
    pub macro_maps: Vec<MacroMap>,
    pub articulations: Vec<Articulation>,
    pub arp_steps: [ArpStep; 16],
    pub scl: Option<String>,
    pub kbm: Option<String>,
}

impl Default for Preset {
    fn default() -> Self {
        Preset {
            name: "Init".into(),
            category: "Init".into(),
            author: "FilmSynth".into(),
            description: String::new(),
            version: FORMAT_VERSION,
            global: global_defaults(),
            layers: vec![LayerPatch::default()],
            macro_maps: Vec::new(),
            articulations: default_articulations(),
            arp_steps: [ArpStep::default(); 16],
            scl: None,
            kbm: None,
        }
    }
}

impl Preset {
    pub fn new(name: &str, category: &str) -> Preset {
        Preset {
            name: name.into(),
            category: category.into(),
            layers: Vec::new(),
            ..Preset::default()
        }
    }

    pub fn set(&mut self, id: &str, v: f32) -> &mut Self {
        let i = global_param_index(id).unwrap_or_else(|| panic!("unknown global param '{id}'"));
        self.global[i] = GLOBAL_PARAMS[i].clamp(v);
        self
    }
    pub fn choose(&mut self, id: &str, name: &str) -> &mut Self {
        let i = global_param_index(id).unwrap_or_else(|| panic!("unknown global param '{id}'"));
        let c = GLOBAL_PARAMS[i]
            .choice_index(name)
            .unwrap_or_else(|| panic!("unknown choice '{name}' for '{id}'"));
        self.global[i] = c as f32;
        self
    }
    pub fn add_layer(&mut self, name: &str) -> &mut LayerPatch {
        assert!(self.layers.len() < MAX_LAYERS);
        self.layers.push(LayerPatch {
            name: name.into(),
            ..LayerPatch::default()
        });
        self.layers.last_mut().unwrap()
    }
    /// Assign a macro (1-based name such as "tension") to a global parameter.
    pub fn map_global(&mut self, macro_name: &str, dst: &str, amount: f32) -> &mut Self {
        let m = macro_index(macro_name);
        let p = global_param_index(dst).unwrap_or_else(|| panic!("unknown global param '{dst}'"));
        self.macro_maps.push(MacroMap {
            macro_idx: m as u8,
            layer: -1,
            param: p as u16,
            amount,
        });
        self
    }
    /// Assign a macro to a layer parameter (`layer` = None applies to all layers).
    pub fn map_layer(
        &mut self,
        macro_name: &str,
        layer: Option<usize>,
        dst: &str,
        amount: f32,
    ) -> &mut Self {
        let m = macro_index(macro_name);
        let p = layer_param_index(dst).unwrap_or_else(|| panic!("unknown layer param '{dst}'"));
        self.macro_maps.push(MacroMap {
            macro_idx: m as u8,
            layer: layer.map(|l| l as i8).unwrap_or(-2),
            param: p as u16,
            amount,
        });
        self
    }
    pub fn set_articulation(
        &mut self,
        index: usize,
        f: impl FnOnce(&mut Articulation),
    ) -> &mut Self {
        f(&mut self.articulations[index]);
        self
    }
}

impl Articulation {
    pub fn set_layer(&mut self, layer: Option<usize>, id: &str, v: f32) -> &mut Self {
        let i = layer_param_index(id).unwrap_or_else(|| panic!("unknown layer param '{id}'"));
        self.overrides.push(ArtOverride {
            layer: layer.map(|l| l as i8).unwrap_or(-2),
            param: i as u16,
            value: LAYER_PARAMS[i].clamp(v),
        });
        self
    }
    pub fn set_global(&mut self, id: &str, v: f32) -> &mut Self {
        let i = global_param_index(id).unwrap_or_else(|| panic!("unknown global param '{id}'"));
        self.overrides.push(ArtOverride {
            layer: -1,
            param: i as u16,
            value: GLOBAL_PARAMS[i].clamp(v),
        });
        self
    }
}

pub fn macro_index(name: &str) -> usize {
    const NAMES: [&str; 8] = [
        "tension",
        "intensity",
        "darkness",
        "space",
        "motion",
        "weight",
        "grit",
        "evolve",
    ];
    NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name))
        .or_else(|| {
            name.parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .filter(|n| *n < 8)
        })
        .unwrap_or_else(|| panic!("unknown macro '{name}'"))
}

pub const MACRO_NAMES: [&str; 8] = [
    "tension",
    "intensity",
    "darkness",
    "space",
    "motion",
    "weight",
    "grit",
    "evolve",
];

/// Default articulation set: sustain, staccato, tremolo, pulsing (ostinato), swell, bright.
/// Each is a patch variant applied on top of the preset; presets may override any of them.
pub fn default_articulations() -> Vec<Articulation> {
    let mut v: Vec<Articulation> = ARTICULATION_NAMES
        .iter()
        .map(|n| Articulation {
            name: n.to_string(),
            overrides: Vec::new(),
        })
        .collect();
    v[1].set_layer(None, "amp.a", 0.004)
        .set_layer(None, "amp.d", 0.18)
        .set_layer(None, "amp.s", 0.0)
        .set_layer(None, "amp.r", 0.12);
    v[2].set_layer(None, "trem.depth", 0.85)
        .set_layer(None, "trem.rate", 9.0);
    v[3].set_global("arp.mode_on", 2.0)
        .set_global("arp.rate", 6.0)
        .set_global("arp.gate", 0.45);
    v[4].set_layer(None, "amp.a", 1.6)
        .set_layer(None, "amp.r", 1.2)
        .set_layer(None, "f1.env", 3.0)
        .set_layer(None, "e2.a", 1.6)
        .set_layer(None, "e2.d", 3.0);
    v[5].set_layer(None, "f1.cutoff", 9000.0)
        .set_layer(None, "f1.res", 0.35)
        .set_layer(None, "a.pw", 0.3);
    v
}
