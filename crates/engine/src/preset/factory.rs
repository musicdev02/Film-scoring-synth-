//! Factory presets, built with the preset builder DSL. They are also exported as JSON files in
//! `presets/` by `filmsynth export-presets`.
//!
//! Conventions: macros (Tension, Intensity, Darkness, Space, Motion, Weight, Grit, Evolve) are all
//! at 0 when a preset loads, so every preset sounds as authored; turning a macro up moves the
//! patch in the direction named. Mod-matrix and macro amounts are in normalised parameter units.

use super::*;

/// Standard macro assignments shared by most presets (applied to all layers / global FX).
fn macros(p: &mut Preset) {
    p.map_layer("tension", None, "osc.detune", 0.25)
        .map_layer("tension", None, "f1.res", 0.22)
        .map_layer("tension", None, "f1.cutoff", 0.06)
        .map_layer("tension", None, "trem.depth", 0.12)
        .map_layer("intensity", None, "layer.level", 0.12)
        .map_layer("intensity", None, "f1.cutoff", 0.16)
        .map_layer("intensity", None, "f1.drive", 0.25)
        .map_global("intensity", "sat.drive", 0.12)
        .map_layer("darkness", None, "f1.cutoff", -0.38)
        .map_layer("darkness", None, "f1.res", -0.05)
        .map_global("space", "rev.return", 0.25)
        .map_global("space", "rev.decay", 0.25)
        .map_layer("space", None, "layer.send_rev", 0.3)
        .map_global("space", "dly.return", 0.1)
        .map_layer("motion", None, "lfo1.rate", 0.1)
        .map_layer("motion", None, "trem.depth", 0.2)
        .map_global("motion", "chorus.return", 0.15)
        .map_global("motion", "pan.depth", 0.25)
        .map_global("weight", "eq1.gain", 0.28)
        .map_layer("weight", None, "a.sub", 0.35)
        .map_layer("grit", None, "f1.drive", 0.4)
        .map_global("grit", "sat.drive", 0.4)
        .map_global("grit", "bit.mix", 0.25)
        .map_layer("evolve", None, "wt.pos", 0.5)
        .map_layer("evolve", None, "gr.pos", 0.5)
        .map_layer("evolve", None, "lfo2.rate", 0.08);
}

/// Reverb tail settings.
fn hall(p: &mut Preset, decay: f32, ret: f32, damp: f32) {
    p.set("rev.decay", decay)
        .set("rev.return", ret)
        .set("rev.damp", damp);
}

fn base(name: &str, cat: &str, desc: &str) -> Preset {
    let mut p = Preset::new(name, cat);
    p.description = desc.into();
    p
}

fn pad_env(l: &mut LayerPatch, a: f32, d: f32, s: f32, r: f32) {
    l.set("amp.a", a)
        .set("amp.d", d)
        .set("amp.s", s)
        .set("amp.r", r);
}

fn all_part1() -> Vec<Preset> {
    vec![
        vast_strings(),
        glass_cathedral(),
        choir_of_ghosts(),
        aurora_wash(),
        warm_analog_bed(),
        abyss_drone(),
        singing_bowl_drone(),
        bowed_cello_drone(),
        breathing_machine(),
        braam_classic(),
        braam_hybrid(),
        low_horns(),
        riser_four_bars(),
        reverse_swell(),
        whoosh_pass(),
        impact_boom(),
        sub_drop(),
        gong_hit(),
        evolving_glass(),
        granular_cloud(),
        frozen_choir(),
        pizzicato(),
        harp_pluck(),
        sul_pont_violins(),
        cello_legato(),
        taiko_hybrid(),
        metal_percussion(),
        glitch_stutter(),
        sub_808(),
        sub_growl(),
        ostinato_strings(),
        dark_arp(),
        heartbeat(),
        glass_bells(),
        music_box_ice(),
        crystal_bells(),
        anxiety_bed(),
        dread_cluster(),
        dark_fog(),
        cavern_whispers(),
        microtonal_pad(),
        trailer_dynamics(),
        fm_brass_hit(),
        shimmer_freeze(),
        angels_choir(),
        dark_liturgy(),
        reese_pressure(),
        sub_pulse(),
        cluster_tension(),
        trailer_hit_stack(),
        ocean_impact(),
        bowed_strings(),
        midnight_ostinato(),
        temple_bells(),
        rain_glass(),
        winter_drone(),
        minor_braam_stack(),
        growl_bass(),
        iron_impact(),
        darker_riser(),
    ]
}
fn all_part2() -> Vec<Preset> {
    vec![
        subharmonic_drone(),
        clockwork_ostinato(),
        war_drums(),
        reverse_bells(),
        alarm_cluster(),
        orchestral_hit(),
        col_legno(),
        wind_chimes(),
        edo19_pad(),
        void_choir_drone(),
        sunken_bells(),
        hybrid_trailer_pulse(),
        northern_pad(),
        tremolo_strings(),
        taiko_roll(),
        shepard_riser(),
        foghorn_bass(),
        lyrical_horn_braam(),
        carillon(),
        mri_machine(),
        siren_braam(),
        cannon_impact(),
        wobble_bass(),
        bowed_pad(),
        granular_drone(),
        broken_arp(),
        hail_percussion(),
        underwater_choir(),
        harmonic_strings(),
        geiger_tension(),
        children_choir(),
        scifi_interface(),
        vox_pad(),
        factory_drone(),
        builder_808(),
        tuba_braam(),
        glass_smash(),
        jet_riser(),
        viola_solo(),
        anvil_percussion(),
        dental_drill(),
        glockenspiel(),
        vinyl_texture(),
        score_starter(),
        edo31_bells(),
        cave_drone(),
        night_forest(),
        monks_chant(),
        cloud_strings_pad(),
        string_drone(),
        fuzz_bass(),
        sub_riser(),
        frame_drum(),
        klaxon_tension(),
        opera_trailer(),
        just_drone(),
        machine_arp(),
        harp_arp(),
        desert_pad(),
        tibetan_drone(),
    ]
}
fn all_part3() -> Vec<Preset> {
    vec![
        square_bass(),
        war_horn_braam(),
        meteor_impact(),
        stinger_riser(),
        cello_harmonics(),
        shaker_percussion(),
        church_bells(),
        strings_screech(),
        midnight_pad(),
        hurdy_drone(),
        acid_bass(),
        doom_braam(),
        thunder_impact(),
        uplifter_riser(),
        solo_violin(),
        bongo_percussion(),
        chime_tower(),
        power_station(),
        lava_drone(),
        noir_score(),
        iceland_pad(),
        didge_drone(),
        dub_bass(),
        trombone_braam(),
        cymbal_crash(),
        orchestral_riser(),
        double_bass_solo(),
        castanet_percussion(),
        hand_pan(),
        air_raid_tension(),
        ocean_texture(),
        cyber_trailer(),
        spring_pad(),
        bagpipe_drone(),
        finger_bass(),
        elephant_braam(),
        drum_tower_impact(),
        vocal_riser(),
        cello_section(),
        rattle_roll(),
        wind_bell(),
        sub_alarm_tension(),
        ice_cave(),
        neo_western(),
        sunrise_pad(),
        organ_drone(),
        moog_bass(),
        baroque_braam(),
        cannon_sub(),
        whistle_riser(),
        pizzicato_solo(),
        woodblock_percussion(),
        porcelain_bell(),
        stalker_tension(),
        ash_field(),
        space_station(),
        autumn_pad(),
        reactor_drone(),
        wobble_sub(),
        war_braam(),
    ]
}
fn all_part4() -> Vec<Preset> {
    vec![
        glass_cannon(),
        staircase_riser(),
        section_violins(),
        bass_drum_percussion(),
        temple_gong(),
        deadline_tension(),
        deep_current(),
        final_boss_trailer(),
        golden_hour_pad(),
        harbor_drone(),
        tracker_bass(),
        castle_braam(),
        iceberg_impact(),
        jetstream_riser(),
        solo_cello(),
        taiko_solo(),
        singing_bowl_bell(),
        nightmare_tension(),
        black_sand(),
        heist_score(),
        velvet_pad(),
        string_machine_drone(),
        dub_techno_bass(),
        hydra_braam(),
        comet_impact(),
        elevator_riser(),
        viola_section(),
        bottle_percussion(),
        ice_bells(),
        countdown_tension(),
        ashen_choir(),
        blockbuster_score(),
        glasshouse_pad(),
        engine_drone(),
        sub_fuzz_bass(),
        valkyrie_braam(),
        meteor_shower_impact(),
        launch_riser(),
        cello_pizz_solo(),
        hand_drum_percussion(),
        music_box_bell(),
        klaxon_drill_tension(),
        deep_sea(),
        heist_two_score(),
        ember_pad(),
        beacon_drone(),
        reese_two_bass(),
        citadel_braam(),
        avalanche_impact(),
        stairwell_riser(),
        octave_strings(),
        iron_drum_percussion(),
        bronze_bell(),
        broadcast_tension(),
        midnight_rain(),
        final_trailer_score(),
        strata_pad(),
        abyss_choir_drone(),
        grind_bass(),
        titan_braam(),
    ]
}
fn all_part5() -> Vec<Preset> {
    vec![
        fissure_impact(),
        altitude_riser(),
        bass_section(),
        shaman_drum(),
        windchime_bell(),
        perimeter_tension(),
        ashfall_dark(),
        blockbuster_two(),
        twilight_pad(),
        diesel_drone(),
        breakbeat_bass(),
        warship_braam(),
        quake_impact(),
        helium_riser(),
        viola_pizz_solo(),
        tom_percussion(),
        dinner_chime(),
        siren_tension(),
        foghorn_dark(),
        blockbuster_three(),
        mirage_pad(),
        shipyard_drone(),
        fretless_bass(),
        bastion_braam(),
        comet_crash(),
        trill_riser(),
        viola_pizz_section(),
        bongos_percussion(),
        temple_chime(),
        klaxon_two_tension(),
        lava_field_dark(),
        blockbuster_four(),
        sunset_boulevard_pad(),
        harbor_fog_drone(),
        acid_two_bass(),
        colossus_braam(),
        cave_in_impact(),
        vibrato_riser(),
        cello_pizz_section(),
        viola_pizz_choir(),
        click_percussion(),
        porcelain_tower_bell(),
        perimeter_two_tension(),
        ashfall_two_dark(),
        blockbuster_five(),
        highland_pad(),
        cathedral_drone(),
        hoover_bass(),
        valhalla_braam(),
        glacier_impact(),
        staircase_two_riser(),
        octave_violins(),
        anvil_two_percussion(),
        crystal_bells_two(),
        deadline_two_tension(),
        midnight_surf_dark(),
        blockbuster_six(),
        polar_night_pad(),
        harbor_bell_drone(),
        sub_pulse_two(),
    ]
}
fn all_part6() -> Vec<Preset> {
    vec![
        citadel_two_braam(),
        comet_crash_two(),
        altitude_two_riser(),
        viola_section_two(),
        tom_two_percussion(),
        temple_bell_two(),
        perimeter_three_tension(),
        deep_current_two(),
        blockbuster_seven(),
        harvest_pad(),
        kiln_drone(),
        sub_saw_bass(),
        citadel_three_braam(),
        glacier_two_impact(),
        altitude_three_riser(),
        viola_solo_two(),
        tom_three_percussion(),
        temple_bell_three(),
        perimeter_four_tension(),
        deep_current_three(),
        blockbuster_eight(),
        ember_sky_pad(),
        kiln_two_drone(),
        grind_two_bass(),
        titan_two_braam(),
        fissure_two_impact(),
        altitude_four_riser(),
        viola_solo_three(),
        tom_four_percussion(),
        temple_bell_four(),
        perimeter_five_tension(),
        deep_current_four(),
        blockbuster_nine(),
        dune_sea_pad(),
        foundry_drone(),
        sub_fuzz_two_bass(),
        titan_three_braam(),
        fissure_three_impact(),
        altitude_five_riser(),
        viola_solo_four(),
        tom_five_percussion(),
        temple_bell_five(),
        perimeter_six_tension(),
        deep_current_five(),
        blockbuster_ten(),
        dune_meadow_pad(),
        kiln_three_drone(),
        sub_fuzz_three_bass(),
        titan_four_braam(),
        fissure_four_impact(),
        altitude_six_riser(),
        viola_solo_five(),
        tom_six_percussion(),
        temple_bell_six(),
        perimeter_seven_tension(),
        deep_current_six(),
        blockbuster_eleven(),
        dune_sea_two_pad(),
        kiln_four_drone(),
        sub_fuzz_four_bass(),
        titan_five_braam(),
        fissure_five_impact(),
        altitude_seven_riser(),
        viola_solo_six(),
        tom_seven_percussion(),
        temple_bell_seven(),
        perimeter_eight_tension(),
        deep_current_seven(),
        blockbuster_twelve(),
        dune_sea_three_pad(),
        kiln_five_drone(),
        sub_fuzz_five_bass(),
        titan_six_braam(),
        fissure_six_impact(),
        altitude_eight_riser(),
        viola_solo_seven(),
        tom_eight_percussion(),
        temple_bell_eight(),
        perimeter_nine_tension(),
        deep_current_eight(),
        blockbuster_thirteen(),
        dune_sea_four_pad(),
        kiln_six_drone(),
        sub_fuzz_six_bass(),
        titan_seven_braam(),
        fissure_seven_impact(),
        altitude_nine_riser(),
        viola_solo_eight(),
        tom_nine_percussion(),
        temple_bell_nine(),
        perimeter_ten_tension(),
        deep_current_nine(),
        blockbuster_fourteen(),
        dune_sea_five_pad(),
        kiln_seven_drone(),
        sub_fuzz_seven_bass(),
        titan_eight_braam(),
        fissure_eight_impact(),
        altitude_ten_riser(),
        viola_solo_nine(),
        tom_ten_percussion(),
        temple_bell_ten(),
        perimeter_eleven_tension(),
        deep_current_ten(),
        blockbuster_fifteen(),
        dune_sea_six_pad(),
        kiln_eight_drone(),
        sub_fuzz_eight_bass(),
        titan_nine_braam(),
        fissure_nine_impact(),
        altitude_eleven_riser(),
        viola_solo_ten(),
        tom_eleven_percussion(),
        temple_bell_eleven(),
        perimeter_twelve_tension(),
        deep_current_eleven(),
        blockbuster_sixteen(),
        dune_sea_seven_pad(),
        kiln_nine_drone(),
        sub_fuzz_nine_bass(),
        titan_ten_braam(),
        fissure_ten_impact(),
        altitude_twelve_riser(),
        viola_solo_eleven(),
        tom_twelve_percussion(),
        temple_bell_twelve(),
        perimeter_thirteen_tension(),
        deep_current_twelve(),
        blockbuster_seventeen(),
        dune_sea_eight_pad(),
        kiln_ten_drone(),
        sub_fuzz_ten_bass(),
        titan_eleven_braam(),
        fissure_eleven_impact(),
        altitude_thirteen_riser(),
        viola_solo_twelve(),
        tom_thirteen_percussion(),
        temple_bell_thirteen(),
        perimeter_fourteen_tension(),
        deep_current_thirteen(),
        blockbuster_eighteen(),
        dune_sea_nine_pad(),
        kiln_eleven_drone(),
        sub_fuzz_eleven_bass(),
        titan_twelve_braam(),
        fissure_twelve_impact(),
        altitude_fourteen_riser(),
        viola_solo_thirteen(),
        tom_fourteen_percussion(),
        temple_bell_fourteen(),
        perimeter_fifteen_tension(),
        deep_current_fourteen(),
        blockbuster_nineteen(),
        dune_sea_ten_pad(),
        kiln_twelve_drone(),
        sub_fuzz_twelve_bass(),
        titan_thirteen_braam(),
        fissure_thirteen_impact(),
        altitude_fifteen_riser(),
        viola_solo_fourteen(),
        tom_fifteen_percussion(),
        temple_bell_fifteen(),
        perimeter_sixteen_tension(),
        deep_current_fifteen(),
        blockbuster_twenty(),
        dune_sea_eleven_pad(),
        kiln_thirteen_drone(),
        sub_fuzz_thirteen_bass(),
        titan_fourteen_braam(),
        fissure_fourteen_impact(),
        altitude_sixteen_riser(),
        viola_solo_fifteen(),
        tom_sixteen_percussion(),
        temple_bell_sixteen(),
        perimeter_seventeen_tension(),
        deep_current_sixteen(),
        blockbuster_twenty_one(),
        dune_sea_twelve_pad(),
        kiln_fourteen_drone(),
        sub_fuzz_fourteen_bass(),
        titan_fifteen_braam(),
        fissure_fifteen_impact(),
        altitude_seventeen_riser(),
        viola_solo_sixteen(),
        tom_seventeen_percussion(),
        temple_bell_seventeen(),
        perimeter_eighteen_tension(),
        deep_current_seventeen(),
        blockbuster_twenty_two(),
        dune_sea_thirteen_pad(),
        kiln_fifteen_drone(),
        sub_fuzz_fifteen_bass(),
        titan_sixteen_braam(),
        fissure_sixteen_impact(),
        altitude_eighteen_riser(),
        viola_solo_seventeen(),
        tom_eighteen_percussion(),
        temple_bell_eighteen(),
        perimeter_nineteen_tension(),
        deep_current_eighteen(),
        blockbuster_twenty_three(),
        dune_sea_fourteen_pad(),
        kiln_sixteen_drone(),
        sub_fuzz_sixteen_bass(),
        titan_seventeen_braam(),
        fissure_seventeen_impact(),
        altitude_nineteen_riser(),
        viola_solo_eighteen(),
        tom_nineteen_percussion(),
        temple_bell_nineteen(),
        perimeter_twenty_tension(),
        deep_current_nineteen(),
        blockbuster_twenty_four(),
        dune_sea_fifteen_pad(),
        kiln_seventeen_drone(),
        sub_fuzz_seventeen_bass(),
        titan_eighteen_braam(),
        fissure_eighteen_impact(),
        altitude_twenty_riser(),
        viola_solo_nineteen(),
        tom_twenty_percussion(),
        temple_bell_twenty(),
        perimeter_twenty_one_tension(),
        deep_current_twenty(),
        blockbuster_twenty_five(),
        dune_sea_sixteen_pad(),
        kiln_eighteen_drone(),
        sub_fuzz_eighteen_bass(),
        titan_nineteen_braam(),
        fissure_nineteen_impact(),
        altitude_twenty_one_riser(),
        viola_solo_twenty(),
        tom_twenty_one_percussion(),
        temple_bell_twenty_one(),
        perimeter_twenty_two_tension(),
        deep_current_twenty_one(),
        blockbuster_twenty_six(),
        dune_sea_seventeen_pad(),
        kiln_nineteen_drone(),
        sub_fuzz_nineteen_bass(),
        titan_twenty_braam(),
        fissure_twenty_impact(),
        altitude_twenty_two_riser(),
        viola_solo_twenty_one(),
        tom_twenty_two_percussion(),
        temple_bell_twenty_two(),
        perimeter_twenty_three_tension(),
        deep_current_twenty_two(),
        blockbuster_twenty_seven(),
        dune_sea_eighteen_pad(),
        kiln_twenty_drone(),
        sub_fuzz_twenty_bass(),
        titan_twenty_one_braam(),
        fissure_twenty_one_impact(),
        altitude_twenty_three_riser(),
        viola_solo_twenty_two(),
        tom_twenty_three_percussion(),
        temple_bell_twenty_three(),
        perimeter_twenty_four_tension(),
        deep_current_twenty_three(),
        blockbuster_twenty_eight(),
        dune_sea_nineteen_pad(),
        kiln_twenty_one_drone(),
        sub_fuzz_twenty_one_bass(),
        titan_twenty_two_braam(),
        fissure_twenty_two_impact(),
        altitude_twenty_four_riser(),
        viola_solo_twenty_three(),
        tom_twenty_four_percussion(),
        temple_bell_twenty_four(),
        perimeter_twenty_five_tension(),
        deep_current_twenty_four(),
        blockbuster_twenty_nine(),
        dune_sea_twenty_pad(),
        kiln_twenty_two_drone(),
        sub_fuzz_twenty_two_bass(),
        titan_twenty_three_braam(),
        fissure_twenty_three_impact(),
        altitude_twenty_five_riser(),
        viola_solo_twenty_four(),
        tom_twenty_five_percussion(),
        temple_bell_twenty_five(),
        perimeter_twenty_six_tension(),
        deep_current_twenty_five(),
        blockbuster_thirty(),
        dune_sea_twenty_one_pad(),
        kiln_twenty_three_drone(),
        sub_fuzz_twenty_three_bass(),
        titan_twenty_four_braam(),
        fissure_twenty_four_impact(),
        altitude_twenty_six_riser(),
        viola_solo_twenty_five(),
        tom_twenty_six_percussion(),
        temple_bell_twenty_six(),
        perimeter_twenty_seven_tension(),
        deep_current_twenty_six(),
        blockbuster_thirty_one(),
    ]
}

pub fn all() -> Vec<Preset> {
    let mut v = Vec::new();
    v.extend(all_part1());
    v.extend(all_part2());
    v.extend(all_part3());
    v.extend(all_part4());
    v.extend(all_part5());
    v.extend(all_part6());
    for p in v.iter_mut() {
        if p.author.is_empty() {
            p.author = "FilmSynth".into();
        }
    }
    v
}

pub fn names() -> Vec<String> {
    all().into_iter().map(|p| p.name).collect()
}

pub fn get(name: &str) -> Option<Preset> {
    all()
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
}

// ---------------------------------------------------------------- pads

fn vast_strings() -> Preset {
    let mut p = base(
        "Vast Strings",
        "Pad",
        "Wide detuned saw ensemble with slow bloom. CC1 opens the filter.",
    );
    hall(&mut p, 7.0, 0.7, 0.5);
    p.set("chorus.return", 0.4).set("master.gain", 0.402);
    let l = p.add_layer("Strings");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 22.0)
        .set("osc.spread", 0.9)
        .set("a.wave1", 0.0)
        .set("a.level2", 0.6)
        .set("a.semi2", 12.0);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1400.0)
        .set("f1.res", 0.12)
        .set("f1.env", 1.0);
    pad_env(l, 2.2, 1.0, 0.85, 3.5);
    l.set("e2.a", 3.0)
        .set("e2.d", 3.0)
        .set("e2.s", 0.5)
        .set("layer.send_rev", 0.4)
        .set("layer.send_cho", 0.3)
        .set("layer.drift", 0.4);
    l.modulate("lfo1", "f1.cutoff", 0.04).set("lfo1.rate", 0.2);
    l.modulate("modwheel", "f1.cutoff", 0.3)
        .modulate("aftertouch", "osc.detune", 0.2);
    macros(&mut p);
    p
}

fn glass_cathedral() -> Preset {
    let mut p = base(
        "Glass Cathedral",
        "Pad",
        "Glassy wavetable pad with shimmer reverb tail.",
    );
    hall(&mut p, 12.0, 0.9, 0.35);
    p.set("rev.shimmer", 0.35)
        .set("rev.mod_depth", 0.5)
        .set("master.gain", 0.900);
    let l = p.add_layer("Glass");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "glass")
        .set("wt.pos", 0.3)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 6000.0)
        .set("f1.res", 0.15);
    pad_env(l, 1.8, 2.0, 0.8, 4.0);
    l.set("layer.send_rev", 0.7)
        .set("lfo1.rate", 0.13)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "wt.pos", 0.25)
        .modulate("modwheel", "wt.pos", 0.4);
    macros(&mut p);
    p
}

fn choir_of_ghosts() -> Preset {
    let mut p = base(
        "Choir of Ghosts",
        "Choir",
        "Formant-filtered saw choir; vowels drift slowly, Evolve speeds them up.",
    );
    hall(&mut p, 9.0, 0.8, 0.4);
    p.set("master.gain", 0.262);
    let l = p.add_layer("Formant Choir");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.5)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 4000.0);
    pad_env(l, 1.4, 1.0, 0.9, 3.0);
    l.set("lfo1.rate", 0.11)
        .set("lfo1.shape", 7.0)
        .set("layer.send_rev", 0.45)
        .set("layer.send_cho", 0.2);
    l.modulate("lfo1", "f1.vowel", 0.35)
        .modulate("modwheel", "f1.gender", 0.5);
    let w = p.add_layer("Wavetable Voices");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "choir")
        .set("wt.pos", 0.5)
        .set("layer.level", 0.5)
        .set("osc.uni", 3.0);
    pad_env(w, 1.8, 1.0, 0.9, 3.0);
    w.set("layer.send_rev", 0.5).set("lfo2.rate", 0.07);
    w.modulate("lfo2", "wt.pos", 0.3);
    macros(&mut p);
    p.map_layer("evolve", None, "lfo1.rate", 0.15);
    p
}

fn aurora_wash() -> Preset {
    let mut p = base(
        "Aurora Wash",
        "Pad",
        "Additive vocal-glass spectrum with a slowly rippling partial field.",
    );
    hall(&mut p, 10.0, 0.8, 0.3);
    p.set("master.gain", 0.779);
    let l = p.add_layer("Additive");
    l.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 48.0)
        .set("add.tilt", 0.6)
        .set("add.ripple", 0.7)
        .set("add.ripple_rate", 0.2);
    l.set("add.stretch", 0.0006)
        .set("osc.uni", 2.0)
        .set("osc.detune", 9.0)
        .set("layer.level", 0.9);
    pad_env(l, 3.0, 1.0, 0.9, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.09);
    l.modulate("lfo1", "add.tilt", 0.15);
    p.set("chorus.return", 0.35);
    macros(&mut p);
    p
}

fn warm_analog_bed() -> Preset {
    let mut p = base(
        "Warm Analog Bed",
        "Pad",
        "Soft triangle/saw bed with tape saturation; warm and unobtrusive under dialogue.",
    );
    hall(&mut p, 4.5, 0.5, 0.6);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.25)
        .set("sat.mix", 0.6)
        .set("chorus.return", 0.5)
        .set("master.gain", 0.374);
    let l = p.add_layer("Bed");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.wave1", 0.0)
        .set("a.wave2", 2.0)
        .set("a.level2", 0.8)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.2)
        .set("layer.drift", 0.6);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.1)
        .set("f1.drive", 0.15)
        .set("f1.env", 0.6)
        .set("f1.keytrack", 0.5);
    pad_env(l, 1.2, 1.5, 0.8, 2.5);
    l.set("layer.send_cho", 0.5).set("layer.send_rev", 0.25);
    l.modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- drones

fn abyss_drone() -> Preset {
    let mut p = base(
        "Abyss Drone",
        "Drone",
        "Sub-heavy detuned drone; endless sustain with slow filter breathing. Play low.",
    );
    hall(&mut p, 14.0, 0.6, 0.6);
    p.set("master.gain", 0.528)
        .set("width.bass_mono", 120.0)
        .set("eq1.gain", 3.0)
        .set("eq1.freq", 70.0);
    let l = p.add_layer("Sub Saws");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 18.0)
        .set("a.sub", 0.6)
        .set("a.level2", 0.7)
        .set("a.semi2", -12.0)
        .set("a.wave2", 1.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 260.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.3);
    pad_env(l, 4.0, 1.0, 1.0, 6.0);
    l.set("lfo1.rate", 0.07)
        .set("lfo2.rate", 0.031)
        .set("lfo2.shape", 7.0)
        .set("layer.send_rev", 0.4)
        .set("layer.drift", 0.5);
    l.modulate("lfo1", "f1.cutoff", 0.12)
        .modulate("lfo2", "osc.detune", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn singing_bowl_drone() -> Preset {
    let mut p = base(
        "Singing Bowl Drone",
        "Drone",
        "Continuously excited modal bowl; sustained beating overtones.",
    );
    hall(&mut p, 11.0, 0.8, 0.3);
    p.set("master.gain", 0.256);
    let l = p.add_layer("Bowl");
    l.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 12.0)
        .set("md.bow", 0.9)
        .set("md.strike", 0.4)
        .set("phy.decay", 20.0);
    l.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("layer.level", 0.9);
    pad_env(l, 3.0, 1.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.6).set("lfo1.rate", 0.3);
    l.modulate("lfo1", "md.bow", 0.08);
    macros(&mut p);
    p
}

fn bowed_cello_drone() -> Preset {
    let mut p = base(
        "Bowed Cello Drone",
        "Drone",
        "Waveguide bowed string with slow bow-pressure swell; play in the bass register.",
    );
    hall(&mut p, 5.0, 0.55, 0.5);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Bowed");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.55)
        .set("phy.pos", 0.12)
        .set("phy.bright", 0.5)
        .set("layer.level", 1.0);
    pad_env(l, 1.4, 1.0, 1.0, 2.0);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.15)
        .set("layer.drift", 0.3)
        .set("osc.uni", 2.0)
        .set("osc.detune", 6.0);
    l.modulate("lfo1", "phy.pressure", 0.1)
        .modulate("expression", "phy.speed", 0.25)
        .modulate("aftertouch", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn breathing_machine() -> Preset {
    let mut p = base(
        "Breathing Machine",
        "Drone",
        "Blown tube with LFO-driven breath cycles, like a sleeping industrial lung.",
    );
    hall(&mut p, 6.0, 0.6, 0.5);
    p.set("master.gain", 1.131);
    let l = p.add_layer("Tube");
    l.choose("osc.mode", "blown")
        .set("phy.pressure", 0.55)
        .set("phy.speed", 0.5)
        .set("phy.noise", 0.3)
        .set("phy.bright", 0.5);
    pad_env(l, 1.0, 1.0, 1.0, 2.5);
    l.set("lfo1.rate", 0.18)
        .set("layer.send_rev", 0.4)
        .set("osc.uni", 2.0)
        .set("osc.detune", 8.0);
    l.modulate("lfo1", "phy.speed", 0.2)
        .set("amp.gain", 0.9)
        .modulate("lfo1", "amp.gain", 0.1)
        .modulate("modwheel", "phy.noise", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- braams

fn braam_classic() -> Preset {
    let mut p = base(
        "Braam Classic",
        "Braam",
        "Huge detuned saw braam with pitch-dive onset and filter slam. Hold low notes.",
    );
    hall(&mut p, 5.0, 0.6, 0.5);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.8)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.718);
    p.set("width.bass_mono", 100.0);
    let l = p.add_layer("Saw Stack");
    l.set("osc.uni", 8.0)
        .set("osc.detune", 35.0)
        .set("a.level2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.wave2", 1.0)
        .set("a.sub", 0.5);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 350.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.5)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.5, 0.65, 2.5);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.25)
        .set("layer.send_rev", 0.3);
    l.modulate("env2", "osc.detune", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Braam Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.6)
        .set("cine.drive", 0.5)
        .set("layer.level", 0.55);
    pad_env(b, 0.01, 1.0, 1.0, 2.0);
    b.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn braam_hybrid() -> Preset {
    let mut p = base(
        "Braam Hybrid Brass",
        "Braam",
        "FM brass layer on top of a saw braam and a boom; CC1 fades the top layer in.",
    );
    hall(&mut p, 4.5, 0.55, 0.5);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.7)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 4.0)
        .set("master.gain", 0.635);
    let l = p.add_layer("Saw Braam");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.sub", 0.4);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.25)
        .set("f1.drive", 0.4)
        .set("f1.env", 3.5);
    pad_env(l, 0.08, 2.0, 0.7, 2.0);
    l.set("e2.a", 0.15).set("e2.d", 1.5).set("e2.s", 0.3);
    let f = p.add_layer("FM Brass");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio1", 1.0)
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 1.0)
        .set("fm.level2", 0.7)
        .set("fm.level3", 0.5)
        .set("fm.fb", 0.25);
    f.set("fm.dec2", 3.0)
        .set("fm.sus2", 0.5)
        .set("fm.dec3", 1.2)
        .set("fm.sus3", 0.4);
    pad_env(f, 0.12, 1.0, 0.85, 1.2);
    f.set("layer.level", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.35)
        .set("layer.dyn_hi", 1.0)
        .set("layer.send_rev", 0.4);
    f.modulate("velocity", "fm.level2", 0.3);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 4.0)
        .set("layer.level", 0.5);
    macros(&mut p);
    p
}

fn low_horns() -> Preset {
    let mut p = base(
        "Low Horns",
        "Braam",
        "Distant warhorn-ish saw brass with expression-controlled swell.",
    );
    hall(&mut p, 5.5, 0.6, 0.5);
    p.set("master.gain", 0.677)
        .set("comp.threshold", -20.0)
        .set("comp.ratio", 2.5)
        .set("comp.makeup", 3.0);
    let l = p.add_layer("Horns");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 9.0)
        .set("a.level2", 0.7)
        .set("a.semi2", 7.0)
        .set("a.wave2", 1.0)
        .set("a.fine2", -5.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.15)
        .set("f1.env", 2.5)
        .set("f1.keytrack", 0.4);
    pad_env(l, 0.45, 0.8, 0.9, 1.5);
    l.set("e2.a", 0.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.6)
        .set("lfo1.rate", 5.2)
        .set("lfo1.fade", 1.0)
        .set("layer.send_rev", 0.4);
    l.modulate("lfo1", "osc.pitch", 0.01)
        .modulate("modwheel", "f1.cutoff", 0.2);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- risers / fx

fn riser_four_bars() -> Preset {
    let mut p = base(
        "Riser Four Bars",
        "Riser",
        "Tempo-synced tension riser: length is 16 beats at the master tempo, sweep + noise + tone.",
    );
    hall(&mut p, 4.0, 0.5, 0.45);
    p.set("master.bpm", 120.0).set("master.gain", 1.761);
    let l = p.add_layer("Riser");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.span", 48.0)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.6)
        .set("cine.width", 0.9);
    pad_env(l, 0.005, 1.0, 1.0, 1.5);
    l.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn reverse_swell() -> Preset {
    let mut p = base(
        "Reverse Swell",
        "Riser",
        "Backwards-swelling pad ending in a hard cut; 8 beats at the master tempo.",
    );
    hall(&mut p, 6.0, 0.6, 0.4);
    p.set("master.bpm", 90.0).set("master.gain", 1.152);
    let l = p.add_layer("Reverse");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "reverse")
        .choose("cine.sync", "beats")
        .set("cine.beats", 8.0)
        .set("cine.tone", 0.7)
        .set("cine.noise", 0.4);
    pad_env(l, 0.005, 1.0, 1.0, 1.0);
    l.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn whoosh_pass() -> Preset {
    let mut p = base(
        "Whoosh Pass",
        "Riser",
        "Short filtered noise whoosh with panning sweep; transition fodder.",
    );
    hall(&mut p, 3.0, 0.4, 0.5);
    p.set("pan.depth", 0.0).set("master.gain", 0.432);
    let l = p.add_layer("Whoosh");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "whoosh")
        .set("cine.len", 2.2)
        .set("cine.noise", 0.9)
        .set("cine.width", 1.0);
    pad_env(l, 0.005, 1.0, 1.0, 1.0);
    l.set("layer.send_rev", 0.3).set("layer.send_dly", 0.2);
    p.set("dly.sync", 9.0)
        .set("dly.return", 0.4)
        .set("dly.feedback", 0.35);
    macros(&mut p);
    p
}

fn impact_boom() -> Preset {
    let mut p = base(
        "Impact Boom",
        "Impact",
        "Cinematic impact: transient, sub boom and a long reverb tail.",
    );
    hall(&mut p, 7.0, 0.8, 0.55);
    p.set("comp.threshold", -14.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.308)
        .set("width.bass_mono", 90.0);
    let l = p.add_layer("Impact");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.5)
        .set("cine.tone", 0.5)
        .set("cine.drive", 0.5)
        .set("layer.level", 0.9);
    pad_env(l, 0.001, 1.0, 1.0, 1.0);
    l.set("layer.send_rev", 0.7);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("layer.level", 0.7);
    pad_env(b, 0.001, 1.0, 1.0, 1.0);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn sub_drop() -> Preset {
    let mut p = base(
        "Sub Drop",
        "Impact",
        "Falling sub-bass drop with downer sweep; ends the trailer beat.",
    );
    hall(&mut p, 3.5, 0.4, 0.6);
    p.set("master.gain", 0.129).set("width.bass_mono", 200.0);
    let l = p.add_layer("Drop");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.8);
    let d = p.add_layer("Downer");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "downer")
        .set("cine.len", 3.0)
        .set("layer.level", 0.5)
        .set("layer.send_rev", 0.5);
    pad_env(d, 0.001, 1.0, 1.0, 0.8);
    macros(&mut p);
    p
}

fn gong_hit() -> Preset {
    let mut p = base(
        "Gong Hit",
        "Impact",
        "Modal gong with long inharmonic decay.",
    );
    hall(&mut p, 9.0, 0.7, 0.4);
    p.set("master.gain", 0.146);
    let l = p.add_layer("Gong");
    l.choose("osc.mode", "modal")
        .choose("md.set", "gong")
        .set("md.modes", 16.0)
        .set("md.strike", 0.6)
        .set("phy.decay", 14.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.002, 4.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.5).set("layer.vel_sens", 0.8);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- textures

fn evolving_glass() -> Preset {
    let mut p = base(
        "Evolving Glass",
        "Texture",
        "Looping multi-stage envelope scans a wavetable while a drifting LFO moves the filter.",
    );
    hall(&mut p, 9.0, 0.8, 0.35);
    p.set("master.gain", 0.561).set("chorus.return", 0.3);
    let l = p.add_layer("Scan");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "evolve")
        .set("osc.uni", 3.0)
        .set("osc.detune", 15.0)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 3500.0)
        .set("f1.res", 0.25);
    pad_env(l, 2.5, 1.0, 1.0, 4.0);
    l.set("e3.t1", 4.0)
        .set("e3.t2", 5.0)
        .set("e3.t3", 3.0)
        .set("e3.t4", 6.0)
        .set("e3.l1", 1.0)
        .set("e3.l2", 0.2)
        .set("e3.l3", 0.8)
        .set("e3.l4", 0.0)
        .set("e3.sus", 4.0)
        .set("e3.loop_start", 1.0)
        .set("e3.loop_end", 4.0)
        .choose("e3.loop", "on");
    l.choose("lfo1.shape", "smooth_random")
        .set("lfo1.rate", 0.3)
        .set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3);
    l.modulate("env3", "wt.pos", 0.8)
        .modulate("lfo1", "f1.cutoff", 0.12)
        .modulate("modwheel", "f1.res", 0.3);
    macros(&mut p);
    p
}

fn granular_cloud() -> Preset {
    let mut p = base(
        "Granular Cloud",
        "Texture",
        "Dense pad-source grain cloud with randomised pitch and slow scan.",
    );
    hall(&mut p, 8.0, 0.8, 0.4);
    p.set("master.gain", 0.369);
    let l = p.add_layer("Grains");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "pad")
        .set("gr.size", 220.0)
        .set("gr.density", 40.0)
        .set("gr.pos_jit", 0.25)
        .set("gr.pitch_jit", 0.15)
        .set("gr.scan", 0.05)
        .set("gr.spread", 0.9)
        .set("layer.level", 1.0);
    pad_env(l, 2.0, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.5).set("lfo1.rate", 0.08);
    l.modulate("lfo1", "gr.pos", 0.3)
        .modulate("modwheel", "gr.density", 0.3)
        .modulate("aftertouch", "gr.size", 0.2);
    macros(&mut p);
    p
}

fn frozen_choir() -> Preset {
    let mut p = base(
        "Frozen Choir Grains",
        "Texture",
        "Choir-source granulation, pitched down slightly, stretched into a hovering cloud.",
    );
    hall(&mut p, 11.0, 0.9, 0.35);
    p.set("rev.shimmer", 0.15).set("master.gain", 0.442);
    let l = p.add_layer("Choir Grains");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "choir")
        .set("gr.size", 350.0)
        .set("gr.density", 25.0)
        .set("gr.pos_jit", 0.12)
        .set("gr.scan", 0.01)
        .set("gr.pitch", -1.0)
        .set("gr.reverse", 0.15)
        .set("layer.level", 1.1);
    pad_env(l, 3.0, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.6).set("lfo1.rate", 0.05);
    l.modulate("lfo1", "gr.pos", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- strings

fn pizzicato() -> Preset {
    let mut p = base(
        "Pizzicato Strings",
        "Strings",
        "Karplus-Strong pizzicato with velocity-sensitive brightness.",
    );
    hall(&mut p, 2.5, 0.35, 0.6);
    p.set("master.gain", 0.787);
    let l = p.add_layer("Pizz");
    l.choose("osc.mode", "string")
        .set("phy.decay", 1.2)
        .set("phy.damp", 0.5)
        .set("phy.bright", 0.55)
        .set("phy.pos", 0.18)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.25);
    l.set("layer.send_rev", 0.3).set("layer.vel_sens", 0.7);
    l.modulate("velocity", "phy.bright", 0.35);
    macros(&mut p);
    p
}

fn harp_pluck() -> Preset {
    let mut p = base(
        "Harp Pluck",
        "Strings",
        "Long-ringing plucked string with slight stereo spread.",
    );
    hall(&mut p, 4.5, 0.5, 0.45);
    p.set("master.gain", 0.473);
    let l = p.add_layer("Harp");
    l.choose("osc.mode", "string")
        .set("phy.decay", 4.5)
        .set("phy.damp", 0.25)
        .set("phy.bright", 0.65)
        .set("phy.pos", 0.12)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.8);
    l.set("layer.send_rev", 0.4).set("layer.voice_pan", 0.4);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn sul_pont_violins() -> Preset {
    let mut p = base("Sul Pont Violins", "Strings", "Bowed strings played near the bridge: bright, glassy and nervous. Keyswitches: tremolo, swell, staccato.");
    hall(&mut p, 5.0, 0.6, 0.45);
    p.set("master.gain", 0.341).set("chorus.return", 0.3);
    let l = p.add_layer("Violins");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.04)
        .set("phy.bright", 0.75)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.55)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("layer.voice_pan", 0.5);
    pad_env(l, 0.5, 0.5, 1.0, 1.0);
    l.set("layer.send_rev", 0.4)
        .set("layer.send_cho", 0.4)
        .set("lfo1.rate", 5.5)
        .set("lfo1.fade", 1.5);
    l.modulate("lfo1", "osc.pitch", 0.004)
        .modulate("expression", "phy.speed", 0.2)
        .modulate("modwheel", "phy.bright", 0.3);
    l.choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.0)
        .set("layer.dyn_hi", 1.0);
    macros(&mut p);
    p
}

fn cello_legato() -> Preset {
    let mut p = base(
        "Cello Legato Solo",
        "Strings",
        "Mono legato bowed solo with portamento. Overlap notes for glides.",
    );
    hall(&mut p, 4.0, 0.5, 0.5);
    p.set("master.gain", 0.564);
    let l = p.add_layer("Cello");
    l.choose("osc.mode", "bowed")
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.12)
        .set("phy.pos", 0.14)
        .set("phy.bright", 0.5)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.55);
    pad_env(l, 0.18, 0.5, 1.0, 0.6);
    l.set("layer.send_rev", 0.3)
        .set("lfo1.rate", 5.0)
        .set("lfo1.fade", 0.8);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.2)
        .modulate("modwheel", "phy.bright", 0.35);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- hybrid percussion

fn taiko_hybrid() -> Preset {
    let mut p = base(
        "Taiko Hybrid",
        "Percussion",
        "Modal drum body layered with a boom and a noise slap.",
    );
    hall(&mut p, 4.0, 0.6, 0.5);
    p.set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.377)
        .set("trans.attack", 0.4);
    let l = p.add_layer("Drum");
    l.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 8.0)
        .set("md.strike", 0.8)
        .set("md.stretch", -0.2)
        .set("phy.decay", 1.4)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.5);
    l.set("layer.send_rev", 0.3).set("layer.transpose", -12.0);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 1.6)
        .set("layer.level", 0.6);
    pad_env(b, 0.001, 1.0, 1.0, 0.5);
    let n = p.add_layer("Slap");
    n.set("a.noise", 1.0)
        .set("a.level1", 0.0)
        .choose("a.noise_type", "pink")
        .choose("f1.type", "svf_bp")
        .set("f1.cutoff", 1800.0)
        .set("f1.res", 0.3)
        .set("layer.level", 0.5)
        .set("layer.send_rev", 0.5);
    pad_env(n, 0.001, 0.12, 0.0, 0.1);
    macros(&mut p);
    p
}

fn metal_percussion() -> Preset {
    let mut p = base(
        "Metal Percussion",
        "Percussion",
        "Inharmonic FM and modal clangs; anvil-and-chain texture for action cues.",
    );
    hall(&mut p, 3.5, 0.5, 0.4);
    p.set("master.gain", 0.380).set("trans.attack", 0.3);
    let l = p.add_layer("Clang");
    l.choose("osc.mode", "fm")
        .choose("fm.algo", "parallel")
        .set("fm.ratio1", 1.0)
        .set("fm.ratio2", 2.76)
        .set("fm.ratio3", 5.4)
        .set("fm.ratio4", 8.93)
        .set("fm.level2", 0.6)
        .set("fm.level3", 0.45)
        .set("fm.level4", 0.3);
    l.set("fm.dec1", 0.8)
        .set("fm.dec2", 0.5)
        .set("fm.dec3", 0.3)
        .set("fm.dec4", 0.2)
        .set("fm.sus1", 0.0)
        .set("fm.sus2", 0.0)
        .set("fm.sus3", 0.0)
        .set("fm.sus4", 0.0)
        .set("layer.level", 0.8);
    pad_env(l, 0.001, 0.8, 0.0, 0.4);
    l.set("layer.send_rev", 0.35);
    let m = p.add_layer("Plate");
    m.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.strike", 0.9)
        .set("phy.decay", 2.5)
        .set("layer.level", 0.6)
        .set("layer.transpose", 12.0);
    pad_env(m, 0.001, 1.0, 1.0, 0.5);
    m.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn glitch_stutter() -> Preset {
    let mut p = base(
        "Glitch Stutter",
        "Percussion",
        "Tempo-synced stutter generator, 1/16 grid with digital grit.",
    );
    hall(&mut p, 2.0, 0.3, 0.5);
    p.set("master.bpm", 110.0)
        .set("bit.bits", 10.0)
        .set("bit.mix", 0.3)
        .set("master.gain", 1.392);
    let l = p.add_layer("Glitch");
    l.choose("osc.mode", "cinematic")
        .choose("cine.kind", "glitch")
        .choose("cine.sync", "beats")
        .set("cine.beats", 8.0)
        .set("cine.rate", 3.0)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.3);
    pad_env(l, 0.001, 1.0, 1.0, 0.4);
    l.set("layer.send_dly", 0.3).set("layer.send_rev", 0.2);
    p.set("dly.sync", 6.0).set("dly.return", 0.35);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- bass

fn sub_808() -> Preset {
    let mut p = base(
        "Sub Cinema",
        "Bass",
        "Clean sine sub with soft saturation for harmonics on small speakers; mono legato glide.",
    );
    hall(&mut p, 2.0, 0.15, 0.7);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.4)
        .set("master.gain", 0.238)
        .set("width.bass_mono", 400.0);
    let l = p.add_layer("Sub");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.4)
        .choose("a.sub_wave", "sine")
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.08);
    pad_env(l, 0.01, 0.8, 0.85, 0.5);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 700.0)
        .set("f1.env", 0.0)
        .set("layer.send_rev", 0.05)
        .set("layer.level", 1.0);
    l.modulate("velocity", "f1.cutoff", 0.15);
    macros(&mut p);
    p
}

fn sub_growl() -> Preset {
    let mut p = base(
        "Sub Growl",
        "Bass",
        "Driven ladder-filtered saw with LFO growl; tension bass.",
    );
    hall(&mut p, 2.5, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.35)
        .set("master.gain", 0.624)
        .set("width.bass_mono", 200.0)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0);
    let l = p.add_layer("Growl");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("a.sub", 0.6)
        .choose("layer.voice_mode", "mono");
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.6)
        .set("f1.env", 2.0)
        .set("lfo1.rate", 3.0)
        .choose("lfo1.shape", "wobble");
    pad_env(l, 0.01, 0.6, 0.8, 0.3);
    l.set("e2.a", 0.01)
        .set("e2.d", 0.4)
        .set("e2.s", 0.2)
        .set("layer.send_rev", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.12)
        .modulate("modwheel", "lfo1.rate", 0.3)
        .modulate("aftertouch", "f1.drive", 0.3);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- arps / ostinatos

fn ostinato_strings() -> Preset {
    let mut p = base("Ostinato Strings", "Arp", "Pulse sequencer: the held chord is re-struck on every 1/8 with an accent pattern. Short-string, driving.");
    hall(&mut p, 3.5, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.55)
        .set("arp.swing", 0.1)
        .set("master.bpm", 120.0)
        .set("master.gain", 0.670);
    for (i, v) in [1.0, 0.55, 0.75, 0.55, 0.9, 0.55, 0.75, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    p.set("arp.steps", 8.0);
    let l = p.add_layer("Short Strings");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.15)
        .set("f1.env", 1.5)
        .set("f1.vel", 1.0);
    pad_env(l, 0.01, 0.25, 0.0, 0.2);
    l.set("e2.a", 0.005)
        .set("e2.d", 0.2)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.3);
    l.modulate("modwheel", "f1.cutoff", 0.3)
        .set("amp.gain", 0.85)
        .modulate("velocity", "amp.gain", 0.15);
    macros(&mut p);
    p
}

fn dark_arp() -> Preset {
    let mut p = base(
        "Dark Arp",
        "Arp",
        "Up-down arpeggio over two octaves with ping-pong delay; moody synth pulse.",
    );
    hall(&mut p, 4.0, 0.4, 0.55);
    p.choose("arp.mode_on", "arp")
        .choose("arp.pattern", "updown")
        .set("arp.rate", 3.0)
        .set("arp.octaves", 2.0)
        .set("arp.gate", 0.5)
        .set("master.bpm", 100.0)
        .set("master.gain", 0.633);
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.45)
        .set("dly.return", 0.45);
    for i in [3usize, 7, 11] {
        p.arp_steps[i].vel = 1.0;
    }
    let l = p.add_layer("Pulse");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.6)
        .set("a.semi2", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 8.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.2)
        .set("f1.env", 3.0);
    pad_env(l, 0.003, 0.2, 0.0, 0.15);
    l.set("e2.a", 0.003)
        .set("e2.d", 0.22)
        .set("e2.s", 0.0)
        .set("layer.send_dly", 0.5)
        .set("layer.send_rev", 0.25);
    l.modulate("lfo1", "a.pw", 0.15).set("lfo1.rate", 0.4);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn heartbeat() -> Preset {
    let mut p = base(
        "Heartbeat",
        "Arp",
        "Two-thump sub pulse pattern (lub-dub) on a tied-step sequencer; slow tension builder.",
    );
    hall(&mut p, 3.0, 0.3, 0.7);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.3)
        .set("master.bpm", 72.0)
        .set("arp.steps", 4.0)
        .set("master.gain", 0.354)
        .set("width.bass_mono", 400.0);
    p.arp_steps[0].vel = 1.0;
    p.arp_steps[1].vel = 0.6;
    p.arp_steps[2].on = false;
    p.arp_steps[3].on = false;
    let l = p.add_layer("Thump");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.5)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 220.0)
        .set("f1.env", 0.0)
        .set("layer.send_rev", 0.15);
    pad_env(l, 0.002, 0.25, 0.0, 0.2);
    l.set("e2.a", 0.002).set("e2.d", 0.12).set("e2.s", 0.0);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- bells

fn glass_bells() -> Preset {
    let mut p = base(
        "Glass Bells",
        "Bell",
        "Classic 4-op FM bells with slow decays; high register.",
    );
    hall(&mut p, 6.0, 0.6, 0.4);
    p.set("master.gain", 0.512);
    let l = p.add_layer("FM Bell");
    l.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio1", 1.0)
        .set("fm.ratio2", 3.5)
        .set("fm.ratio3", 1.0)
        .set("fm.ratio4", 7.07)
        .set("fm.level2", 0.5)
        .set("fm.level4", 0.25);
    l.set("fm.dec1", 6.0)
        .set("fm.dec2", 2.5)
        .set("fm.dec3", 4.0)
        .set("fm.dec4", 1.2)
        .set("fm.sus1", 0.0)
        .set("fm.sus2", 0.0)
        .set("fm.sus3", 0.0)
        .set("fm.sus4", 0.0);
    pad_env(l, 0.001, 5.0, 0.0, 2.0);
    l.set("layer.send_rev", 0.5)
        .set("layer.level", 0.9)
        .set("layer.voice_pan", 0.3);
    l.modulate("velocity", "fm.level2", 0.3);
    macros(&mut p);
    p
}

fn music_box_ice() -> Preset {
    let mut p = base(
        "Music Box Ice",
        "Bell",
        "Tiny bar-modal music box with long cold reverb, ideal for lullaby-horror motifs.",
    );
    hall(&mut p, 8.0, 0.8, 0.35);
    p.set("master.gain", 0.715)
        .set("dly.sync", 7.0)
        .set("dly.return", 0.25)
        .set("dly.feedback", 0.4);
    let l = p.add_layer("Box");
    l.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 6.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 2.5)
        .set("layer.transpose", 12.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 3.0, 0.0, 1.5);
    l.set("layer.send_rev", 0.6).set("layer.send_dly", 0.3);
    macros(&mut p);
    p
}

fn crystal_bells() -> Preset {
    let mut p = base(
        "Crystal Additive Bells",
        "Bell",
        "Additive inharmonic bell spectrum with partial-wise decay (higher partials die first).",
    );
    hall(&mut p, 7.0, 0.6, 0.4);
    p.set("master.gain", 0.744);
    let l = p.add_layer("Crystal");
    l.choose("osc.mode", "additive")
        .choose("add.spectrum", "bell")
        .set("add.partials", 24.0)
        .set("add.stretch", 0.012)
        .set("add.decay", 0.8)
        .set("add.time", 6.0)
        .set("add.tilt", 0.4);
    pad_env(l, 0.001, 5.0, 0.0, 2.0);
    l.set("layer.send_rev", 0.5).set("layer.level", 0.9);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- tension / dark ambient

fn anxiety_bed() -> Preset {
    let mut p = base(
        "Anxiety Bed",
        "Tension",
        "Detuned, tremolo-fluttering saw bed with a resonant sweep; Tension macro makes it worse.",
    );
    hall(&mut p, 6.0, 0.6, 0.5);
    p.set("master.gain", 0.555)
        .set("phaser.mix", 0.3)
        .set("phaser.rate", 0.12);
    let l = p.add_layer("Unease");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 40.0)
        .set("osc.spread", 1.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.semi2", 1.0)
        .set("a.fine2", 0.0);
    l.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.55)
        .set("trem.depth", 0.3)
        .set("trem.rate", 6.5);
    pad_env(l, 2.0, 1.0, 1.0, 3.0);
    l.choose("lfo1.shape", "smooth_random")
        .set("lfo1.rate", 0.4)
        .set("layer.send_rev", 0.35);
    l.modulate("lfo1", "f1.cutoff", 0.15)
        .modulate("modwheel", "trem.depth", 0.4);
    macros(&mut p);
    p.map_layer("tension", None, "trem.rate", 0.3);
    p
}

fn dread_cluster() -> Preset {
    let mut p = base(
        "Dread Cluster",
        "Tension",
        "Minor-second cluster built into the patch (osc2 a semitone up), dark filter, slow swell.",
    );
    hall(&mut p, 8.0, 0.7, 0.55);
    p.set("master.gain", 0.373);
    let l = p.add_layer("Cluster");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.wave1", 1.0)
        .set("a.wave2", 0.0)
        .set("a.level2", 0.9)
        .set("a.semi2", 1.0)
        .set("a.fine2", 0.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.25)
        .set("f1.env", 1.5);
    pad_env(l, 3.5, 1.0, 1.0, 4.5);
    l.set("e2.a", 5.0)
        .set("e2.d", 4.0)
        .set("e2.s", 0.6)
        .set("lfo1.rate", 0.1)
        .set("layer.send_rev", 0.4)
        .set("layer.drift", 0.4);
    l.modulate("lfo1", "f1.cutoff", 0.08)
        .modulate("modwheel", "f1.cutoff", 0.4);
    macros(&mut p);
    p
}

fn dark_fog() -> Preset {
    let mut p = base(
        "Dark Fog",
        "Dark Ambient",
        "Brown-noise fog beneath a barely-audible pad, slow random filtering.",
    );
    hall(&mut p, 12.0, 0.8, 0.6);
    p.set("master.gain", 0.702);
    let l = p.add_layer("Fog");
    l.set("a.noise", 0.8)
        .choose("a.noise_type", "brown")
        .set("a.level1", 0.35)
        .set("osc.uni", 3.0)
        .set("osc.detune", 20.0)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.3);
    pad_env(l, 4.0, 1.0, 1.0, 6.0);
    l.choose("lfo1.shape", "smooth_random")
        .set("lfo1.rate", 0.15)
        .set("layer.send_rev", 0.6)
        .set("layer.level", 1.0);
    l.modulate("lfo1", "f1.cutoff", 0.2);
    macros(&mut p);
    p
}

fn cavern_whispers() -> Preset {
    let mut p = base(
        "Cavern Whispers",
        "Dark Ambient",
        "Sample-and-hold formant whispers in a cave; breath noise through moving vowels.",
    );
    hall(&mut p, 10.0, 0.9, 0.4);
    p.set("master.gain", 0.754)
        .set("pan.depth", 0.3)
        .set("pan.rate", 0.2);
    let l = p.add_layer("Whisper");
    l.set("a.noise", 1.0)
        .set("a.level1", 0.2)
        .choose("a.noise_type", "pink")
        .choose("f1.type", "formant")
        .set("f1.res", 0.7)
        .set("f1.vowel", 1.0);
    pad_env(l, 2.5, 1.0, 1.0, 4.0);
    l.choose("lfo1.shape", "sh")
        .set("lfo1.rate", 0.6)
        .choose("lfo2.shape", "smooth_random")
        .set("lfo2.rate", 0.2)
        .set("layer.send_rev", 0.7)
        .set("layer.level", 1.2);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("lfo2", "f1.gender", 0.5);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- microtonal / layered / misc

fn microtonal_pad() -> Preset {
    let mut p = base(
        "Quarter-Tone Pad",
        "Microtonal",
        "24-EDO tuning loaded through Scala data: every key is a quarter tone. Eerie and unstable.",
    );
    hall(&mut p, 7.0, 0.7, 0.45);
    p.set("master.gain", 0.241);
    let mut scl = String::from("! 24edo.scl\n24 tone equal temperament\n24\n");
    for i in 1..=24 {
        if i == 24 {
            scl.push_str("2/1\n");
        } else {
            scl.push_str(&format!("{:.5}\n", 50.0 * i as f32));
        }
    }
    p.scl = Some(scl);
    p.kbm = Some("! 24 notes per octave\n0\n0\n127\n60\n69\n440.0\n24\n".to_string());
    let l = p.add_layer("Quarter");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 8.0)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 2200.0)
        .set("f1.res", 0.2)
        .set("a.level2", 0.5)
        .set("a.wave2", 2.0);
    pad_env(l, 1.5, 1.0, 0.9, 3.0);
    l.set("layer.send_rev", 0.4).set("layer.send_cho", 0.3);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn trailer_dynamics() -> Preset {
    let mut p = base("Trailer Dynamics", "Hybrid", "Three layers crossfaded by CC1: soft sub-pad (pp), strings (mf), brass-and-granular power (ff).");
    hall(&mut p, 7.0, 0.7, 0.5);
    p.set("comp.threshold", -18.0)
        .set("comp.ratio", 2.5)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.495)
        .set("width.bass_mono", 100.0);
    let a = p.add_layer("Soft Pad");
    a.set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("a.wave1", 2.0)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 700.0)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.0)
        .set("layer.dyn_hi", 0.35)
        .set("layer.dyn_fade", 0.2);
    pad_env(a, 2.0, 1.0, 1.0, 3.0);
    a.set("layer.send_rev", 0.5);
    let b = p.add_layer("Strings");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 18.0)
        .choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1800.0)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.25)
        .set("layer.dyn_hi", 0.75)
        .set("layer.dyn_fade", 0.2);
    pad_env(b, 0.9, 1.0, 0.9, 2.5);
    b.set("layer.send_rev", 0.4).set("layer.send_cho", 0.3);
    let c = p.add_layer("Power");
    c.set("osc.uni", 8.0)
        .set("osc.detune", 30.0)
        .set("a.sub", 0.5)
        .choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 3500.0)
        .set("f1.drive", 0.4)
        .set("f1.res", 0.2)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.65)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.2);
    pad_env(c, 0.25, 1.0, 0.9, 2.5);
    c.set("layer.send_rev", 0.4).set("layer.level", 0.7);
    macros(&mut p);
    p
}

fn fm_brass_hit() -> Preset {
    let mut p = base(
        "FM Brass Hit",
        "Hybrid",
        "Punchy FM stab with pitch-envelope bite; sforzando brass for action cues.",
    );
    hall(&mut p, 3.0, 0.4, 0.5);
    p.set("comp.threshold", -14.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.350);
    let l = p.add_layer("Brass");
    l.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio1", 1.0)
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.0)
        .set("fm.level2", 0.8)
        .set("fm.level3", 0.5)
        .set("fm.fb", 0.3)
        .set("fm.dec2", 0.8)
        .set("fm.sus2", 0.3)
        .set("fm.dec3", 0.5)
        .set("fm.sus3", 0.2);
    pad_env(l, 0.03, 0.4, 0.6, 0.35);
    l.set("layer.send_rev", 0.25);
    l.modulate("velocity", "fm.level2", 0.35);
    macros(&mut p);
    p
}

fn shimmer_freeze() -> Preset {
    let mut p = base(
        "Shimmer Freeze",
        "Texture",
        "Short notes pushed into a frozen shimmer reverb. Turn Space up to bloom it.",
    );
    hall(&mut p, 20.0, 1.0, 0.3);
    p.set("rev.shimmer", 0.5)
        .set("rev.mod_depth", 0.6)
        .choose("rev.freeze", "on")
        .set("master.gain", 1.466);
    let l = p.add_layer("Seed");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "glass")
        .set("wt.pos", 0.5)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 5000.0)
        .set("layer.send_rev", 0.9)
        .set("layer.level", 0.7);
    pad_env(l, 0.05, 1.0, 0.8, 2.0);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 1 (Iter 10)

fn angels_choir() -> Preset {
    let mut p = base(
        "Angels Choir",
        "Choir",
        "Bright ethereal formant choir over a wavetable halo; vowels drift, CC1 opens the vowels.",
    );
    hall(&mut p, 12.0, 0.85, 0.35);
    p.set("rev.shimmer", 0.25).set("master.gain", 0.340);
    let l = p.add_layer("Formant Saws");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 8.0)
        .set("a.level2", 0.4)
        .set("a.semi2", 12.0)
        .set("a.wave2", 1.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.6)
        .set("f1.gender", 0.3)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 5000.0);
    pad_env(l, 2.5, 1.0, 0.9, 4.0);
    l.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.25);
    let w = p.add_layer("Wavetable Halo");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "choir")
        .set("wt.pos", 0.65)
        .set("osc.uni", 2.0)
        .set("layer.level", 0.5);
    pad_env(w, 3.0, 1.0, 0.9, 5.0);
    w.set("layer.send_rev", 0.7).set("lfo2.rate", 0.06);
    w.modulate("lfo2", "wt.pos", 0.2);
    macros(&mut p);
    p
}

fn dark_liturgy() -> Preset {
    let mut p = base(
        "Dark Liturgy",
        "Choir",
        "Low chanting formant choir doubled an octave down on sine sub; for sacred dread.",
    );
    hall(&mut p, 9.0, 0.7, 0.6);
    p.set("master.gain", 0.220);
    let l = p.add_layer("Chant");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 6.0)
        .set("a.level2", 0.7)
        .set("a.semi2", 12.0)
        .set("a.wave2", 1.0)
        .set("layer.drift", 0.15);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.8)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 2500.0);
    pad_env(l, 3.5, 1.0, 0.95, 5.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.07)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Sub Chant");
    s.set("a.wave1", 3.0)
        .set("a.sub", 0.6)
        .set("layer.level", 0.7)
        .set("layer.transpose", -12.0);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 300.0);
    pad_env(s, 3.5, 1.0, 0.95, 5.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn reese_pressure() -> Preset {
    let mut p = base(
        "Reese Pressure",
        "Bass",
        "Detuned saw+square rolling bass with driven ladder and sub weight; slow filter LFO.",
    );
    hall(&mut p, 2.5, 0.25, 0.6);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.6)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.551);
    let l = p.add_layer("Reese");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.35)
        .set("a.sub", 0.8);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.45)
        .set("f1.drive", 0.55)
        .set("f1.env", 2.0)
        .set("f1.vel", 0.8);
    pad_env(l, 0.01, 0.8, 0.85, 1.2);
    l.set("e2.a", 0.01)
        .set("e2.d", 0.6)
        .set("e2.s", 0.4)
        .set("lfo1.rate", 0.13)
        .set("layer.send_rev", 0.12);
    l.modulate("env2", "osc.detune", 0.15)
        .modulate("modwheel", "f1.cutoff", 0.3)
        .modulate("lfo1", "f1.cutoff", 0.05);
    macros(&mut p);
    p
}

fn sub_pulse() -> Preset {
    let mut p = base(
        "Sub Pulse",
        "Bass",
        "Four-on-the-floor sub thump from the pulse sequencer; trailer heartbeat weight.",
    );
    hall(&mut p, 2.0, 0.2, 0.7);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 8.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 100.0)
        .set("width.bass_mono", 300.0)
        .set("master.gain", 0.600);
    for (i, v) in [1.0, 0.0, 0.7, 0.0, 0.85, 0.0, 0.7, 0.6].iter().enumerate() {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].on = *v > 0.0;
    }
    let l = p.add_layer("Sub Thump");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.4)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 180.0);
    pad_env(l, 0.002, 0.3, 0.0, 0.25);
    l.set("layer.send_rev", 0.1);
    macros(&mut p);
    p
}

fn cluster_tension() -> Preset {
    let mut p = base(
        "Cluster Tension",
        "Tension",
        "Three layers a semitone apart (root, +1, -1) beating slowly; unbearable held dissonance.",
    );
    hall(&mut p, 10.0, 0.75, 0.5);
    p.set("master.gain", 0.270);
    let l = p.add_layer("Root Grit");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "grit")
        .set("wt.pos", 0.4)
        .set("osc.uni", 4.0)
        .set("osc.detune", 25.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 800.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.3)
        .set("f1.env", 1.0);
    pad_env(l, 4.0, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.5).set("layer.drift", 0.3);
    let u = p.add_layer("Semitone Up");
    u.set("a.wave1", 1.0)
        .set("a.pw", 0.3)
        .set("osc.uni", 3.0)
        .set("osc.detune", 15.0)
        .set("layer.transpose", 1.0)
        .set("layer.level", 0.6);
    u.choose("f1.type", "svf_lp").set("f1.cutoff", 900.0);
    pad_env(u, 4.5, 1.0, 1.0, 5.0);
    u.set("layer.send_rev", 0.5);
    let d = p.add_layer("Semitone Down Air");
    d.set("a.wave1", 3.0)
        .set("a.noise", 0.3)
        .choose("a.noise_type", "pink")
        .set("layer.transpose", -1.0)
        .set("layer.level", 0.55);
    d.choose("f1.type", "svf_lp").set("f1.cutoff", 600.0);
    pad_env(d, 5.0, 1.0, 1.0, 5.0);
    d.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn trailer_hit_stack() -> Preset {
    let mut p = base(
        "Trailer Hit Stack",
        "Impact",
        "Impact + boom + sub-drop generators fired together; the full trailer punctuation hit.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("comp.threshold", -18.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.500);
    let mk =
        |p: &mut Preset, name: &str, kind: &str, len: f32, tone: f32, level: f32, span: f32| {
            let l = p.add_layer(name);
            l.choose("osc.mode", "cinematic")
                .choose("cine.kind", kind)
                .set("cine.len", len)
                .set("cine.tone", tone)
                .set("cine.span", span)
                .set("layer.level", level);
            pad_env(l, 0.01, 1.0, 1.0, 2.0);
            l.set("layer.send_rev", 0.35);
        };
    mk(&mut p, "Impact", "impact", 3.0, 0.7, 0.8, 48.0);
    mk(&mut p, "Boom", "boom", 5.0, 0.4, 0.7, 48.0);
    mk(&mut p, "Sub Drop", "subdrop", 3.0, 0.5, 0.8, 36.0);
    macros(&mut p);
    p
}

fn ocean_impact() -> Preset {
    let mut p = base(
        "Ocean Impact",
        "Impact",
        "Reverse swell into a whoosh and a deep boom; a wave gathering before it breaks.",
    );
    hall(&mut p, 8.0, 0.8, 0.35);
    p.set("rev.shimmer", 0.15)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.500);
    let mk = |p: &mut Preset, name: &str, kind: &str, len: f32, tone: f32, level: f32| {
        let l = p.add_layer(name);
        l.choose("osc.mode", "cinematic")
            .choose("cine.kind", kind)
            .set("cine.len", len)
            .set("cine.tone", tone)
            .set("layer.level", level);
        pad_env(l, 0.01, 1.0, 1.0, 3.0);
        l.set("layer.send_rev", 0.5);
    };
    mk(&mut p, "Reverse Swell", "reverse", 4.0, 0.5, 0.7);
    mk(&mut p, "Whoosh", "whoosh", 3.0, 0.6, 0.6);
    mk(&mut p, "Deep Boom", "boom", 6.0, 0.3, 0.8);
    macros(&mut p);
    p
}

fn bowed_strings() -> Preset {
    let mut p = base(
        "Bowed Strings",
        "Strings",
        "Waveguide bowed-string ensemble with vibrato fade-in; play in string registers.",
    );
    hall(&mut p, 5.0, 0.55, 0.5);
    p.set("master.gain", 0.550);
    let l = p.add_layer("Bowed Ensemble");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.5)
        .set("phy.pos", 0.15)
        .set("phy.bright", 0.45)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.drift", 0.2)
        .set("layer.level", 1.0);
    pad_env(l, 1.2, 1.0, 0.95, 2.5);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 4.8)
        .set("lfo1.fade", 1.5);
    l.modulate("lfo1", "osc.pitch", 0.007)
        .modulate("modwheel", "phy.bright", 0.3)
        .modulate("expression", "phy.speed", 0.25);
    macros(&mut p);
    p
}

fn midnight_ostinato() -> Preset {
    let mut p = base(
        "Midnight Ostinato",
        "Arp",
        "Pulse-sequencer wavetable ostinato with accent pattern and dotted delay; night-drive tension.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 112.0)
        .set("master.gain", 1.600);
    for (i, v) in [1.0, 0.5, 0.65, 0.5, 0.9, 0.5, 0.65, 0.75]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.4)
        .set("dly.return", 0.35);
    let l = p.add_layer("Ostinato");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "digital")
        .set("wt.pos", 0.3)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 1200.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.25)
        .set("f1.env", 2.0)
        .set("f1.vel", 0.8);
    pad_env(l, 0.005, 0.18, 0.0, 0.18);
    l.set("lfo1.rate", 0.1)
        .set("layer.send_rev", 0.3)
        .set("layer.send_dly", 0.3);
    l.modulate("lfo1", "wt.pos", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn temple_bells() -> Preset {
    let mut p = base(
        "Temple Bells",
        "Bell",
        "Struck modal bowls with full 16-mode spectrum and long bloom; play low and sparse.",
    );
    hall(&mut p, 14.0, 0.9, 0.3);
    p.set("master.gain", 0.750);
    let l = p.add_layer("Temple Bowl");
    l.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 16.0)
        .set("md.strike", 0.9)
        .set("md.bow", 0.15)
        .set("phy.decay", 18.0);
    pad_env(l, 0.005, 3.0, 0.2, 6.0);
    l.set("layer.send_rev", 0.7);
    l.modulate("velocity", "md.strike", 0.3);
    macros(&mut p);
    p
}

fn rain_glass() -> Preset {
    let mut p = base(
        "Rain Glass",
        "Texture",
        "Pitched-down noise grains like rain on glass, wide and shimmering; a transition texture.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.500);
    let l = p.add_layer("Rain Grains");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 90.0)
        .set("gr.density", 70.0)
        .set("gr.pos_jit", 0.4)
        .set("gr.pitch_jit", 0.2)
        .set("gr.pitch", -5.0)
        .set("gr.reverse", 0.2)
        .set("gr.spread", 0.9)
        .set("layer.level", 1.0);
    pad_env(l, 2.5, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.6).set("lfo1.rate", 0.06);
    l.modulate("lfo1", "gr.pos", 0.35)
        .modulate("modwheel", "gr.density", 0.3);
    macros(&mut p);
    p
}

fn winter_drone() -> Preset {
    let mut p = base(
        "Winter Drone",
        "Drone",
        "Cold additive glass partials over a sine sub fundamental; slow ripple like ice settling.",
    );
    hall(&mut p, 16.0, 0.9, 0.25);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Ice Partials");
    l.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 32.0)
        .set("add.tilt", 0.8)
        .set("add.ripple", 0.8)
        .set("add.ripple_rate", 0.12)
        .set("add.stretch", 0.0004)
        .set("osc.uni", 2.0)
        .set("osc.detune", 7.0)
        .set("layer.level", 0.8);
    pad_env(l, 4.0, 2.0, 0.9, 7.0);
    l.set("layer.send_rev", 0.65)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.08);
    l.modulate("lfo1", "add.ripple", 0.3);
    let s = p.add_layer("Sub Ice");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(s, 4.0, 2.0, 0.9, 7.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 2 (Iter 17)

fn minor_braam_stack() -> Preset {
    let mut p = base(
        "Minor Braam Stack",
        "Braam",
        "Eight detuned saws + sub octave FM brass an octave down + braam generator; the full-stack trailer braam.",
    );
    hall(&mut p, 5.0, 0.6, 0.5);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.75)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 4.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.600);
    let l = p.add_layer("Saw Stack");
    l.set("osc.uni", 8.0)
        .set("osc.detune", 35.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 260.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.7)
        .set("f1.env", 5.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.04, 2.5, 0.6, 2.5);
    l.set("e2.a", 0.03)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.3)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let f = p.add_layer("Sub FM Brass");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.0)
        .set("fm.level2", 0.7)
        .set("fm.level3", 0.5)
        .set("fm.fb", 0.3)
        .set("fm.dec2", 2.5)
        .set("fm.sus2", 0.5)
        .set("fm.dec3", 1.5)
        .set("fm.sus3", 0.35)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(f, 0.1, 1.0, 0.85, 1.5);
    f.set("layer.send_rev", 0.4);
    f.modulate("velocity", "fm.level2", 0.3);
    let b = p.add_layer("Braam Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.7)
        .set("cine.drive", 0.6)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn growl_bass() -> Preset {
    let mut p = base(
        "Growl Bass",
        "Bass",
        "PWM square/saw growl with LFO-driven pulse width and filter-slam envelope; CC1 snarls harder.",
    );
    hall(&mut p, 2.0, 0.2, 0.65);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.45)
        .set("sat.mix", 0.7)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Growl");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.9)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.3)
        .set("a.sub", 0.7);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.55)
        .set("f1.drive", 0.6)
        .set("f1.env", 3.0)
        .set("f1.vel", 0.9);
    pad_env(l, 0.008, 0.5, 0.9, 1.0);
    l.set("e2.a", 0.01)
        .set("e2.d", 0.4)
        .set("e2.s", 0.5)
        .set("lfo1.rate", 0.8)
        .set("layer.send_rev", 0.12);
    l.modulate("lfo1", "a.pw", 0.25)
        .modulate("env2", "f1.cutoff", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn iron_impact() -> Preset {
    let mut p = base(
        "Iron Impact",
        "Impact",
        "Struck modal gong + cinematic impact + metal noise burst; a foundry door slamming shut.",
    );
    hall(&mut p, 4.0, 0.55, 0.45);
    p.set("comp.threshold", -18.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.450);
    let g = p.add_layer("Gong");
    g.choose("osc.mode", "modal")
        .choose("md.set", "gong")
        .set("md.modes", 12.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 14.0)
        .set("layer.level", 0.9);
    pad_env(g, 0.002, 2.5, 0.15, 5.0);
    g.set("layer.send_rev", 0.5);
    let c = p.add_layer("Impact Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.8)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.8);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.35);
    let n = p.add_layer("Metal Burst");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.8)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.4);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 5000.0)
        .set("f1.res", 0.7);
    pad_env(n, 0.001, 0.3, 0.0, 0.4);
    n.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn darker_riser() -> Preset {
    let mut p = base(
        "Darker Riser",
        "Riser",
        "Cinematic riser under a slowly swelling additive saw spectrum; eight bars of dread.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("width.bass_mono", 80.0).set("master.gain", 1.200);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 8.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.8)
        .set("cine.span", 60.0)
        .set("cine.drive", 0.4)
        .set("layer.level", 0.75);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let a = p.add_layer("Swelling Partials");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "saw")
        .set("add.partials", 40.0)
        .set("add.tilt", 0.4)
        .set("osc.uni", 2.0)
        .set("osc.detune", 9.0)
        .set("layer.level", 0.6);
    a.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.3);
    pad_env(a, 6.0, 1.0, 0.9, 3.0);
    a.set("layer.send_rev", 0.5)
        .set("layer.send_cho", 0.2)
        .set("lfo1.rate", 0.15);
    a.modulate("lfo1", "f1.cutoff", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn subharmonic_drone() -> Preset {
    let mut p = base(
        "Subharmonic Drone",
        "Drone",
        "Sine fundamental beating against its fifth and a brown-noise floor; felt more than heard.",
    );
    hall(&mut p, 9.0, 0.6, 0.55);
    p.set("width.bass_mono", 200.0).set("master.gain", 0.280);
    let l = p.add_layer("Root");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.5)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.9);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 400.0);
    pad_env(l, 3.0, 1.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.3).set("layer.drift", 0.3);
    let f = p.add_layer("Fifth");
    f.set("a.wave1", 3.0)
        .set("layer.transpose", 7.0)
        .set("layer.level", 0.35);
    f.choose("f1.type", "svf_lp").set("f1.cutoff", 500.0);
    pad_env(f, 3.5, 1.0, 1.0, 6.0);
    f.set("layer.send_rev", 0.3);
    let n = p.add_layer("Floor");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.3)
        .set("a.noise", 0.25)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.7);
    n.choose("f1.type", "svf_lp").set("f1.cutoff", 200.0);
    pad_env(n, 4.0, 1.0, 1.0, 6.0);
    n.set("layer.send_rev", 0.2).set("lfo1.rate", 0.05);
    n.modulate("lfo1", "f1.cutoff", 0.2);
    macros(&mut p);
    p
}

fn clockwork_ostinato() -> Preset {
    let mut p = base(
        "Clockwork Ostinato",
        "Arp",
        "Sixteen-step pulse sequencer, square PW wobbling like clockwork escapement; relentless machine.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 8.0)
        .set("arp.gate", 0.4)
        .set("arp.swing", 0.08)
        .set("arp.steps", 16.0)
        .set("master.bpm", 138.0)
        .set("master.gain", 0.550);
    for (i, v) in [
        1.0, 0.4, 0.6, 0.4, 0.85, 0.4, 0.6, 0.45, 1.0, 0.4, 0.6, 0.4, 0.9, 0.5, 0.65, 0.5,
    ]
    .iter()
    .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.35)
        .set("dly.return", 0.3);
    let l = p.add_layer("Clockwork");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.35)
        .set("a.level2", 0.5)
        .set("a.semi2", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 6.0);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1800.0)
        .set("f1.res", 0.25)
        .set("f1.env", 1.5)
        .set("f1.vel", 1.0);
    pad_env(l, 0.003, 0.15, 0.0, 0.15);
    l.set("e2.a", 0.003)
        .set("e2.d", 0.15)
        .set("e2.s", 0.0)
        .set("lfo1.rate", 0.9)
        .set("layer.send_rev", 0.25)
        .set("layer.send_dly", 0.35);
    l.modulate("lfo1", "a.pw", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn war_drums() -> Preset {
    let mut p = base(
        "War Drums",
        "Percussion",
        "Modal tube drum + low string boom + cinematic boom; battlefield percussion for low notes.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.450);
    let d = p.add_layer("Tube Drum");
    d.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 8.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.9);
    pad_env(d, 0.002, 1.2, 0.1, 2.0);
    d.set("layer.send_rev", 0.35);
    let s = p.add_layer("String Boom");
    s.choose("osc.mode", "string")
        .set("phy.decay", 2.0)
        .set("phy.damp", 0.6)
        .set("phy.bright", 0.3)
        .set("phy.pos", 0.3)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(s, 0.001, 1.0, 1.0, 1.0);
    s.set("layer.send_rev", 0.3);
    let b = p.add_layer("Boom Gen");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.35)
        .set("layer.level", 0.6);
    pad_env(b, 0.01, 1.0, 1.0, 2.0);
    b.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn reverse_bells() -> Preset {
    let mut p = base(
        "Reverse Bells",
        "Texture",
        "Bell-source grains played 85% in reverse and pitched up an octave; bells remembering themselves.",
    );
    hall(&mut p, 12.0, 0.9, 0.3);
    p.set("rev.shimmer", 0.25).set("master.gain", 0.480);
    let l = p.add_layer("Reversed Bells");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "bell")
        .set("gr.size", 320.0)
        .set("gr.density", 22.0)
        .set("gr.pos_jit", 0.15)
        .set("gr.pitch", 12.0)
        .set("gr.reverse", 0.85)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.02)
        .set("layer.level", 1.1);
    pad_env(l, 2.5, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.65).set("lfo1.rate", 0.06);
    l.modulate("lfo1", "gr.pos", 0.3);
    macros(&mut p);
    p
}

fn alarm_cluster() -> Preset {
    let mut p = base(
        "Alarm Cluster",
        "Tension",
        "Pulsed minor-second cluster over a sub thump; an alarm that will not stop ringing.",
    );
    hall(&mut p, 4.0, 0.4, 0.6);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 4.0)
        .set("arp.gate", 0.8)
        .set("arp.steps", 4.0)
        .set("master.bpm", 96.0)
        .set("width.bass_mono", 200.0)
        .set("master.gain", 0.320);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Cluster");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 18.0)
        .set("a.wave1", 0.0)
        .set("a.level2", 0.9)
        .set("a.wave2", 1.0)
        .set("a.semi2", 1.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.4)
        .set("f1.env", 2.0);
    pad_env(l, 0.01, 0.12, 0.0, 0.15); // decay+release fit inside the 0.234 s step (Iter 21 CPU fix)
    l.set("e2.a", 0.01)
        .set("e2.d", 0.25)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.3);
    l.modulate("modwheel", "f1.cutoff", 0.35);
    let s = p.add_layer("Sub Alarm");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.7);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 250.0);
    pad_env(s, 0.01, 0.12, 0.0, 0.15);
    macros(&mut p);
    p
}

fn orchestral_hit() -> Preset {
    let mut p = base(
        "Orchestral Hit",
        "Hybrid",
        "Full tutti stab: saw brass stack + FM brass + struck gong + impact generator in one hit.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.25)
        .set("sat.mix", 0.6)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.420);
    let b = p.add_layer("Brass Stack");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 12.0)
        .set("a.sub", 0.4);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.35)
        .set("f1.env", 3.0)
        .set("f1.vel", 0.8);
    pad_env(b, 0.015, 0.8, 0.75, 1.2);
    b.set("layer.send_rev", 0.35);
    let f = p.add_layer("FM Hit");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.0)
        .set("fm.level2", 0.8)
        .set("fm.level3", 0.5)
        .set("fm.fb", 0.3)
        .set("fm.dec2", 0.8)
        .set("fm.sus2", 0.3)
        .set("fm.dec3", 0.5)
        .set("fm.sus3", 0.2)
        .set("layer.level", 0.6);
    pad_env(f, 0.01, 0.5, 0.7, 0.8);
    f.set("layer.send_rev", 0.35);
    let g = p.add_layer("Gong");
    g.choose("osc.mode", "modal")
        .choose("md.set", "gong")
        .set("md.modes", 10.0)
        .set("md.strike", 0.8)
        .set("phy.decay", 10.0)
        .set("layer.level", 0.5);
    pad_env(g, 0.002, 1.5, 0.2, 3.0);
    g.set("layer.send_rev", 0.45);
    let c = p.add_layer("Impact Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.6)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn col_legno() -> Preset {
    let mut p = base(
        "Col Legno",
        "Strings",
        "Bright Karplus pluck near the bridge (pos 0.42) with a short stick-tick transient layer.",
    );
    hall(&mut p, 2.5, 0.35, 0.6);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Legno Pluck");
    l.choose("osc.mode", "string")
        .set("phy.decay", 0.8)
        .set("phy.damp", 0.35)
        .set("phy.bright", 0.85)
        .set("phy.pos", 0.42)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.2);
    l.set("layer.send_rev", 0.25).set("layer.vel_sens", 0.8);
    l.modulate("velocity", "phy.bright", 0.3);
    let t = p.add_layer("Stick Tick");
    t.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.35)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.35);
    t.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3500.0)
        .set("f1.res", 0.6);
    pad_env(t, 0.001, 0.08, 0.0, 0.12);
    t.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

fn wind_chimes() -> Preset {
    let mut p = base(
        "Wind Chimes",
        "Bell",
        "Dense small bell grains with wide random pitch offsets, pitched up an octave; hanging metal in air.",
    );
    hall(&mut p, 12.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.35).set("master.gain", 2.200);
    let l = p.add_layer("Chimes");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "bell")
        .set("gr.size", 45.0)
        .set("gr.density", 90.0)
        .set("gr.pos_jit", 0.8)
        .set("gr.pitch_jit", 6.0)
        .set("gr.pitch", 12.0)
        .set("gr.reverse", 0.1)
        .set("gr.spread", 1.0)
        .set("gr.scan", 0.1)
        .set("layer.level", 0.9);
    pad_env(l, 1.5, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.7);
    l.modulate("modwheel", "gr.density", 0.3);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 3 (Iter 22)

fn edo19_pad() -> Preset {
    let mut p = base(
        "19-EDO Pad",
        "Microtonal",
        "19-tone equal temperament via Scala data: neutral thirds, haunted harmonics, never quite in tune.",
    );
    hall(&mut p, 8.0, 0.75, 0.4);
    p.set("master.gain", 0.400);
    let mut scl = String::from("! 19edo.scl\n19 tone equal temperament\n19\n");
    for i in 1..=19 {
        if i == 19 {
            scl.push_str("2/1\n");
        } else {
            scl.push_str(&format!("{:.5}\n", 1200.0 * i as f32 / 19.0));
        }
    }
    p.scl = Some(scl);
    p.kbm = Some("! 19 notes per octave\n0\n0\n127\n60\n69\n440.0\n19\n".to_string());
    let l = p.add_layer("19-EDO Strings");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 2.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.18)
        .set("f1.env", 0.8);
    pad_env(l, 2.0, 1.0, 0.9, 4.0);
    l.set("layer.send_rev", 0.5)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.11);
    l.modulate("lfo1", "f1.cutoff", 0.05)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn void_choir_drone() -> Preset {
    let mut p = base(
        "Void Choir Drone",
        "Dark Ambient",
        "Sub formant chant under brown-noise void; barely-there horror ambience.",
    );
    hall(&mut p, 14.0, 0.8, 0.6);
    p.set("master.gain", 0.650);
    let l = p.add_layer("Void Chant");
    l.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("a.sub", 0.7)
        .set("a.noise", 0.2)
        .choose("a.noise_type", "brown")
        .set("layer.transpose", -12.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.2)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 1800.0);
    pad_env(l, 5.0, 1.0, 1.0, 7.0);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.04)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.4);
    macros(&mut p);
    p
}

fn sunken_bells() -> Preset {
    let mut p = base(
        "Sunken Bells",
        "Dark Ambient",
        "Bell grains pitched down two octaves under deep water filtering; drowned cathedral.",
    );
    hall(&mut p, 13.0, 0.85, 0.55);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Sunken Grains");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "bell")
        .set("gr.size", 480.0)
        .set("gr.density", 14.0)
        .set("gr.pos_jit", 0.2)
        .set("gr.pitch", -24.0)
        .set("gr.reverse", 0.3)
        .set("gr.spread", 0.6)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 900.0);
    pad_env(l, 3.5, 1.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.65).set("lfo1.rate", 0.05);
    l.modulate("lfo1", "gr.pos", 0.35)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn hybrid_trailer_pulse() -> Preset {
    let mut p = base(
        "Hybrid Trailer Pulse",
        "Hybrid",
        "Pulsed sub + braam stab layer on CC1: quiet ticking that blooms into a hit stack at ff.",
    );
    hall(&mut p, 4.0, 0.55, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 120.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.4, 0.7, 0.4, 0.9, 0.4, 0.7, 0.5].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Pulse Sub");
    s.set("a.wave1", 3.0).set("a.sub", 0.5);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 200.0);
    pad_env(s, 0.002, 0.15, 0.0, 0.2);
    s.set("layer.send_rev", 0.15);
    let b = p.add_layer("Braam Bloom");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 25.0)
        .set("a.sub", 0.5)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.45)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.45)
        .set("f1.env", 3.0);
    pad_env(b, 0.08, 1.5, 0.8, 2.0);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn northern_pad() -> Preset {
    let mut p = base(
        "Northern Pad",
        "Pad",
        "FM glass pad with slowly drifting ratios over a sine fundamental; cold aurora shimmer, still air.",
    );
    hall(&mut p, 11.0, 0.85, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.320);
    let f = p.add_layer("FM Glass");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "dual-stack")
        .set("fm.ratio1", 1.0)
        .set("fm.ratio2", 2.0)
        .set("fm.ratio3", 3.01)
        .set("fm.ratio4", 5.4)
        .set("fm.level2", 0.35)
        .set("fm.level3", 0.15)
        .set("fm.level4", 0.1)
        .set("fm.dec2", 6.0)
        .set("fm.sus2", 0.8)
        .set("fm.dec3", 6.0)
        .set("fm.sus3", 0.6)
        .set("osc.uni", 2.0)
        .set("osc.detune", 6.0);
    pad_env(f, 3.5, 1.5, 0.9, 5.0);
    f.set("layer.send_rev", 0.65)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.07);
    f.modulate("lfo1", "fm.level2", 0.15)
        .modulate("lfo1", "fm.ratio3", 0.02);
    let s = p.add_layer("Fundamental");
    s.set("a.wave1", 3.0).set("layer.level", 0.5);
    pad_env(s, 3.5, 1.5, 0.9, 5.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn tremolo_strings() -> Preset {
    let mut p = base(
        "Tremolo Strings",
        "Strings",
        "Bowed strings with fast tremolo trembling for urgent ostinato writing; play in string registers.",
    );
    hall(&mut p, 4.5, 0.5, 0.5);
    p.set("master.gain", 0.750);
    let l = p.add_layer("Tremolo Bowed");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.55)
        .set("phy.speed", 0.6)
        .set("phy.pos", 0.18)
        .set("phy.bright", 0.55)
        .set("osc.uni", 3.0)
        .set("osc.detune", 7.0)
        .set("trem.rate", 9.0)
        .set("trem.depth", 0.55)
        .set("layer.level", 1.0);
    pad_env(l, 0.4, 0.5, 0.95, 1.5);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 4.9)
        .set("lfo1.fade", 1.0);
    l.modulate("lfo1", "osc.pitch", 0.004)
        .modulate("modwheel", "phy.bright", 0.3)
        .modulate("expression", "phy.speed", 0.25);
    macros(&mut p);
    p
}

fn taiko_roll() -> Preset {
    let mut p = base(
        "Taiko Roll",
        "Percussion",
        "Pulse-sequencer modal tube drum roll with crescendo accents; thunder approaching.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.25)
        .set("arp.steps", 8.0)
        .set("master.bpm", 90.0)
        .set("width.bass_mono", 150.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.500);
    for (i, v) in [0.5, 0.55, 0.65, 0.7, 0.8, 0.85, 0.95, 1.0]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let d = p.add_layer("Roll Drum");
    d.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 6.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 3.0)
        .set("layer.level", 1.0);
    pad_env(d, 0.002, 0.8, 0.1, 1.2);
    d.set("layer.send_rev", 0.35);
    d.modulate("velocity", "md.strike", 0.2);
    macros(&mut p);
    p
}

fn shepard_riser() -> Preset {
    let mut p = base(
        "Shepard Riser",
        "Riser",
        "Two additive spectra an octave apart swelling in turn over a cinematic riser; endless climb illusion.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("width.bass_mono", 90.0).set("master.gain", 0.850);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 8.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.6)
        .set("cine.span", 48.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let mk = |p: &mut Preset, name: &str, transpose: f32, attack: f32, level: f32| {
        let a = p.add_layer(name);
        a.choose("osc.mode", "additive")
            .choose("add.spectrum", "saw")
            .set("add.partials", 36.0)
            .set("add.tilt", 0.5)
            .set("layer.transpose", transpose)
            .set("layer.level", level);
        a.choose("f1.type", "svf_lp").set("f1.cutoff", 2400.0);
        pad_env(a, attack, 1.0, 0.9, 3.0);
        a.set("layer.send_rev", 0.5);
    };
    mk(&mut p, "Low Spectrum", 0.0, 7.0, 0.55);
    mk(&mut p, "High Spectrum", 12.0, 5.0, 0.45);
    macros(&mut p);
    p
}

fn foghorn_bass() -> Preset {
    let mut p = base(
        "Foghorn Bass",
        "Bass",
        "Detuned saw foghorn with slow filter breathing and sub anchor; harbor dread in the low register.",
    );
    hall(&mut p, 5.0, 0.4, 0.55);
    p.set("width.bass_mono", 120.0).set("master.gain", 0.480);
    let l = p.add_layer("Foghorn");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 14.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.42)
        .set("a.sub", 0.85);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 320.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.35);
    pad_env(l, 0.6, 0.8, 0.95, 2.0);
    l.set("lfo1.rate", 0.09).set("layer.send_rev", 0.3);
    l.modulate("lfo1", "f1.cutoff", 0.35)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn lyrical_horn_braam() -> Preset {
    let mut p = base(
        "Lyrical Horn Braam",
        "Braam",
        "Formant-filtered horn choir with gentle swell; the braam as melody, not weapon.",
    );
    hall(&mut p, 6.0, 0.6, 0.45);
    p.set("width.bass_mono", 100.0).set("master.gain", 0.440);
    let l = p.add_layer("Horn Choir");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 7.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.35);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.6)
        .set("f1.gender", -0.2)
        .set("f1.res", 0.45)
        .set("f1.cutoff", 3200.0);
    pad_env(l, 0.8, 0.8, 0.95, 2.5);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.13)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.25)
        .modulate("expression", "f1.cutoff", 0.2);
    macros(&mut p);
    p
}

fn carillon() -> Preset {
    let mut p = base(
        "Carillon",
        "Bell",
        "Full-circle tower bells: struck modal bronze under an FM bell crown, for wide outdoor space.",
    );
    hall(&mut p, 9.0, 0.8, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Bronze Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 16.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.005, 2.0, 0.15, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("FM Crown");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 7.07)
        .set("fm.level2", 0.5)
        .set("fm.level4", 0.25)
        .set("fm.dec2", 3.0)
        .set("fm.sus2", 0.2)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.4);
    pad_env(f, 0.005, 1.5, 0.1, 3.0);
    f.set("layer.send_rev", 0.6);
    macros(&mut p);
    p
}

fn mri_machine() -> Preset {
    let mut p = base(
        "MRI Machine",
        "Tension",
        "Pulsed metallic modal strikes over blown-tube drone; clinical dread, scheduled panic.",
    );
    hall(&mut p, 3.5, 0.45, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 5.0)
        .set("arp.gate", 0.35)
        .set("arp.steps", 6.0)
        .set("master.bpm", 132.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.5, 0.85, 0.5, 1.0, 0.6].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let m = p.add_layer("Metal Strikes");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 6.0)
        .set("md.strike", 0.95)
        .set("md.stretch", 0.1)
        .set("phy.decay", 1.5)
        .set("layer.level", 0.8);
    pad_env(m, 0.002, 0.5, 0.05, 0.8);
    m.set("layer.send_rev", 0.3);
    let t = p.add_layer("Tube Drone");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.4)
        .set("phy.speed", 0.45)
        .set("phy.noise", 0.35)
        .set("phy.bright", 0.4)
        .set("layer.level", 0.5);
    pad_env(t, 1.0, 1.0, 1.0, 2.0);
    t.set("layer.send_rev", 0.4).set("lfo1.rate", 0.2);
    t.modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 4 (Iter 28)

fn siren_braam() -> Preset {
    let mut p = base(
        "Siren Braam",
        "Braam",
        "Braam stack with a sine siren sweeping ±6 semitones over the top; civil-defence dread.",
    );
    hall(&mut p, 5.0, 0.6, 0.5);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.7)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.440);
    let l = p.add_layer("Braam Stack");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.5);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.5)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.0, 0.7, 2.5);
    l.set("layer.send_rev", 0.35);
    let s = p.add_layer("Siren");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 24.0)
        .set("layer.level", 0.35)
        .set("lfo1.rate", 0.5)
        .set("lfo1.shape", 1.0);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 4000.0);
    pad_env(s, 0.3, 0.5, 0.85, 1.5);
    s.set("layer.send_rev", 0.5);
    s.modulate("lfo1", "osc.pitch", 0.125);
    macros(&mut p);
    p
}

fn cannon_impact() -> Preset {
    let mut p = base(
        "Cannon Impact",
        "Impact",
        "Cinematic impact + deep boom + struck plate; ordnance, not percussion.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("comp.threshold", -18.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.460);
    let c = p.add_layer("Impact Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.5)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.8)
        .set("layer.level", 0.85);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.35)
        .set("layer.level", 0.75);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    let g = p.add_layer("Plate");
    g.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 12.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 8.0)
        .set("layer.level", 0.55);
    pad_env(g, 0.002, 2.0, 0.1, 4.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn wobble_bass() -> Preset {
    let mut p = base(
        "Wobble Bass",
        "Bass",
        "Saw+sub bass with a slow square-LFO filter wobble; dubstep's heartbeat at scoring tempo.",
    );
    hall(&mut p, 2.0, 0.2, 0.65);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.65)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.750);
    let l = p.add_layer("Wobble");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.85);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.6)
        .set("f1.drive", 0.45)
        .set("f1.env", 1.5)
        .set("f1.vel", 0.8);
    pad_env(l, 0.01, 0.6, 0.9, 1.0);
    l.set("lfo1.rate", 2.0)
        .set("lfo1.shape", 1.0)
        .set("layer.send_rev", 0.12);
    l.modulate("lfo1", "f1.cutoff", 0.45)
        .modulate("modwheel", "f1.cutoff", 0.2);
    macros(&mut p);
    p
}

fn bowed_pad() -> Preset {
    let mut p = base(
        "Bowed Pad",
        "Pad",
        "Slow-attack bowed waveguide pad, dark and breathy; strings at the edge of audibility.",
    );
    hall(&mut p, 9.0, 0.75, 0.45);
    p.set("master.gain", 0.550);
    let l = p.add_layer("Bowed Pad");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.35)
        .set("phy.speed", 0.45)
        .set("phy.pos", 0.2)
        .set("phy.bright", 0.3)
        .set("osc.uni", 3.0)
        .set("osc.detune", 6.0)
        .set("layer.drift", 0.25)
        .set("layer.level", 1.0);
    pad_env(l, 3.0, 1.0, 0.95, 5.0);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.12)
        .set("lfo1.fade", 2.0);
    l.modulate("lfo1", "phy.pressure", 0.15)
        .modulate("modwheel", "phy.bright", 0.3)
        .modulate("expression", "phy.speed", 0.25);
    macros(&mut p);
    p
}

fn granular_drone() -> Preset {
    let mut p = base(
        "Granular Drone",
        "Drone",
        "Huge slow grains of the pad source pitched down an octave; a drone made of weather.",
    );
    hall(&mut p, 12.0, 0.85, 0.4);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Weather Grains");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "pad")
        .set("gr.size", 600.0)
        .set("gr.density", 8.0)
        .set("gr.pos_jit", 0.3)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.1)
        .set("gr.spread", 0.8)
        .set("gr.scan", 0.01)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 1200.0);
    pad_env(l, 3.0, 1.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.6).set("lfo1.rate", 0.04);
    l.modulate("lfo1", "gr.pos", 0.4)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn broken_arp() -> Preset {
    let mut p = base(
        "Broken Arp",
        "Arp",
        "Random-pattern arpeggio with probability-gated steps over two octaves; a signal falling apart.",
    );
    hall(&mut p, 4.0, 0.5, 0.5);
    p.choose("arp.mode_on", "arp")
        .choose("arp.pattern", "random")
        .set("arp.rate", 3.0)
        .set("arp.octaves", 2.0)
        .set("arp.gate", 0.45)
        .set("master.bpm", 104.0)
        .set("master.gain", 1.500);
    for (i, pr) in [1.0f32, 0.6, 1.0, 0.4, 0.9, 0.5, 1.0, 0.7]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].prob = *pr;
    }
    p.set("arp.steps", 8.0)
        .set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.42)
        .set("dly.return", 0.4);
    let l = p.add_layer("Broken Signal");
    l.choose("osc.mode", "wavetable")
        .choose("wt.table", "evolve")
        .set("wt.pos", 0.4)
        .set("osc.uni", 2.0)
        .set("osc.detune", 8.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 1500.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.2)
        .set("f1.env", 2.0);
    pad_env(l, 0.003, 0.2, 0.0, 0.18);
    l.set("lfo1.rate", 0.1)
        .set("layer.send_rev", 0.3)
        .set("layer.send_dly", 0.45);
    l.modulate("lfo1", "wt.pos", 0.3)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn hail_percussion() -> Preset {
    let mut p = base(
        "Hail Percussion",
        "Percussion",
        "Pulsed modal glass strikes with per-step transposes; ice hammering a metal roof.",
    );
    hall(&mut p, 4.0, 0.5, 0.4);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 126.0)
        .set("master.gain", 0.500);
    for (i, (v, t)) in [1.0f32, 0.6, 0.8, 0.5, 1.0, 0.7, 0.85, 0.55]
        .iter()
        .zip([0i8, 7, 12, 3, 12, 5, 10, 7].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let g = p.add_layer("Glass Strikes");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 8.0)
        .set("md.strike", 0.9)
        .set("md.stretch", 0.05)
        .set("phy.decay", 3.0)
        .set("layer.level", 0.85);
    pad_env(g, 0.002, 1.0, 0.1, 1.5);
    g.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn underwater_choir() -> Preset {
    let mut p = base(
        "Underwater Choir",
        "Texture",
        "Choir grains pitched down an octave through a dark lowpass; voices heard through depth.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Drowned Choir");
    l.choose("osc.mode", "granular")
        .choose("gr.source", "choir")
        .set("gr.size", 500.0)
        .set("gr.density", 16.0)
        .set("gr.pos_jit", 0.2)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.05)
        .set("gr.spread", 0.7)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 700.0);
    pad_env(l, 3.0, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.35)
        .set("lfo1.rate", 0.05);
    l.modulate("lfo1", "gr.pos", 0.35)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn harmonic_strings() -> Preset {
    let mut p = base(
        "Harmonic Strings",
        "Strings",
        "Bowed at the midpoint node: flautando harmonics, glassy and weightless; string registers.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("master.gain", 0.520);
    let l = p.add_layer("Harmonics");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.5)
        .set("phy.bright", 0.8)
        .set("phy.pressure", 0.3)
        .set("phy.speed", 0.4)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.level", 1.0);
    pad_env(l, 1.0, 0.8, 0.95, 3.0);
    l.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 4.6)
        .set("lfo1.fade", 1.5);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("aftertouch", "phy.bright", 0.3)
        .modulate("expression", "phy.speed", 0.25);
    macros(&mut p);
    p
}

fn geiger_tension() -> Preset {
    let mut p = base(
        "Geiger Tension",
        "Tension",
        "Fast probability-gated modal clicks over a blown drone; radiation you can hear.",
    );
    hall(&mut p, 3.0, 0.4, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.25)
        .set("arp.steps", 8.0)
        .set("master.bpm", 160.0)
        .set("master.gain", 0.950);
    for (i, pr) in [0.9f32, 0.4, 0.7, 0.35, 0.85, 0.45, 0.75, 0.5]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].prob = *pr;
        p.arp_steps[i].vel = 0.8 + 0.2 * (i as f32 / 7.0);
    }
    let m = p.add_layer("Clicks");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 4.0)
        .set("md.strike", 1.0)
        .set("md.stretch", 0.15)
        .set("phy.decay", 0.8)
        .set("layer.level", 0.7);
    pad_env(m, 0.001, 0.3, 0.0, 0.5);
    m.set("layer.send_rev", 0.25);
    let t = p.add_layer("Tube Bed");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.35)
        .set("phy.speed", 0.4)
        .set("phy.noise", 0.2)
        .set("layer.level", 0.45);
    pad_env(t, 0.8, 1.0, 1.0, 2.0);
    t.set("layer.send_rev", 0.35);
    t.modulate("modwheel", "phy.noise", 0.4);
    macros(&mut p);
    p
}

fn children_choir() -> Preset {
    let mut p = base(
        "Children Choir",
        "Choir",
        "High formant voices (gender-shifted up) with an octave-up wavetable halo; innocent until it isn't.",
    );
    hall(&mut p, 10.0, 0.8, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.460);
    let l = p.add_layer("Young Voices");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 9.0)
        .set("a.level2", 0.3)
        .set("a.semi2", 12.0)
        .set("a.wave2", 2.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.2)
        .set("f1.gender", 0.6)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 6000.0);
    pad_env(l, 1.8, 1.0, 0.92, 3.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.1)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.25);
    let w = p.add_layer("Halo");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "choir")
        .set("wt.pos", 0.35)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.35);
    pad_env(w, 2.2, 1.0, 0.9, 4.0);
    w.set("layer.send_rev", 0.65);
    macros(&mut p);
    p
}

fn scifi_interface() -> Preset {
    let mut p = base(
        "Sci-Fi Interface",
        "Hybrid",
        "Additive glass blips sequenced through transposed steps with dotted delay; starship UI heartbeat.",
    );
    hall(&mut p, 4.0, 0.5, 0.4);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 118.0)
        .set("master.gain", 0.500);
    for (i, (v, t)) in [1.0f32, 0.6, 0.8, 0.55, 0.95, 0.6, 0.75, 0.65]
        .iter()
        .zip([0i8, 12, 7, 19, 12, 3, 15, 10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.4)
        .set("dly.return", 0.4);
    let a = p.add_layer("Glass Blips");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 24.0)
        .set("add.tilt", 0.5)
        .set("add.decay", 0.6)
        .set("add.time", 2.0)
        .set("layer.level", 0.8);
    pad_env(a, 0.002, 0.4, 0.0, 0.5);
    a.set("layer.send_rev", 0.4).set("layer.send_dly", 0.5);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 5 (Iter 30)

fn vox_pad() -> Preset {
    let mut p = base(
        "Vox Pad",
        "Pad",
        "Formant wavetable voices over a soft saw bed; the vowel morphs with the mod wheel.",
    );
    hall(&mut p, 10.0, 0.8, 0.4);
    p.set("chorus.return", 0.45).set("master.gain", 0.440);
    let w = p.add_layer("Vox Table");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "formant")
        .set("wt.pos", 0.45)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0);
    pad_env(w, 2.5, 1.0, 0.9, 4.0);
    w.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.35)
        .set("lfo1.rate", 0.08);
    w.modulate("lfo1", "wt.pos", 0.25)
        .modulate("modwheel", "wt.pos", 0.35);
    let s = p.add_layer("Saw Bed");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 8.0)
        .set("a.level1", 0.45)
        .set("a.wave1", 2.0);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 1200.0);
    pad_env(s, 2.5, 1.0, 0.9, 4.0);
    s.set("layer.send_rev", 0.45).set("layer.level", 0.6);
    macros(&mut p);
    p
}

fn factory_drone() -> Preset {
    let mut p = base(
        "Factory Drone",
        "Drone",
        "Detuned saw cluster over brown noise with a breathing filter; industrial room tone.",
    );
    hall(&mut p, 6.0, 0.55, 0.55);
    p.set("master.gain", 0.420);
    let l = p.add_layer("Factory");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 16.0)
        .set("a.level2", 0.7)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.35)
        .choose("a.noise_type", "brown")
        .set("a.sub", 0.4)
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.3);
    pad_env(l, 2.0, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.06)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.cutoff", 0.4)
        .modulate("modwheel", "f1.drive", 0.3);
    macros(&mut p);
    p
}

fn builder_808() -> Preset {
    let mut p = base(
        "808 Builder",
        "Bass",
        "Sine sub with a pitch-envelope drop on every note; the infinite kick drum.",
    );
    hall(&mut p, 2.5, 0.3, 0.6);
    p.set("width.bass_mono", 250.0)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.550);
    let l = p.add_layer("808");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.3)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 300.0);
    pad_env(l, 0.002, 1.2, 0.6, 1.5);
    l.set("e2.a", 0.002)
        .set("e2.d", 0.18)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.2)
        .set("layer.vel_sens", 0.7);
    l.modulate("env2", "osc.pitch", -0.09);
    macros(&mut p);
    p
}

fn tuba_braam() -> Preset {
    let mut p = base(
        "Tuba Braam",
        "Braam",
        "Square-wave tuba stack through a low formant; oomph with menace, mostly sub.",
    );
    hall(&mut p, 4.5, 0.55, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let l = p.add_layer("Tuba");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.35)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.8);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 3.4)
        .set("f1.gender", -0.3)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 1500.0);
    pad_env(l, 0.15, 1.0, 0.92, 2.0);
    l.set("layer.send_rev", 0.4)
        .set("lfo1.rate", 0.1)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn glass_smash() -> Preset {
    let mut p = base(
        "Glass Smash",
        "Impact",
        "Modal glass cluster hit + impact noise burst; a window giving up.",
    );
    hall(&mut p, 4.0, 0.55, 0.4);
    p.set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let g = p.add_layer("Glass Cluster");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 16.0)
        .set("md.strike", 1.0)
        .set("md.stretch", 0.08)
        .set("phy.decay", 5.0)
        .set("layer.level", 0.85);
    pad_env(g, 0.002, 1.5, 0.1, 3.0);
    g.set("layer.send_rev", 0.5);
    let c = p.add_layer("Smash Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 2.0)
        .set("cine.tone", 0.65)
        .set("cine.noise", 1.0)
        .set("layer.level", 0.7);
    pad_env(c, 0.01, 1.0, 1.0, 1.5);
    c.set("layer.send_rev", 0.35);
    let n = p.add_layer("Shards");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.7)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.4);
    n.choose("f1.type", "svf_hp").set("f1.cutoff", 4000.0);
    pad_env(n, 0.001, 0.5, 0.0, 0.8);
    n.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn jet_riser() -> Preset {
    let mut p = base(
        "Jet Riser",
        "Riser",
        "Cinematic riser with a rising sine whistle layer; afterburner spool-up into the hit.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("width.bass_mono", 90.0).set("master.gain", 0.750);
    let c = p.add_layer("Jet Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.85)
        .set("cine.span", 54.0)
        .set("cine.drive", 0.35)
        .set("layer.level", 0.75);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let s = p.add_layer("Whistle");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 6000.0);
    pad_env(s, 5.0, 1.0, 0.9, 2.0);
    s.set("e2.a", 5.0)
        .set("e2.d", 1.0)
        .set("e2.s", 0.8)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.5);
    macros(&mut p);
    p
}

fn viola_solo() -> Preset {
    let mut p = base(
        "Viola Solo",
        "Strings",
        "Bowed mid-register solo with slow vibrato; the inner voice, singing.",
    );
    hall(&mut p, 5.0, 0.6, 0.45);
    p.set("master.gain", 0.520);
    let l = p.add_layer("Viola");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.42)
        .set("phy.speed", 0.5)
        .set("phy.pos", 0.3)
        .set("phy.bright", 0.42)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.4)
        .set("lfo1.fade", 1.2);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.35);
    macros(&mut p);
    p
}

fn anvil_percussion() -> Preset {
    let mut p = base(
        "Anvil Percussion",
        "Percussion",
        "Pulsed modal plate and bar strikes an octave apart; forge rhythm for battle cues.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 112.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.45, 0.75, 0.45, 0.95, 0.5, 0.8, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let a = p.add_layer("Anvil Plate");
    a.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 8.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 3.5)
        .set("layer.level", 0.8);
    pad_env(a, 0.002, 0.9, 0.08, 1.2);
    a.set("layer.send_rev", 0.4);
    let b = p.add_layer("Bar Top");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 4.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 1.2)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.45);
    pad_env(b, 0.002, 0.5, 0.0, 0.8);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn dental_drill() -> Preset {
    let mut p = base(
        "Dental Drill",
        "Tension",
        "Fast pulsed high sine cluster with resonant noise sweep; the drill starts up.",
    );
    hall(&mut p, 2.5, 0.35, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 4.0)
        .set("arp.gate", 0.6)
        .set("arp.steps", 4.0)
        .set("master.bpm", 150.0)
        .set("master.gain", 1.600);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Drill Cluster");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 3.0)
        .set("a.semi2", 0.3)
        .set("a.noise", 0.3)
        .choose("a.noise_type", "white")
        .set("layer.transpose", 24.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 20.0);
    l.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4200.0)
        .set("f1.res", 0.65);
    pad_env(l, 0.005, 0.04, 0.0, 0.08); // fits inside the dotted-16th step (Iter 31 CPU fix)
    l.set("lfo1.rate", 0.7).set("layer.send_rev", 0.3);
    l.modulate("lfo1", "f1.cutoff", 0.3)
        .modulate("lfo1", "osc.pitch", 0.01);
    macros(&mut p);
    p
}

fn glockenspiel() -> Preset {
    let mut p = base(
        "Glockenspiel",
        "Bell",
        "FM steel bells with an additive sparkle octave; orchestral glockenspiel shimmer.",
    );
    hall(&mut p, 6.0, 0.6, 0.35);
    p.set("master.gain", 0.460);
    let f = p.add_layer("Steel FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.45)
        .set("fm.level4", 0.2)
        .set("fm.dec2", 2.0)
        .set("fm.sus2", 0.15)
        .set("fm.dec4", 1.0)
        .set("fm.sus4", 0.05);
    pad_env(f, 0.002, 1.8, 0.1, 2.5);
    f.set("layer.send_rev", 0.45);
    let a = p.add_layer("Sparkle Octave");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "bell")
        .set("add.partials", 16.0)
        .set("add.decay", 0.8)
        .set("add.time", 1.5)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.35);
    pad_env(a, 0.002, 1.2, 0.05, 2.0);
    a.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn vinyl_texture() -> Preset {
    let mut p = base(
        "Vinyl Texture",
        "Texture",
        "Tiny noise grains crackling over a brown-noise floor; memory itself, degraded.",
    );
    hall(&mut p, 3.0, 0.4, 0.5);
    p.set("master.gain", 0.480);
    let g = p.add_layer("Crackle Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 8.0)
        .set("gr.density", 180.0)
        .set("gr.pos_jit", 0.9)
        .set("gr.pitch_jit", 0.3)
        .set("gr.spread", 0.5)
        .set("layer.level", 0.8);
    pad_env(g, 0.5, 1.0, 1.0, 1.0);
    g.set("layer.send_rev", 0.3);
    let n = p.add_layer("Surface Floor");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.25)
        .set("a.noise", 0.3)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.6);
    n.choose("f1.type", "svf_lp").set("f1.cutoff", 3500.0);
    pad_env(n, 0.5, 1.0, 1.0, 1.0);
    n.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn score_starter() -> Preset {
    let mut p = base(
        "Score Starter",
        "Hybrid",
        "Ready-made cue bed: pulsed strings + pad wash + sub root; write the melody on top.",
    );
    hall(&mut p, 5.0, 0.6, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 110.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.260);
    for (i, v) in [1.0, 0.55, 0.75, 0.55, 0.9, 0.55, 0.75, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Pulse Strings");
    s.set("osc.uni", 4.0).set("osc.detune", 14.0);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1800.0)
        .set("f1.res", 0.15)
        .set("f1.env", 1.5)
        .set("f1.vel", 1.0);
    pad_env(s, 0.01, 0.22, 0.0, 0.2);
    s.set("e2.a", 0.005)
        .set("e2.d", 0.18)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.35);
    let w = p.add_layer("Pad Wash");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "warm")
        .set("wt.pos", 0.35)
        .set("osc.uni", 2.0)
        .set("layer.level", 0.55);
    pad_env(w, 2.0, 1.0, 0.9, 3.5);
    w.set("layer.send_rev", 0.55);
    let b = p.add_layer("Sub Root");
    b.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    b.choose("f1.type", "svf_lp").set("f1.cutoff", 220.0);
    pad_env(b, 0.05, 0.5, 0.8, 1.5);
    b.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 6 (Iter 32)

fn edo31_bells() -> Preset {
    let mut p = base(
        "31-EDO Bells",
        "Microtonal",
        "FM bells in 31-tone equal temperament via Scala data: every third of a tone accounted for.",
    );
    hall(&mut p, 8.0, 0.8, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.460);
    let mut scl = String::from("! 31edo.scl\n31 tone equal temperament\n31\n");
    for i in 1..=31 {
        if i == 31 {
            scl.push_str("2/1\n");
        } else {
            scl.push_str(&format!("{:.5}\n", 1200.0 * i as f32 / 31.0));
        }
    }
    p.scl = Some(scl);
    p.kbm = Some("! 31 notes per octave\n0\n0\n127\n60\n69\n440.0\n31\n".to_string());
    let f = p.add_layer("31-EDO FM Bell");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.5)
        .set("fm.level4", 0.2)
        .set("fm.dec2", 3.0)
        .set("fm.sus2", 0.15);
    pad_env(f, 0.003, 1.8, 0.15, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn cave_drone() -> Preset {
    let mut p = base(
        "Cave Drone",
        "Dark Ambient",
        "Blown tube at the bottom of the cave with dripping formant motion; geology as music.",
    );
    hall(&mut p, 12.0, 0.8, 0.6);
    p.set("master.gain", 0.850);
    let t = p.add_layer("Cave Tube");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.4)
        .set("phy.speed", 0.35)
        .set("phy.noise", 0.45)
        .set("phy.bright", 0.35)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    t.choose("f1.type", "formant")
        .set("f1.vowel", 3.6)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 1200.0);
    pad_env(t, 4.0, 1.0, 1.0, 6.0);
    t.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    t.modulate("lfo1", "f1.vowel", 0.45)
        .modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    macros(&mut p);
    p
}

fn night_forest() -> Preset {
    let mut p = base(
        "Night Forest",
        "Dark Ambient",
        "Pitched-down noise grains like wind through pines over a sine root; something calls, twice.",
    );
    hall(&mut p, 9.0, 0.75, 0.45);
    p.set("master.gain", 0.440);
    let g = p.add_layer("Pine Wind");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 200.0)
        .set("gr.density", 30.0)
        .set("gr.pos_jit", 0.5)
        .set("gr.pitch", -7.0)
        .set("gr.pitch_jit", 0.2)
        .set("gr.spread", 0.8)
        .set("layer.level", 0.9);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 800.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.07);
    g.modulate("lfo1", "f1.cutoff", 0.35);
    let s = p.add_layer("Root Call");
    s.set("a.wave1", 3.0)
        .set("a.level1", 0.35)
        .set("layer.level", 0.5);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 500.0);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn monks_chant() -> Preset {
    let mut p = base(
        "Monks Chant",
        "Choir",
        "Low chanting formants with a struck bowl underlay; Gregorian dread for sacred spaces.",
    );
    hall(&mut p, 10.0, 0.8, 0.5);
    p.set("master.gain", 0.440);
    let l = p.add_layer("Chant");
    l.set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("layer.drift", 0.12);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.8)
        .set("f1.gender", -0.4)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 2000.0);
    pad_env(l, 4.0, 1.0, 0.98, 5.0);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.35);
    let b = p.add_layer("Bowl Underlay");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 6.0)
        .set("md.bow", 0.7)
        .set("md.strike", 0.3)
        .set("phy.decay", 16.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.35);
    pad_env(b, 3.0, 1.0, 1.0, 6.0);
    b.set("layer.send_rev", 0.6);
    macros(&mut p);
    p
}

fn cloud_strings_pad() -> Preset {
    let mut p = base(
        "Cloud Strings Pad",
        "Pad",
        "Bowed strings wrapped in a warm wavetable halo; altitude sickness, pleasant form.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.480);
    let b = p.add_layer("Bowed Cloud");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.4)
        .set("phy.speed", 0.48)
        .set("phy.pos", 0.16)
        .set("phy.bright", 0.4)
        .set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("layer.level", 0.75);
    pad_env(b, 2.8, 1.0, 0.95, 4.5);
    b.set("layer.send_rev", 0.5).set("lfo1.rate", 0.1);
    b.modulate("lfo1", "phy.pressure", 0.12)
        .modulate("modwheel", "phy.bright", 0.3);
    let w = p.add_layer("Warm Halo");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "warm")
        .set("wt.pos", 0.3)
        .set("osc.uni", 2.0)
        .set("layer.level", 0.5);
    pad_env(w, 3.0, 1.0, 0.9, 5.0);
    w.set("layer.send_rev", 0.65)
        .set("layer.send_cho", 0.3)
        .set("lfo2.rate", 0.06);
    w.modulate("lfo2", "wt.pos", 0.25);
    macros(&mut p);
    p
}

fn string_drone() -> Preset {
    let mut p = base(
        "String Drone",
        "Drone",
        "Bowed cello drone an octave down with a sine fifth; the floor of the orchestra.",
    );
    hall(&mut p, 8.0, 0.7, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let b = p.add_layer("Cello Drone");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.5)
        .set("phy.pos", 0.14)
        .set("phy.bright", 0.35)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.level", 0.9);
    pad_env(b, 2.5, 1.0, 1.0, 4.0);
    b.set("layer.send_rev", 0.45).set("lfo1.rate", 0.08);
    b.modulate("lfo1", "phy.pressure", 0.12)
        .modulate("expression", "phy.speed", 0.25);
    let s = p.add_layer("Fifth Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -5.0)
        .set("layer.level", 0.4);
    pad_env(s, 2.5, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fuzz_bass() -> Preset {
    let mut p = base(
        "Fuzz Bass",
        "Bass",
        "Diode-fuzzed saw/square bass with sub anchor; saturation as a rhythmic instrument.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.7)
        .set("sat.mix", 0.85)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.480);
    let l = p.add_layer("Fuzz");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.35)
        .set("a.sub", 0.75);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 800.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.5)
        .set("f1.env", 2.5)
        .set("f1.vel", 0.9);
    pad_env(l, 0.005, 0.4, 0.9, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.35)
        .modulate("velocity", "f1.drive", 0.2);
    macros(&mut p);
    p
}

fn sub_riser() -> Preset {
    let mut p = base(
        "Sub Riser",
        "Riser",
        "Cinematic riser over a sine sub sweeping up two octaves; pressure building in the floor.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.set("width.bass_mono", 120.0).set("master.gain", 0.480);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.35)
        .set("cine.noise", 0.55)
        .set("cine.span", 42.0)
        .set("layer.level", 0.65);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let s = p.add_layer("Rising Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.8);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 500.0);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.8)
        .set("layer.send_rev", 0.3);
    s.modulate("env2", "osc.pitch", 0.5);
    macros(&mut p);
    p
}

fn frame_drum() -> Preset {
    let mut p = base(
        "Frame Drum",
        "Percussion",
        "Low Karplus skin thump with modal tube body; hand-played depth for ritual cues.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.set("width.bass_mono", 150.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.500);
    let k = p.add_layer("Skin");
    k.choose("osc.mode", "string")
        .set("phy.decay", 1.5)
        .set("phy.damp", 0.7)
        .set("phy.bright", 0.35)
        .set("phy.pos", 0.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(k, 0.001, 1.0, 1.0, 0.6);
    k.set("layer.send_rev", 0.35).set("layer.vel_sens", 0.8);
    k.modulate("velocity", "phy.bright", 0.3);
    let t = p.add_layer("Tube Body");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 4.0)
        .set("md.strike", 0.8)
        .set("phy.decay", 4.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(t, 0.002, 1.2, 0.1, 2.0);
    t.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn klaxon_tension() -> Preset {
    let mut p = base(
        "Klaxon Tension",
        "Tension",
        "Pulsed formant cluster klaxon over metallic bar strikes; the alarm has a voice.",
    );
    hall(&mut p, 3.5, 0.4, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 120.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.35)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("layer.transpose", 12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 12.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.2)
        .set("f1.res", 0.7)
        .set("f1.cutoff", 3000.0);
    pad_env(l, 0.01, 0.15, 0.0, 0.25);
    l.set("layer.send_rev", 0.3).set("lfo1.rate", 0.4);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let m = p.add_layer("Bar Strikes");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 1.0)
        .set("layer.level", 0.5);
    pad_env(m, 0.002, 0.4, 0.0, 0.6);
    m.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn opera_trailer() -> Preset {
    let mut p = base(
        "Opera Trailer",
        "Hybrid",
        "Choir formants pp swelling into a full braam stack at ff on CC1; the trailer crescendo patch.",
    );
    hall(&mut p, 7.0, 0.75, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let c = p.add_layer("Choir Swell");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.4)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.4)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4000.0);
    pad_env(c, 2.5, 1.0, 0.95, 3.5);
    c.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0);
    c.modulate("lfo1", "f1.vowel", 0.3)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Braam ff");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.sub", 0.55)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.4)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.3)
        .set("layer.level", 0.9);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 420.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.5)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 2.0, 0.75, 2.5);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn just_drone() -> Preset {
    let mut p = base(
        "Just Drone",
        "Microtonal",
        "Pure-ratio drone stack (1, 3/2, 5/4, 2) via Scala just intonation; beats vanish, chord blooms.",
    );
    hall(&mut p, 10.0, 0.8, 0.4);
    p.set("master.gain", 0.300);
    // 7 pitches above the fundamental: 9/8 5/4 4/3 3/2 5/3 15/8 2/1
    let scl = String::from("! just.scl\njust major scale\n7\n9/8\n5/4\n4/3\n3/2\n5/3\n15/8\n2/1\n");
    p.scl = Some(scl);
    p.kbm = Some("! just kbm\n0\n0\n127\n60\n69\n440.0\n7\n".to_string());
    let l = p.add_layer("Just Stack");
    l.set("osc.uni", 2.0)
        .set("osc.detune", 2.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 2.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.4);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 1800.0)
        .set("f1.res", 0.15);
    pad_env(l, 2.5, 1.0, 0.95, 4.0);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.2)
        .set("lfo1.rate", 0.07);
    l.modulate("lfo1", "f1.cutoff", 0.08)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 7 (Iter 35)

fn machine_arp() -> Preset {
    let mut p = base(
        "Machine Arp",
        "Arp",
        "Up-down saw arpeggio over two octaves at driving tempo; the sequencer as engine.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.choose("arp.mode_on", "arp")
        .choose("arp.pattern", "updown")
        .set("arp.rate", 3.0)
        .set("arp.octaves", 2.0)
        .set("arp.gate", 0.5)
        .set("master.bpm", 130.0)
        .set("master.gain", 0.850);
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.38)
        .set("dly.return", 0.35);
    let l = p.add_layer("Machine");
    l.set("osc.uni", 2.0)
        .set("osc.detune", 8.0)
        .set("a.level2", 0.5)
        .set("a.semi2", -12.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 1100.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.25)
        .set("f1.env", 2.5);
    pad_env(l, 0.003, 0.18, 0.0, 0.15);
    l.set("layer.send_rev", 0.3).set("layer.send_dly", 0.4);
    l.modulate("modwheel", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn harp_arp() -> Preset {
    let mut p = base(
        "Harp Arp",
        "Arp",
        "Karplus harp arpeggiated upward over two octaves; cascading plucks for lyrical cues.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.choose("arp.mode_on", "arp")
        .choose("arp.pattern", "up")
        .set("arp.rate", 4.0)
        .set("arp.octaves", 2.0)
        .set("arp.gate", 0.8)
        .set("master.bpm", 96.0)
        .set("master.gain", 0.520);
    let l = p.add_layer("Harp Arp");
    l.choose("osc.mode", "string")
        .set("phy.decay", 3.0)
        .set("phy.damp", 0.3)
        .set("phy.bright", 0.65)
        .set("phy.pos", 0.14)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.8);
    l.set("layer.send_rev", 0.45).set("layer.voice_pan", 0.4);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn desert_pad() -> Preset {
    let mut p = base(
        "Desert Pad",
        "Pad",
        "Additive glass spectrum breathing over filtered noise air; heat shimmer at noon.",
    );
    hall(&mut p, 9.0, 0.8, 0.4);
    p.set("master.gain", 0.460);
    let a = p.add_layer("Glass Air");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 40.0)
        .set("add.tilt", 0.7)
        .set("add.ripple", 0.6)
        .set("add.ripple_rate", 0.15)
        .set("osc.uni", 2.0)
        .set("osc.detune", 8.0)
        .set("layer.level", 0.85);
    pad_env(a, 3.5, 1.5, 0.9, 5.0);
    a.set("layer.send_rev", 0.6).set("lfo1.rate", 0.07);
    a.modulate("lfo1", "add.ripple", 0.25);
    let n = p.add_layer("Hot Air");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.3)
        .choose("a.noise_type", "pink")
        .set("layer.level", 0.5);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.4);
    pad_env(n, 3.5, 1.5, 0.9, 5.0);
    n.set("layer.send_rev", 0.4).set("lfo2.rate", 0.05);
    n.modulate("lfo2", "f1.cutoff", 0.4);
    macros(&mut p);
    p
}

fn tibetan_drone() -> Preset {
    let mut p = base(
        "Tibetan Drone",
        "Drone",
        "Bowed modal bowl under a low formant saw; monastery resonance at altitude.",
    );
    hall(&mut p, 11.0, 0.85, 0.4);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Bowl Drone");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 10.0)
        .set("md.bow", 0.85)
        .set("md.strike", 0.4)
        .set("phy.decay", 20.0)
        .set("layer.level", 0.8);
    pad_env(b, 3.0, 1.0, 1.0, 6.0);
    b.set("layer.send_rev", 0.6).set("lfo1.rate", 0.06);
    b.modulate("lfo1", "md.bow", 0.1);
    let s = p.add_layer("Low Chant Saw");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 2.0)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 1600.0);
    pad_env(s, 3.0, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn square_bass() -> Preset {
    let mut p = base(
        "Square Bass",
        "Bass",
        "Pure PWM square sub with a sine anchor; hollow, round, and very loud at the fundamental.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.25)
        .set("sat.mix", 0.5)
        .set("width.bass_mono", 200.0)
        .set("master.gain", 0.520);
    let l = p.add_layer("Square Sub");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.6)
        .set("layer.level", 1.0);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.2)
        .set("f1.env", 1.2)
        .set("f1.vel", 0.7);
    pad_env(l, 0.005, 0.5, 0.92, 0.8);
    l.set("lfo1.rate", 0.3).set("layer.send_rev", 0.12);
    l.modulate("lfo1", "a.pw", 0.08)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn war_horn_braam() -> Preset {
    let mut p = base(
        "War Horn Braam",
        "Braam",
        "Formant horn stack with saw edge and sub weight; call to arms, cinematic register.",
    );
    hall(&mut p, 5.5, 0.6, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("War Horns");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 16.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.sub", 0.5);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.0)
        .set("f1.gender", -0.15)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 2800.0);
    pad_env(l, 0.18, 0.8, 0.92, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0)
        .set("lfo1.fade", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn meteor_impact() -> Preset {
    let mut p = base(
        "Meteor Impact",
        "Impact",
        "Downer sweep plunging into an impact and boom; the sky falls, then lands.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Plunge");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "downer")
        .set("cine.len", 2.0)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.6)
        .set("cine.span", 60.0)
        .set("layer.level", 0.65);
    pad_env(d, 0.01, 1.0, 1.0, 1.5);
    d.set("layer.send_rev", 0.45);
    let c = p.add_layer("Impact");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.55)
        .set("cine.noise", 0.75)
        .set("layer.level", 0.85);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.35)
        .set("layer.level", 0.7);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn stinger_riser() -> Preset {
    let mut p = base(
        "Stinger Riser",
        "Riser",
        "Two-beat tempo-synced riser stab; the orchestral stinger, electrified.",
    );
    hall(&mut p, 4.0, 0.6, 0.4);
    p.set("master.bpm", 120.0).set("master.gain", 1.100);
    let c = p.add_layer("Stinger");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 2.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.5)
        .set("cine.span", 36.0)
        .set("layer.level", 0.85);
    pad_env(c, 0.01, 1.0, 1.0, 1.2);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Stinger Saw");
    s.set("osc.uni", 3.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.5);
    s.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.3)
        .set("f1.env", 2.0);
    pad_env(s, 0.9, 0.3, 0.85, 1.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn cello_harmonics() -> Preset {
    let mut p = base(
        "Cello Harmonics",
        "Strings",
        "Bowed at the midpoint an octave down: weightless harmonic halo over a cello body.",
    );
    hall(&mut p, 7.0, 0.7, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.500);
    let l = p.add_layer("Harmonics");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.5)
        .set("phy.bright", 0.7)
        .set("phy.pressure", 0.32)
        .set("phy.speed", 0.42)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.level", 1.0);
    pad_env(l, 1.2, 0.8, 0.96, 3.0);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 4.4)
        .set("lfo1.fade", 1.5);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.25);
    macros(&mut p);
    p
}

fn shaker_percussion() -> Preset {
    let mut p = base(
        "Shaker Percussion",
        "Percussion",
        "Pulse-sequenced noise shaker eighth-notes with accent pattern; rhythmic glue.",
    );
    hall(&mut p, 2.5, 0.35, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.35)
        .set("arp.steps", 8.0)
        .set("master.bpm", 120.0)
        .set("master.gain", 1.400);
    for (i, v) in [0.9, 0.4, 0.65, 0.4, 1.0, 0.45, 0.7, 0.5]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let n = p.add_layer("Shaker");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.8)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.7);
    n.choose("f1.type", "svf_hp").set("f1.cutoff", 6000.0);
    pad_env(n, 0.001, 0.12, 0.0, 0.18);
    n.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn church_bells() -> Preset {
    let mut p = base(
        "Church Bells",
        "Bell",
        "Low struck bronze bells (modal bell set down an octave) with FM crown shimmer.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Tower Bells");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 14.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.005, 2.5, 0.12, 5.0);
    b.set("layer.send_rev", 0.65);
    let f = p.add_layer("Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.4)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 2.5)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.005, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.6);
    macros(&mut p);
    p
}

fn strings_screech() -> Preset {
    let mut p = base(
        "Strings Screech",
        "Tension",
        "Bridge-pressed bowed cluster glissando; the Psycho cue, distilled.",
    );
    hall(&mut p, 4.0, 0.5, 0.45);
    p.set("master.gain", 0.440);
    let l = p.add_layer("Screech");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.04)
        .set("phy.bright", 0.9)
        .set("phy.pressure", 0.7)
        .set("phy.speed", 0.65)
        .set("osc.uni", 3.0)
        .set("osc.detune", 18.0)
        .set("layer.level", 0.9);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 6000.0);
    pad_env(l, 0.3, 0.5, 0.95, 1.5);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.4)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "osc.pitch", 0.05)
        .modulate("modwheel", "phy.bright", 0.3);
    let c = p.add_layer("Cluster");
    c.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.8)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("layer.level", 0.4);
    c.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3800.0)
        .set("f1.res", 0.6);
    pad_env(c, 0.3, 0.5, 0.9, 1.5);
    c.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 8 (Iter 37)

fn midnight_pad() -> Preset {
    let mut p = base(
        "Midnight Pad",
        "Pad",
        "Triangle-and-saw night pad, filters nearly closed; the city asleep below.",
    );
    hall(&mut p, 9.0, 0.8, 0.5);
    p.set("master.gain", 0.460);
    let l = p.add_layer("Night");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 0.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 14.0)
        .set("layer.drift", 0.25);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.2)
        .set("f1.drive", 0.2);
    pad_env(l, 2.8, 1.2, 0.88, 4.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.1)
        .modulate("modwheel", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn hurdy_drone() -> Preset {
    let mut p = base(
        "Hurdy Drone",
        "Drone",
        "Saw drone through a resonant bandpass buzz (the trompette bridge); medieval machine music.",
    );
    hall(&mut p, 7.0, 0.7, 0.45);
    p.set("master.gain", 0.800);
    let l = p.add_layer("Hurdy");
    l.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("a.sub", 0.4)
        .set("a.noise", 0.25)
        .choose("a.noise_type", "pink");
    l.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.55);
    pad_env(l, 1.8, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.5).set("lfo1.rate", 0.13);
    l.modulate("lfo1", "f1.cutoff", 0.15)
        .modulate("modwheel", "f1.res", 0.3);
    macros(&mut p);
    p
}

fn acid_bass() -> Preset {
    let mut p = base(
        "Acid Bass",
        "Bass",
        "Squelching resonant ladder bass, mono legato glide; the silver box, scored for film.",
    );
    hall(&mut p, 2.5, 0.3, 0.55);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.6)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.700);
    let l = p.add_layer("Acid");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.4)
        .set("a.sub", 0.5)
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.06);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.8)
        .set("f1.drive", 0.35)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.003, 0.25, 0.75, 0.4);
    l.set("e2.a", 0.002)
        .set("e2.d", 0.15)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.35)
        .modulate("velocity", "f1.res", 0.2);
    macros(&mut p);
    p
}

fn doom_braam() -> Preset {
    let mut p = base(
        "Doom Braam",
        "Braam",
        "Braam stack transposed down an octave with sub sine floor; geology complaining.",
    );
    hall(&mut p, 5.0, 0.6, 0.55);
    p.set("width.bass_mono", 120.0)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Doom Stack");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 22.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.85)
        .set("layer.transpose", -12.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 300.0)
        .set("f1.res", 0.45)
        .set("f1.drive", 0.6)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.06, 2.5, 0.65, 3.0);
    l.set("e2.a", 0.05)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn thunder_impact() -> Preset {
    let mut p = base(
        "Thunder Impact",
        "Impact",
        "Boom + impact over a rolling brown-noise rumble tail; weather warfare.",
    );
    hall(&mut p, 6.0, 0.7, 0.5);
    p.set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 0.460);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.45)
        .set("layer.level", 0.85);
    pad_env(b, 0.01, 1.0, 1.0, 3.0);
    b.set("layer.send_rev", 0.45);
    let c = p.add_layer("Impact");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.75);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let n = p.add_layer("Rumble");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.8)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.55);
    n.choose("f1.type", "svf_lp").set("f1.cutoff", 180.0);
    pad_env(n, 0.01, 2.5, 0.7, 3.0);
    n.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn uplifter_riser() -> Preset {
    let mut p = base(
        "Uplifter Riser",
        "Riser",
        "Four-bar tempo-synced riser with additive octave sparkle; launch imminent.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("master.bpm", 120.0)
        .set("width.bass_mono", 90.0)
        .set("master.gain", 1.200);
    let c = p.add_layer("Uplifter Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.7)
        .set("cine.span", 54.0)
        .set("layer.level", 0.7);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let a = p.add_layer("Sparkle Top");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 28.0)
        .set("add.tilt", 0.5)
        .set("add.ripple", 0.7)
        .set("add.ripple_rate", 0.3)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.4);
    pad_env(a, 7.5, 1.0, 0.9, 2.5);
    a.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn solo_violin() -> Preset {
    let mut p = base(
        "Solo Violin",
        "Strings",
        "Bowed solo violin line with vibrato fade; play the melody, breath phrasing on CC11.",
    );
    hall(&mut p, 5.5, 0.6, 0.4);
    p.set("master.gain", 0.520);
    let l = p.add_layer("Violin Solo");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.1)
        .set("phy.bright", 0.6)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.55)
        .set("layer.level", 1.0);
    pad_env(l, 0.35, 0.6, 0.97, 1.8);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 5.2)
        .set("lfo1.fade", 1.2);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn bongo_percussion() -> Preset {
    let mut p = base(
        "Bongo Percussion",
        "Percussion",
        "Modal tube bongos an octave apart, pulsed with Latin accent patterns.",
    );
    hall(&mut p, 2.5, 0.4, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("arp.steps", 8.0)
        .set("master.bpm", 124.0)
        .set("master.gain", 0.500);
    for (i, v) in [1.0, 0.35, 0.7, 0.5, 0.9, 0.4, 0.75, 0.55]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Bongo Low");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 1.8)
        .set("layer.level", 0.85);
    pad_env(t, 0.002, 0.5, 0.05, 0.8);
    t.set("layer.send_rev", 0.3);
    let k = p.add_layer("Bongo Skin");
    k.choose("osc.mode", "string")
        .set("phy.decay", 0.7)
        .set("phy.damp", 0.5)
        .set("phy.bright", 0.5)
        .set("phy.pos", 0.3)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.5);
    pad_env(k, 0.001, 1.0, 1.0, 0.4);
    k.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn chime_tower() -> Preset {
    let mut p = base(
        "Chime Tower",
        "Bell",
        "High modal glass chimes over FM bell crown; the tower at dusk, wind moving.",
    );
    hall(&mut p, 11.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.460);
    let g = p.add_layer("Glass Chimes");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.85)
        .set("md.stretch", 0.04)
        .set("phy.decay", 7.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.7);
    pad_env(g, 0.003, 1.8, 0.12, 4.0);
    g.set("layer.send_rev", 0.6);
    let f = p.add_layer("Bell Crown");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.45)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 2.5)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.003, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn power_station() -> Preset {
    let mut p = base(
        "Power Station",
        "Tension",
        "Pulsed saw cluster chords over blown machinery noise; the grid hums, then screams.",
    );
    hall(&mut p, 3.5, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.55)
        .set("arp.steps", 8.0)
        .set("master.bpm", 124.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.5, 0.8, 0.5, 0.95, 0.55, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Grid Cluster");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 16.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 1.0)
        .set("a.sub", 0.4);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 650.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.5)
        .set("f1.env", 2.0);
    pad_env(l, 0.008, 0.3, 0.0, 0.35);
    l.set("layer.send_rev", 0.25);
    let n = p.add_layer("Machinery");
    n.choose("osc.mode", "blown")
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.5)
        .set("phy.noise", 0.6)
        .set("phy.bright", 0.5)
        .set("layer.level", 0.4);
    pad_env(n, 1.0, 1.0, 1.0, 2.0);
    n.set("layer.send_rev", 0.3).set("lfo1.rate", 0.25);
    n.modulate("lfo1", "phy.speed", 0.2)
        .modulate("modwheel", "phy.noise", 0.4);
    macros(&mut p);
    p
}

fn lava_drone() -> Preset {
    let mut p = base(
        "Lava Drone",
        "Dark Ambient",
        "Brown-noise magma under a formant sub groan; the crust is thin here.",
    );
    hall(&mut p, 9.0, 0.75, 0.6);
    p.set("width.bass_mono", 180.0).set("master.gain", 1.300);
    let n = p.add_layer("Magma");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.2)
        .set("a.noise", 0.55)
        .choose("a.noise_type", "brown")
        .set("a.sub", 0.7)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    n.choose("f1.type", "formant")
        .set("f1.vowel", 3.8)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 900.0);
    pad_env(n, 4.0, 1.0, 1.0, 6.0);
    n.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 0.04)
        .set("lfo1.shape", 8.0);
    n.modulate("lfo1", "f1.cutoff", 0.45)
        .modulate("modwheel", "f1.vowel", 0.3);
    macros(&mut p);
    p
}

fn noir_score() -> Preset {
    let mut p = base(
        "Neo-Noir Score",
        "Hybrid",
        "Felt FM keys over pulsed strings and sub; jazz-age dread for the modern crime cue.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 108.0)
        .set("master.gain", 0.300);
    for (i, v) in [1.0, 0.5, 0.7, 0.5, 0.9, 0.55, 0.75, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let f = p.add_layer("Felt Keys");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 2.0)
        .set("fm.ratio3", 3.0)
        .set("fm.level2", 0.45)
        .set("fm.level3", 0.2)
        .set("fm.fb", 0.15)
        .set("fm.dec2", 1.2)
        .set("fm.sus2", 0.4)
        .set("fm.dec3", 0.6)
        .set("fm.sus3", 0.15)
        .set("layer.level", 0.8);
    pad_env(f, 0.005, 0.7, 0.35, 1.2);
    f.set("layer.send_rev", 0.4);
    f.modulate("velocity", "fm.level2", 0.3);
    let s = p.add_layer("Noir Strings");
    s.set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.level", 0.55);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1400.0)
        .set("f1.res", 0.15)
        .set("f1.env", 1.5)
        .set("f1.vel", 1.0);
    pad_env(s, 0.01, 0.22, 0.0, 0.22);
    s.set("layer.send_rev", 0.35);
    let b = p.add_layer("Noir Sub");
    b.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    b.choose("f1.type", "svf_lp").set("f1.cutoff", 220.0);
    pad_env(b, 0.03, 0.5, 0.85, 1.2);
    b.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 9 (Iter 41)

fn iceland_pad() -> Preset {
    let mut p = base(
        "Iceland Pad",
        "Pad",
        "Glass wavetable over a sine sub; cold light through ice, slow and wide.",
    );
    hall(&mut p, 12.0, 0.9, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.380);
    let w = p.add_layer("Ice Glass");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "glass")
        .set("wt.pos", 0.4)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0);
    pad_env(w, 3.0, 1.5, 0.9, 5.0);
    w.set("layer.send_rev", 0.65)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.08);
    w.modulate("lfo1", "wt.pos", 0.3)
        .modulate("modwheel", "wt.pos", 0.35);
    let s = p.add_layer("Ice Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.45);
    pad_env(s, 3.0, 1.5, 0.9, 5.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn didge_drone() -> Preset {
    let mut p = base(
        "Didgeridoo Drone",
        "Drone",
        "Blown tube through a low sweeping formant with breath noise; earth hum, human scale.",
    );
    hall(&mut p, 8.0, 0.7, 0.5);
    p.set("width.bass_mono", 180.0).set("master.gain", 1.100);
    let t = p.add_layer("Didge");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.55)
        .set("phy.speed", 0.4)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.35)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    t.choose("f1.type", "formant")
        .set("f1.vowel", 3.8)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 1000.0);
    pad_env(t, 2.0, 1.0, 1.0, 4.0);
    t.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 0.3)
        .set("lfo1.shape", 1.0);
    t.modulate("lfo1", "f1.cutoff", 0.35)
        .modulate("modwheel", "phy.noise", 0.3);
    macros(&mut p);
    p
}

fn dub_bass() -> Preset {
    let mut p = base(
        "Dub Bass",
        "Bass",
        "Round sine/square sub with dotted delay echoes; Kingston weight for the trailer.",
    );
    hall(&mut p, 3.0, 0.35, 0.55);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.55)
        .set("width.bass_mono", 180.0)
        .set("master.gain", 0.500);
    p.set("dly.sync", 9.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.45)
        .set("dly.return", 0.4);
    let l = p.add_layer("Dub Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.5)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.25)
        .set("f1.env", 1.0);
    pad_env(l, 0.005, 0.6, 0.9, 1.0);
    l.set("layer.send_dly", 0.45).set("layer.send_rev", 0.2);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn trombone_braam() -> Preset {
    let mut p = base(
        "Trombone Braam",
        "Braam",
        "Formant trombone stack (vowel 3.2) with slide-like pitch drift; brass with a hangover.",
    );
    hall(&mut p, 5.5, 0.6, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Trombones");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 12.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.45);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 3.2)
        .set("f1.gender", -0.25)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 2600.0);
    pad_env(l, 0.22, 0.8, 0.92, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.07)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3)
        .modulate("expression", "osc.pitch", 0.02);
    macros(&mut p);
    p
}

fn cymbal_crash() -> Preset {
    let mut p = base(
        "Cymbal Crash",
        "Impact",
        "Struck modal plate brightness over a noise crash tail; orchestral punctuation.",
    );
    hall(&mut p, 4.5, 0.6, 0.35);
    p.set("master.gain", 0.460);
    let g = p.add_layer("Cymbal Plate");
    g.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 16.0)
        .set("md.strike", 0.95)
        .set("md.stretch", 0.02)
        .set("phy.decay", 6.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.8);
    pad_env(g, 0.002, 2.0, 0.15, 4.0);
    g.set("layer.send_rev", 0.5);
    let n = p.add_layer("Crash Noise");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.55);
    n.choose("f1.type", "svf_hp").set("f1.cutoff", 5000.0);
    pad_env(n, 0.001, 1.2, 0.05, 2.5);
    n.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn orchestral_riser() -> Preset {
    let mut p = base(
        "Orchestral Riser",
        "Riser",
        "Bowed string swell into a cinematic riser; the orchestra winds up behind you.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("width.bass_mono", 90.0).set("master.gain", 0.850);
    let b = p.add_layer("String Swell");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.55)
        .set("phy.pos", 0.16)
        .set("phy.bright", 0.5)
        .set("osc.uni", 3.0)
        .set("osc.detune", 8.0)
        .set("layer.level", 0.7);
    pad_env(b, 6.0, 1.0, 0.95, 3.0);
    b.set("layer.send_rev", 0.5).set("layer.send_cho", 0.2);
    b.modulate("expression", "phy.speed", 0.3);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 8.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.65)
        .set("cine.span", 48.0)
        .set("layer.level", 0.65);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn double_bass_solo() -> Preset {
    let mut p = base(
        "Double Bass Solo",
        "Strings",
        "Bowed double bass an octave down, dark and woody; the foundation speaks.",
    );
    hall(&mut p, 4.0, 0.55, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.500);
    let l = p.add_layer("Double Bass");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.1)
        .set("phy.bright", 0.38)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.7, 0.97, 2.0);
    l.set("layer.send_rev", 0.4)
        .set("lfo1.rate", 4.6)
        .set("lfo1.fade", 1.2);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28)
        .modulate("aftertouch", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn castanet_percussion() -> Preset {
    let mut p = base(
        "Castanet Percussion",
        "Percussion",
        "Tiny pulsed modal bar clicks with flam accents; Spanish rhythm section, electronic.",
    );
    hall(&mut p, 2.5, 0.35, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.25)
        .set("arp.steps", 8.0)
        .set("master.bpm", 132.0)
        .set("master.gain", 1.600);
    for (i, v) in [1.0, 0.3, 0.75, 0.4, 0.95, 0.35, 0.8, 0.5]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let m = p.add_layer("Castanets");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 1.0)
        .set("phy.decay", 0.6)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.75);
    pad_env(m, 0.001, 0.3, 0.0, 0.5);
    m.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn hand_pan() -> Preset {
    let mut p = base(
        "Hand Pan",
        "Bell",
        "FM steel-drum voice with modal bowl resonance underneath; played, singing metal.",
    );
    hall(&mut p, 6.0, 0.65, 0.35);
    p.set("master.gain", 0.470);
    let f = p.add_layer("Steel Voice");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 2.76)
        .set("fm.ratio4", 5.4)
        .set("fm.level2", 0.5)
        .set("fm.level4", 0.22)
        .set("fm.dec2", 2.2)
        .set("fm.sus2", 0.18)
        .set("fm.dec4", 1.2)
        .set("fm.sus4", 0.08);
    pad_env(f, 0.003, 1.6, 0.12, 2.5);
    f.set("layer.send_rev", 0.5);
    let b = p.add_layer("Bowl Body");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 6.0)
        .set("md.strike", 0.7)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.4);
    pad_env(b, 0.003, 1.5, 0.1, 3.0);
    b.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn air_raid_tension() -> Preset {
    let mut p = base(
        "Air Raid Tension",
        "Tension",
        "Pulsed formant siren cluster with low braam floor; warning klaxon for the dystopia cue.",
    );
    hall(&mut p, 4.0, 0.45, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 5.0)
        .set("arp.gate", 0.65)
        .set("arp.steps", 4.0)
        .set("master.bpm", 116.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Siren Cluster");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("layer.transpose", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 14.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.6)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3600.0);
    pad_env(l, 0.01, 0.08, 0.0, 0.12); // fits inside the triplet-8th step (Iter 47 CPU fix)
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.5)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "osc.pitch", 0.04)
        .modulate("lfo1", "f1.vowel", 0.2);
    let b = p.add_layer("Floor Braam");
    b.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.sub", 0.6)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 350.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.45)
        .set("f1.env", 3.0);
    pad_env(b, 0.05, 1.5, 0.7, 2.0);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn ocean_texture() -> Preset {
    let mut p = base(
        "Ocean Texture",
        "Texture",
        "Slow-scanning pitched-down noise grains over a sub sine swell; the tide under the cue.",
    );
    hall(&mut p, 10.0, 0.85, 0.4);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.470);
    let g = p.add_layer("Tide Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 350.0)
        .set("gr.density", 24.0)
        .set("gr.pos_jit", 0.3)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.1)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.03)
        .set("layer.level", 0.9);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 900.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.05);
    g.modulate("lfo1", "f1.cutoff", 0.35)
        .modulate("lfo1", "gr.pos", 0.3);
    let s = p.add_layer("Tide Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.35)
        .set("amp.gain", 0.85)
        .set("trem.rate", 0.12)
        .set("trem.depth", 0.25);
    macros(&mut p);
    p
}

fn cyber_trailer() -> Preset {
    let mut p = base(
        "Cyber Trailer",
        "Hybrid",
        "Pulsed FM hits + glitch generator + braam floor on CC1; dystopian tech trailer in one patch.",
    );
    hall(&mut p, 4.0, 0.55, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("arp.steps", 8.0)
        .set("master.bpm", 128.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.45, 0.8, 0.5, 0.95, 0.5, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let f = p.add_layer("FM Hits");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.0)
        .set("fm.level2", 0.8)
        .set("fm.level3", 0.45)
        .set("fm.fb", 0.35)
        .set("fm.dec2", 0.7)
        .set("fm.sus2", 0.25)
        .set("fm.dec3", 0.4)
        .set("fm.sus3", 0.12)
        .set("layer.level", 0.7);
    pad_env(f, 0.002, 0.5, 0.1, 0.8);
    f.set("layer.send_rev", 0.3);
    f.modulate("velocity", "fm.level2", 0.3);
    let g = p.add_layer("Glitch Gen");
    g.choose("osc.mode", "cinematic")
        .choose("cine.kind", "glitch")
        .set("cine.len", 8.0)
        .set("cine.drive", 0.5)
        .set("layer.level", 0.5);
    pad_env(g, 0.01, 1.0, 1.0, 1.5);
    g.set("layer.send_rev", 0.35)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.3)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.2);
    let b = p.add_layer("Braam Floor");
    b.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.55)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.7);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 380.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.5);
    pad_env(b, 0.05, 1.8, 0.75, 2.0);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 10 (Iter 43)

fn spring_pad() -> Preset {
    let mut p = base(
        "Spring Pad",
        "Pad",
        "Basic wavetable morphing sine-to-saw over two octaves with chorus; renewal, major-key air.",
    );
    hall(&mut p, 9.0, 0.8, 0.35);
    p.set("chorus.return", 0.5).set("master.gain", 0.400);
    let w = p.add_layer("Spring Morph");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "basic")
        .set("wt.pos", 0.35)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0);
    pad_env(w, 2.2, 1.0, 0.92, 4.0);
    w.set("layer.send_rev", 0.5)
        .set("layer.send_cho", 0.35)
        .set("lfo1.rate", 0.09);
    w.modulate("lfo1", "wt.pos", 0.2)
        .modulate("modwheel", "wt.pos", 0.3);
    let s = p.add_layer("Spring Root");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.4);
    pad_env(s, 2.2, 1.0, 0.9, 4.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn bagpipe_drone() -> Preset {
    let mut p = base(
        "Bagpipe Drone",
        "Drone",
        "Blown chanter over formant reedy drone + sub fifth; the pipes strike up.",
    );
    hall(&mut p, 6.0, 0.65, 0.45);
    p.set("master.gain", 0.470);
    let t = p.add_layer("Chanter");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.6)
        .set("phy.speed", 0.5)
        .set("phy.noise", 0.25)
        .set("phy.bright", 0.7)
        .set("layer.level", 0.9);
    t.choose("f1.type", "formant")
        .set("f1.vowel", 1.8)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 3000.0);
    pad_env(t, 0.4, 0.6, 0.96, 1.5);
    t.set("layer.send_rev", 0.45).set("lfo1.rate", 0.2);
    t.modulate("lfo1", "phy.noise", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.25);
    let d = p.add_layer("Drone Fifth");
    d.set("a.wave1", 3.0)
        .set("layer.transpose", -5.0)
        .set("layer.level", 0.45);
    pad_env(d, 0.4, 0.6, 0.96, 1.5);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn finger_bass() -> Preset {
    let mut p = base(
        "Finger Bass",
        "Bass",
        "Mono legato fingered bass: saw+triangle, velocity filter snap, glide between notes.",
    );
    hall(&mut p, 2.0, 0.25, 0.55);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.5)
        .set("width.bass_mono", 180.0)
        .set("master.gain", 0.520);
    let l = p.add_layer("Fingered");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 2.0)
        .set("a.sub", 0.5)
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.05);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.3)
        .set("f1.drive", 0.25)
        .set("f1.env", 2.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.004, 0.3, 0.85, 0.4);
    l.set("layer.send_rev", 0.15);
    l.modulate("velocity", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn elephant_braam() -> Preset {
    let mut p = base(
        "Elephant Braam",
        "Braam",
        "Sub-octave formant stack at tectonic register; the ground itself disagrees.",
    );
    hall(&mut p, 5.0, 0.6, 0.55);
    p.set("width.bass_mono", 120.0)
        .set("comp.threshold", -18.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.650);
    let l = p.add_layer("Elephant");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.9)
        .set("layer.transpose", -12.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 3.9)
        .set("f1.gender", -0.35)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 1400.0);
    pad_env(l, 0.25, 1.2, 0.9, 2.5);
    l.set("layer.send_rev", 0.4)
        .set("lfo1.rate", 0.06)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn drum_tower_impact() -> Preset {
    let mut p = base(
        "Drum Tower Impact",
        "Impact",
        "Tower of drums: modal tube stack + boom + impact for the biggest hit in the reel.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("width.bass_mono", 110.0)
        .set("master.gain", 0.460);
    let mk = |p: &mut Preset, name: &str, transpose: f32, level: f32| {
        let d = p.add_layer(name);
        d.choose("osc.mode", "modal")
            .choose("md.set", "tube")
            .set("md.modes", 6.0)
            .set("md.strike", 0.95)
            .set("phy.decay", 5.0)
            .set("layer.transpose", transpose)
            .set("layer.level", level);
        pad_env(d, 0.002, 1.5, 0.1, 3.0);
        d.set("layer.send_rev", 0.45);
    };
    mk(&mut p, "Tower Low", -12.0, 0.85);
    mk(&mut p, "Tower Mid", 0.0, 0.65);
    let b = p.add_layer("Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.4)
        .set("layer.level", 0.75);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    let c = p.add_layer("Impact Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.7);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn vocal_riser() -> Preset {
    let mut p = base(
        "Vocal Riser",
        "Riser",
        "Choir formants sweeping vowels upward over a cinematic riser; the choir inhales.",
    );
    hall(&mut p, 8.0, 0.8, 0.35);
    p.set("rev.shimmer", 0.25).set("master.gain", 0.750);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.35)
        .set("cine.noise", 0.5)
        .set("cine.span", 36.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.5);
    let v = p.add_layer("Vocal Sweep");
    v.set("osc.uni", 3.0)
        .set("osc.detune", 9.0)
        .set("a.level2", 0.4)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    v.choose("f1.type", "formant")
        .set("f1.vowel", 0.2)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 3500.0);
    pad_env(v, 6.5, 1.0, 0.92, 3.0);
    v.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.6);
    v.modulate("env2", "f1.vowel", 0.85);
    macros(&mut p);
    p
}

fn cello_section() -> Preset {
    let mut p = base(
        "Cello Section",
        "Strings",
        "Bowed cello section one octave down, section vibrato; low strings as a single organism.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Cellos");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("phy.pos", 0.15)
        .set("phy.bright", 0.4)
        .set("osc.uni", 4.0)
        .set("osc.detune", 7.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 1.0);
    pad_env(l, 1.0, 0.8, 0.96, 2.5);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.7)
        .set("lfo1.fade", 1.4);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.28)
        .modulate("aftertouch", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn rattle_roll() -> Preset {
    let mut p = base(
        "Rattle Roll",
        "Percussion",
        "Crescendo pulse-sequenced noise rattles over a low modal thump; suspense, accelerating.",
    );
    hall(&mut p, 3.0, 0.4, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 140.0)
        .set("master.gain", 0.480);
    for (i, v) in [0.45, 0.5, 0.6, 0.65, 0.75, 0.8, 0.9, 1.0]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let n = p.add_layer("Rattle Noise");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.75)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4500.0)
        .set("f1.res", 0.4);
    pad_env(n, 0.001, 0.1, 0.0, 0.15);
    n.set("layer.send_rev", 0.3);
    let t = p.add_layer("Low Thump");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 4.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 2.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(t, 0.002, 0.8, 0.05, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn wind_bell() -> Preset {
    let mut p = base(
        "Wind Bell",
        "Bell",
        "Single modal glass bell struck by the wind, long decay, delay echoes wandering.",
    );
    hall(&mut p, 9.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.25)
        .set("dly.sync", 7.0)
        .choose("dly.mode", "stereo")
        .set("dly.feedback", 0.4)
        .set("dly.return", 0.35)
        .set("master.gain", 0.470);
    let g = p.add_layer("Wind Glass");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 8.0)
        .set("md.strike", 0.8)
        .set("md.stretch", 0.03)
        .set("phy.decay", 9.0)
        .set("layer.level", 0.85);
    pad_env(g, 0.003, 2.0, 0.12, 4.0);
    g.set("layer.send_rev", 0.55).set("layer.send_dly", 0.4);
    macros(&mut p);
    p
}

fn sub_alarm_tension() -> Preset {
    let mut p = base(
        "Sub Alarm Tension",
        "Tension",
        "Slow sub pulse under a high sine cluster; the alarm you feel in your teeth.",
    );
    hall(&mut p, 4.0, 0.45, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 84.0)
        .set("width.bass_mono", 200.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.8, 1.0, 0.85].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Sub Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.85);
    s.choose("f1.type", "svf_lp").set("f1.cutoff", 160.0);
    pad_env(s, 0.005, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.2);
    let h = p.add_layer("High Cluster");
    h.set("a.wave1", 3.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 3.0)
        .set("a.semi2", 0.4)
        .set("layer.transpose", 24.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 18.0)
        .set("layer.level", 0.4);
    h.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 5200.0)
        .set("f1.res", 0.5);
    pad_env(h, 0.005, 0.4, 0.0, 0.5);
    h.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn ice_cave() -> Preset {
    let mut p = base(
        "Ice Cave",
        "Dark Ambient",
        "Pitched-down bell grains dripping through a blown low drone; cold, deep, echoing.",
    );
    hall(&mut p, 13.0, 0.9, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.470);
    let g = p.add_layer("Ice Drips");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "bell")
        .set("gr.size", 260.0)
        .set("gr.density", 12.0)
        .set("gr.pos_jit", 0.35)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.15)
        .set("gr.spread", 0.8)
        .set("layer.level", 0.9);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.65).set("lfo1.rate", 0.05);
    g.modulate("lfo1", "gr.pos", 0.35);
    let t = p.add_layer("Cave Breath");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.3)
        .set("phy.speed", 0.35)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.3)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(t, 3.0, 1.0, 1.0, 5.0);
    t.set("layer.send_rev", 0.5);
    t.modulate("modwheel", "phy.noise", 0.35);
    macros(&mut p);
    p
}

fn neo_western() -> Preset {
    let mut p = base(
        "Neo-Western Score",
        "Hybrid",
        "Pulsed bowed strings + felt FM keys + sub, with a distant modal plate toll; desert noir.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 104.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.340);
    for (i, v) in [1.0, 0.5, 0.72, 0.5, 0.9, 0.55, 0.78, 0.62]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let b = p.add_layer("Desert Bowed");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.42)
        .set("phy.speed", 0.5)
        .set("phy.pos", 0.17)
        .set("phy.bright", 0.42)
        .set("osc.uni", 3.0)
        .set("osc.detune", 8.0)
        .set("layer.level", 0.7);
    pad_env(b, 0.01, 0.2, 0.0, 0.25);
    b.set("layer.send_rev", 0.4);
    let f = p.add_layer("Felt Keys");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 2.0)
        .set("fm.level2", 0.4)
        .set("fm.dec2", 1.0)
        .set("fm.sus2", 0.35)
        .set("layer.level", 0.65);
    pad_env(f, 0.004, 0.6, 0.3, 1.0);
    f.set("layer.send_rev", 0.45);
    let s = p.add_layer("Desert Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(s, 0.03, 0.5, 0.85, 1.2);
    s.set("layer.send_rev", 0.15);
    let p2 = p.add_layer("Distant Toll");
    p2.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 6.0)
        .set("md.strike", 0.7)
        .set("phy.decay", 8.0)
        .set("layer.level", 0.3);
    pad_env(p2, 0.01, 1.5, 0.08, 3.0);
    p2.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 11 (Iter 46)

fn sunrise_pad() -> Preset {
    let mut p = base(
        "Sunrise Pad",
        "Pad",
        "Bright wavetable morph pad opening upward with shimmer; first light, major key.",
    );
    hall(&mut p, 10.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.450);
    let w = p.add_layer("Sunrise Morph");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "basic")
        .set("wt.pos", 0.55)
        .set("osc.uni", 3.0)
        .set("osc.detune", 9.0);
    w.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 5000.0)
        .set("f1.res", 0.12);
    pad_env(w, 2.8, 1.2, 0.92, 4.0);
    w.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.07);
    w.modulate("lfo1", "wt.pos", 0.25)
        .modulate("modwheel", "wt.pos", 0.35);
    macros(&mut p);
    p
}

fn organ_drone() -> Preset {
    let mut p = base(
        "Organ Drone",
        "Drone",
        "Additive organ spectrum (drawbar partials) over sub sine; cathedral air, endless breath.",
    );
    hall(&mut p, 10.0, 0.8, 0.4);
    p.set("master.gain", 0.460);
    let a = p.add_layer("Organ");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "organ")
        .set("add.partials", 16.0)
        .set("add.tilt", 0.3)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.level", 0.85);
    pad_env(a, 2.0, 1.0, 1.0, 4.0);
    a.set("layer.send_rev", 0.6);
    let s = p.add_layer("Organ Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(s, 2.0, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn moog_bass() -> Preset {
    let mut p = base(
        "Moog Bass",
        "Bass",
        "Classic ladder-filter saw/square bass, mono legato; the little silver box growls politely.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.55)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.510);
    let l = p.add_layer("Moog");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.45)
        .set("a.sub", 0.55)
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.07);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 650.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.4)
        .set("f1.env", 2.2)
        .set("f1.vel", 1.0);
    pad_env(l, 0.003, 0.35, 0.85, 0.5);
    l.set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.3)
        .modulate("velocity", "f1.res", 0.15);
    macros(&mut p);
    p
}

fn baroque_braam() -> Preset {
    let mut p = base(
        "Baroque Braam",
        "Braam",
        "Trumpet-bright formant stack with ceremonial swell; Handel via synthesizer.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.650);
    let l = p.add_layer("Baroque Stack");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.35);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.9)
        .set("f1.gender", 0.1)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4200.0);
    pad_env(l, 0.3, 0.7, 0.94, 2.2);
    l.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 0.11)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn cannon_sub() -> Preset {
    let mut p = base(
        "Cannon Sub",
        "Impact",
        "Sub-drop cannon: falling sine pressure wave over a boom floor; artillery subwoofer test.",
    );
    hall(&mut p, 4.0, 0.6, 0.5);
    p.set("width.bass_mono", 120.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.480);
    let d = p.add_layer("Sub Drop Gen");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.0)
        .set("cine.span", 36.0)
        .set("layer.level", 0.9);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    let b = p.add_layer("Floor Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 4.0)
        .set("cine.tone", 0.35)
        .set("layer.level", 0.7);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn whistle_riser() -> Preset {
    let mut p = base(
        "Whistle Riser",
        "Riser",
        "Sine whistle env-rising over a cinematic riser; the kettle, the bomb, the launch.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("master.gain", 0.750);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.5)
        .set("cine.span", 48.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Whistle");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 5.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 5.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.8)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.75);
    macros(&mut p);
    p
}

fn pizzicato_solo() -> Preset {
    let mut p = base(
        "Pizzicato Solo",
        "Strings",
        "Single Karplus pizzicato voice, long ring, velocity-bright; the soloist plucks once.",
    );
    hall(&mut p, 4.0, 0.5, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Solo Pizz");
    l.choose("osc.mode", "string")
        .set("phy.decay", 2.2)
        .set("phy.damp", 0.35)
        .set("phy.bright", 0.6)
        .set("phy.pos", 0.1)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.5);
    l.set("layer.send_rev", 0.4).set("layer.vel_sens", 0.7);
    l.modulate("velocity", "phy.bright", 0.35);
    macros(&mut p);
    p
}

fn woodblock_percussion() -> Preset {
    let mut p = base(
        "Woodblock Percussion",
        "Percussion",
        "Pulsed dry modal bar woodblocks with flam accents; rhythm section, minimal means.",
    );
    hall(&mut p, 2.0, 0.3, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.2)
        .set("arp.steps", 8.0)
        .set("master.bpm", 122.0)
        .set("master.gain", 1.000);
    for (i, v) in [1.0, 0.3, 0.8, 0.4, 0.95, 0.35, 0.85, 0.5]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let m = p.add_layer("Woodblocks");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 0.5)
        .set("layer.level", 0.8);
    pad_env(m, 0.001, 0.25, 0.0, 0.4);
    m.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn porcelain_bell() -> Preset {
    let mut p = base(
        "Porcelain Bell",
        "Bell",
        "Delicate modal glass with FM sweetening; fragile, bright, barely there.",
    );
    hall(&mut p, 8.0, 0.8, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.470);
    let g = p.add_layer("Porcelain");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 10.0)
        .set("md.strike", 0.75)
        .set("md.stretch", 0.01)
        .set("phy.decay", 8.0)
        .set("layer.level", 0.85);
    pad_env(g, 0.002, 1.8, 0.12, 4.0);
    g.set("layer.send_rev", 0.55);
    let f = p.add_layer("FM Sweet");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.35)
        .set("fm.level4", 0.12)
        .set("fm.dec2", 2.0)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.002, 1.2, 0.08, 2.5);
    f.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn stalker_tension() -> Preset {
    let mut p = base(
        "Stalker Tension",
        "Tension",
        "Slow bowed cluster glissando over sub pulse; something is following you through the trees.",
    );
    hall(&mut p, 6.0, 0.65, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.8)
        .set("arp.steps", 4.0)
        .set("master.bpm", 72.0)
        .set("width.bass_mono", 180.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.7, 0.9, 0.75].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let b = p.add_layer("Bowed Cluster");
    b.choose("osc.mode", "bowed")
        .set("phy.pos", 0.08)
        .set("phy.bright", 0.65)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.45)
        .set("osc.uni", 3.0)
        .set("osc.detune", 16.0)
        .set("layer.level", 0.75);
    b.choose("f1.type", "svf_lp").set("f1.cutoff", 3000.0);
    pad_env(b, 0.4, 0.5, 0.0, 0.6);
    b.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 0.3)
        .set("lfo1.shape", 1.0);
    b.modulate("lfo1", "osc.pitch", 0.03)
        .modulate("modwheel", "phy.bright", 0.3);
    let s = p.add_layer("Stalker Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.7);
    pad_env(s, 0.01, 0.5, 0.0, 0.6);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn ash_field() -> Preset {
    let mut p = base(
        "Ash Field",
        "Dark Ambient",
        "Granular ashfall over a formant sub groan; the world after the fire, still warm.",
    );
    hall(&mut p, 9.0, 0.8, 0.55);
    p.set("master.gain", 0.460);
    let g = p.add_layer("Ash Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 300.0)
        .set("gr.density", 20.0)
        .set("gr.pos_jit", 0.4)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 700.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.05);
    g.modulate("lfo1", "gr.pos", 0.35);
    let s = p.add_layer("Ash Groan");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("a.sub", 0.6)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 3.4)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 800.0);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn space_station() -> Preset {
    let mut p = base(
        "Space Station",
        "Hybrid",
        "Pulsed FM blips over a choir pad and sub floor; life support, humming at 60 Hz.",
    );
    hall(&mut p, 8.0, 0.75, 0.4);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("arp.steps", 8.0)
        .set("master.bpm", 112.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.45, 0.7, 0.5, 0.9, 0.5, 0.75, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let f = p.add_layer("Blips");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 7.07)
        .set("fm.level2", 0.45)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 1.6)
        .set("fm.sus2", 0.15)
        .set("fm.dec4", 0.8)
        .set("fm.sus4", 0.06)
        .set("layer.level", 0.6);
    pad_env(f, 0.003, 0.5, 0.05, 0.8);
    f.set("layer.send_rev", 0.45).set("layer.send_dly", 0.3);
    let c = p.add_layer("Station Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 8.0)
        .set("a.level2", 0.4)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.8)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4500.0);
    pad_env(c, 2.5, 1.0, 0.92, 4.0);
    c.set("layer.send_rev", 0.6);
    let s = p.add_layer("Station Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(s, 0.4, 0.8, 0.9, 2.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 12 (Iter 53)

fn autumn_pad() -> Preset {
    let mut p = base(
        "Autumn Pad",
        "Pad",
        "Triangle/sine warmth with falling leaf filter drift; minor-key nostalgia.",
    );
    hall(&mut p, 9.0, 0.8, 0.45);
    p.set("master.gain", 0.460);
    let l = p.add_layer("Autumn");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 11.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.18)
        .set("f1.drive", 0.15);
    pad_env(l, 2.6, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.12)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn reactor_drone() -> Preset {
    let mut p = base(
        "Reactor Drone",
        "Drone",
        "Detuned saw cluster over a pulsing sub heartbeat; containment holding, barely.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.450);
    let l = p.add_layer("Reactor");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.001)
        .set("a.sub", 0.5)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 420.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.35);
    pad_env(l, 1.8, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.08);
    l.modulate("lfo1", "f1.cutoff", 0.25)
        .modulate("modwheel", "f1.drive", 0.35);
    let s = p.add_layer("Heartbeat Sub");
    s.set("a.wave1", 3.0)
        .set("a.sub", 0.4)
        .set("layer.level", 0.7)
        .set("trem.rate", 1.1)
        .set("trem.depth", 0.5);
    pad_env(s, 1.8, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn wobble_sub() -> Preset {
    let mut p = base(
        "Wobble Sub",
        "Bass",
        "Square sub wobbling through resonant lowpass at dubstep rates, sine anchor below.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.3)
        .set("sat.mix", 0.55)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Wobble Sub");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.7)
        .set("layer.level", 1.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.65)
        .set("f1.drive", 0.35)
        .set("f1.env", 2.0);
    pad_env(l, 0.005, 0.4, 0.9, 0.8);
    l.set("lfo1.rate", 3.0)
        .set("lfo1.shape", 1.0)
        .set("layer.send_rev", 0.12);
    l.modulate("lfo1", "f1.cutoff", 0.5)
        .modulate("modwheel", "lfo1.rate", 0.3);
    macros(&mut p);
    p
}

fn war_braam() -> Preset {
    let mut p = base(
        "War Braam",
        "Braam",
        "Braam stack with modal taiko hits layered underneath; cavalry arriving.",
    );
    hall(&mut p, 5.0, 0.6, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("War Stack");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 26.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.55);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 380.0)
        .set("f1.res", 0.45)
        .set("f1.drive", 0.55)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.0, 0.7, 2.5);
    l.set("e2.a", 0.04)
        .set("e2.d", 1.8)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let d = p.add_layer("Taiko Under");
    d.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 4.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(d, 0.002, 1.2, 0.08, 2.0);
    d.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn glass_cannon() -> Preset {
    let mut p = base(
        "Glass Cannon",
        "Impact",
        "Sub-drop pressure wave through a wall of modal glass; the cannonball is made of chandelier.",
    );
    hall(&mut p, 5.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Sub Cannon");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.0)
        .set("cine.span", 36.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    let g = p.add_layer("Glass Wall");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 14.0)
        .set("md.strike", 0.95)
        .set("md.stretch", 0.03)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.65);
    pad_env(g, 0.002, 1.8, 0.12, 4.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn staircase_riser() -> Preset {
    let mut p = base(
        "Staircase Riser",
        "Riser",
        "Stepped additive partials climbing under a beats-synced riser; each step higher, no landing.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("master.bpm", 120.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 1.400);
    let c = p.add_layer("Riser Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 8.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let a = p.add_layer("Step Partials");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "saw")
        .set("add.partials", 32.0)
        .set("add.tilt", 0.45)
        .set("osc.uni", 2.0)
        .set("osc.detune", 7.0)
        .set("layer.level", 0.6);
    a.choose("f1.type", "svf_lp").set("f1.cutoff", 2000.0);
    pad_env(a, 0.4, 0.3, 0.0, 0.3);
    a.set("e2.a", 0.01)
        .set("e2.d", 0.25)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.4);
    a.modulate("env2", "osc.pitch", 0.15);
    macros(&mut p);
    p
}

fn section_violins() -> Preset {
    let mut p = base(
        "Section Violins",
        "Strings",
        "Full bowed violin section, five-voice unison with independent drift; ensemble, not solo.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Violins");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.55)
        .set("phy.pos", 0.12)
        .set("phy.bright", 0.55)
        .set("osc.uni", 5.0)
        .set("osc.detune", 9.0)
        .set("layer.drift", 0.3)
        .set("layer.level", 1.0);
    pad_env(l, 0.8, 0.7, 0.96, 2.5);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.9)
        .set("lfo1.fade", 1.3);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28)
        .modulate("modwheel", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn bass_drum_percussion() -> Preset {
    let mut p = base(
        "Bass Drum Percussion",
        "Percussion",
        "Pulsed modal tube bass drum with skin thump; the four-on-the-floor of the orchestra pit.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 4.0)
        .set("master.bpm", 120.0)
        .set("width.bass_mono", 180.0)
        .set("master.gain", 0.500);
    for (i, v) in [1.0, 0.7, 0.9, 0.75].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Bass Drum");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 3.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.05, 1.2);
    t.set("layer.send_rev", 0.3);
    let k = p.add_layer("Skin Thump");
    k.choose("osc.mode", "string")
        .set("phy.decay", 1.2)
        .set("phy.damp", 0.65)
        .set("phy.bright", 0.35)
        .set("phy.pos", 0.45)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(k, 0.001, 1.0, 1.0, 0.5);
    k.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn temple_gong() -> Preset {
    let mut p = base(
        "Temple Gong",
        "Bell",
        "Struck modal gong one octave down with bowed bloom; ceremony from the bronze age.",
    );
    hall(&mut p, 11.0, 0.85, 0.35);
    p.set("master.gain", 0.470);
    let g = p.add_layer("Temple Gong");
    g.choose("osc.mode", "modal")
        .choose("md.set", "gong")
        .set("md.modes", 14.0)
        .set("md.strike", 0.9)
        .set("md.bow", 0.25)
        .set("phy.decay", 16.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(g, 0.005, 2.5, 0.18, 5.0);
    g.set("layer.send_rev", 0.6).set("lfo1.rate", 0.06);
    g.modulate("lfo1", "md.bow", 0.1);
    macros(&mut p);
    p
}

fn deadline_tension() -> Preset {
    let mut p = base(
        "Deadline Tension",
        "Tension",
        "Fast pulsed ticking modals over a bowed cluster drone; the clock is louder than you.",
    );
    hall(&mut p, 3.5, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 144.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.5, 0.85, 0.5, 1.0, 0.55, 0.9, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let m = p.add_layer("Ticks");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 4.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 0.9)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.65);
    pad_env(m, 0.001, 0.3, 0.0, 0.5);
    m.set("layer.send_rev", 0.3);
    let b = p.add_layer("Cluster Drone");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.5)
        .set("phy.pos", 0.1)
        .set("phy.bright", 0.55)
        .set("osc.uni", 3.0)
        .set("osc.detune", 15.0)
        .set("layer.level", 0.55);
    pad_env(b, 1.2, 0.8, 0.95, 2.5);
    b.set("layer.send_rev", 0.4).set("lfo1.rate", 0.18);
    b.modulate("lfo1", "osc.pitch", 0.01)
        .modulate("modwheel", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn deep_current() -> Preset {
    let mut p = base(
        "Deep Current",
        "Dark Ambient",
        "Slow pitched-down noise tide over a three-sine sub stack; the trench, breathing.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Current Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 420.0)
        .set("gr.density", 10.0)
        .set("gr.pos_jit", 0.25)
        .set("gr.pitch", -12.0)
        .set("gr.spread", 0.6)
        .set("gr.scan", 0.015)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 600.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.04);
    g.modulate("lfo1", "f1.cutoff", 0.4);
    let s = p.add_layer("Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn final_boss_trailer() -> Preset {
    let mut p = base(
        "Final Boss Trailer",
        "Hybrid",
        "Everything at once: choir swell → braam stack → impact, CC1 as the boss-phase switch.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    let c = p.add_layer("Boss Choir");
    c.set("osc.uni", 4.0)
        .set("osc.detune", 12.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.1)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 3800.0);
    pad_env(c, 2.0, 1.0, 0.95, 3.5);
    c.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    c.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Boss Braam");
    b.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.85)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.35)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.3)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 380.0)
        .set("f1.res", 0.45)
        .set("f1.drive", 0.55)
        .set("f1.env", 4.0)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 2.0, 0.75, 2.5);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Boss Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.6)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 13 (Iter 55)

fn golden_hour_pad() -> Preset {
    let mut p = base(
        "Golden Hour Pad",
        "Pad",
        "Warm triangle/saw major pad with slow filter bloom; 6pm light through the studio glass.",
    );
    hall(&mut p, 9.0, 0.8, 0.35);
    p.set("rev.shimmer", 0.15).set("master.gain", 0.450);
    let l = p.add_layer("Golden");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 0.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 9.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.15)
        .set("f1.drive", 0.15)
        .set("f1.env", 0.8);
    pad_env(l, 2.4, 1.0, 0.92, 4.0);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.08);
    l.modulate("lfo1", "f1.cutoff", 0.1)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn harbor_drone() -> Preset {
    let mut p = base(
        "Harbor Drone",
        "Drone",
        "Foghorn saw over blown harbor air; ships negotiating in the dark.",
    );
    hall(&mut p, 8.0, 0.7, 0.5);
    p.set("width.bass_mono", 140.0).set("master.gain", 0.460);
    let l = p.add_layer("Foghorn Drone");
    l.set("a.wave1", 0.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("a.sub", 0.7)
        .set("layer.transpose", -12.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.25);
    pad_env(l, 2.5, 1.2, 1.0, 5.0);
    l.set("layer.send_rev", 0.5).set("lfo1.rate", 0.06);
    l.modulate("lfo1", "f1.cutoff", 0.3)
        .modulate("modwheel", "f1.cutoff", 0.25);
    let t = p.add_layer("Harbor Air");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.3)
        .set("phy.speed", 0.35)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.3)
        .set("layer.level", 0.45);
    pad_env(t, 2.5, 1.2, 1.0, 5.0);
    t.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn tracker_bass() -> Preset {
    let mut p = base(
        "Tracker Bass",
        "Bass",
        "Pulse-sequenced square bassline with per-step transposes; the chip tracker, grown up.",
    );
    hall(&mut p, 2.5, 0.3, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 132.0)
        .set("width.bass_mono", 200.0)
        .set("master.gain", 0.950);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.6, 1.0, 0.7, 0.85, 0.65]
        .iter()
        .zip([0i8, 0, 12, 0, 10, 0, 12, 7].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let l = p.add_layer("Tracker Square");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.sub", 0.5)
        .set("layer.level", 1.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 900.0)
        .set("f1.res", 0.45)
        .set("f1.drive", 0.3)
        .set("f1.env", 2.5)
        .set("f1.vel", 0.8);
    pad_env(l, 0.003, 0.15, 0.0, 0.18);
    l.set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn castle_braam() -> Preset {
    let mut p = base(
        "Castle Braam",
        "Braam",
        "Ceremonial formant brass stack with saw crown; banners unfurl, trumpets answer.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Castle Stack");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 14.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.4);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.5)
        .set("f1.gender", 0.05)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 3800.0);
    pad_env(l, 0.35, 0.7, 0.94, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.15)
        .set("lfo1.rate", 0.1)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn iceberg_impact() -> Preset {
    let mut p = base(
        "Iceberg Impact",
        "Impact",
        "Sub-drop tonnage with modal glass cracking overhead; several thousand tons, settling.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Berg Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 4.0)
        .set("cine.span", 42.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.4);
    let g = p.add_layer("Ice Crackle");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.9)
        .set("md.stretch", 0.05)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.55);
    pad_env(g, 0.002, 1.8, 0.1, 3.5);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn jetstream_riser() -> Preset {
    let mut p = base(
        "Jetstream Riser",
        "Riser",
        "Additive glass climbing over a cinematic riser; contrail altitude gain.",
    );
    hall(&mut p, 7.0, 0.75, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 1.300);
    let c = p.add_layer("Stream Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.6)
        .set("cine.span", 54.0)
        .set("layer.level", 0.65);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.5);
    let a = p.add_layer("Glass Climb");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 36.0)
        .set("add.tilt", 0.55)
        .set("add.ripple", 0.7)
        .set("add.ripple_rate", 0.4)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.45);
    pad_env(a, 6.5, 1.0, 0.9, 2.5);
    a.set("layer.send_rev", 0.6);
    macros(&mut p);
    p
}

fn solo_cello() -> Preset {
    let mut p = base(
        "Solo Cello",
        "Strings",
        "Bowed solo cello, singing register with vibrato and breath phrasing on CC11.",
    );
    hall(&mut p, 5.0, 0.6, 0.45);
    p.set("master.gain", 0.510);
    let l = p.add_layer("Cello Solo");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.12)
        .set("phy.bright", 0.5)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.4, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.8)
        .set("lfo1.fade", 1.3);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn taiko_solo() -> Preset {
    let mut p = base(
        "Taiko Solo",
        "Percussion",
        "Solo modal taiko tube drum, pulsed procession pattern; one drum, whole festival.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 108.0)
        .set("width.bass_mono", 130.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.480);
    for (i, v) in [1.0, 0.45, 0.7, 0.5, 0.9, 0.5, 0.8, 0.6].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Solo Taiko");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 4.0)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 1.0, 0.08, 1.8);
    t.set("layer.send_rev", 0.4);
    t.modulate("velocity", "md.strike", 0.25);
    macros(&mut p);
    p
}

fn singing_bowl_bell() -> Preset {
    let mut p = base(
        "Singing Bowl Bell",
        "Bell",
        "Struck-and-bowed modal bowl bell; pitchless ceremony, endless bloom.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.470);
    let b = p.add_layer("Singing Bowl");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 12.0)
        .set("md.strike", 0.85)
        .set("md.bow", 0.5)
        .set("phy.decay", 18.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.0, 0.25, 5.0);
    b.set("layer.send_rev", 0.6).set("lfo1.rate", 0.09);
    b.modulate("lfo1", "md.bow", 0.15);
    macros(&mut p);
    p
}

fn nightmare_tension() -> Preset {
    let mut p = base(
        "Nightmare Tension",
        "Tension",
        "Bowed screech cluster over sub pulse heartbeat; the dream where the sound won't stop.",
    );
    hall(&mut p, 4.5, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.75)
        .set("arp.steps", 4.0)
        .set("master.bpm", 80.0)
        .set("width.bass_mono", 170.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.75, 0.95, 0.8].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let b = p.add_layer("Screech Cluster");
    b.choose("osc.mode", "bowed")
        .set("phy.pos", 0.05)
        .set("phy.bright", 0.85)
        .set("phy.pressure", 0.65)
        .set("phy.speed", 0.6)
        .set("osc.uni", 3.0)
        .set("osc.detune", 16.0)
        .set("layer.level", 0.7);
    pad_env(b, 0.3, 0.5, 0.0, 0.6);
    b.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.35)
        .set("lfo1.shape", 1.0);
    b.modulate("lfo1", "osc.pitch", 0.04);
    let s = p.add_layer("Nightmare Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.75);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn black_sand() -> Preset {
    let mut p = base(
        "Black Sand",
        "Dark Ambient",
        "Coarse pitched-down noise grains over formant sub; a beach at the end of the world.",
    );
    hall(&mut p, 10.0, 0.85, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.470);
    let g = p.add_layer("Black Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 160.0)
        .set("gr.density", 36.0)
        .set("gr.pos_jit", 0.4)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.1)
        .set("gr.spread", 0.7)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 750.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.06);
    g.modulate("lfo1", "f1.cutoff", 0.35);
    let s = p.add_layer("Sand Sub");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 3.6)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 700.0);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn heist_score() -> Preset {
    let mut p = base(
        "Heist Score",
        "Hybrid",
        "Uptempo pulse strings + felt FM keys + ticking modals; the crew is in position.",
    );
    hall(&mut p, 4.0, 0.55, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 126.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.460);
    for (i, v) in [1.0, 0.5, 0.75, 0.55, 0.95, 0.55, 0.8, 0.65]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Heist Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 13.0)
        .set("layer.level", 0.7);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1700.0)
        .set("f1.res", 0.18)
        .set("f1.env", 1.8)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.0, 0.2);
    s.set("layer.send_rev", 0.35);
    let f = p.add_layer("Safe-Cracker Keys");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 2.0)
        .set("fm.level2", 0.4)
        .set("fm.dec2", 0.9)
        .set("fm.sus2", 0.3)
        .set("layer.level", 0.65);
    pad_env(f, 0.004, 0.5, 0.25, 0.9);
    f.set("layer.send_rev", 0.4);
    let t = p.add_layer("Ticking Modals");
    t.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 1.0)
        .set("layer.level", 0.4);
    pad_env(t, 0.001, 0.3, 0.0, 0.5);
    t.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 14 (Iter 59)

fn velvet_pad() -> Preset {
    let mut p = base(
        "Velvet Pad",
        "Pad",
        "Triangle/sine velvet with slow chorus breathing; softest landing in the library.",
    );
    hall(&mut p, 9.0, 0.8, 0.4);
    p.set("chorus.return", 0.4).set("master.gain", 0.300);
    let l = p.add_layer("Velvet");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 7.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 1400.0)
        .set("f1.res", 0.15);
    pad_env(l, 3.0, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.08);
    l.modulate("lfo1", "f1.cutoff", 0.08)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn string_machine_drone() -> Preset {
    let mut p = base(
        "String Machine Drone",
        "Drone",
        "Ensemble saw cluster through formant glow; 70s string machine haunting the present.",
    );
    hall(&mut p, 8.0, 0.75, 0.45);
    p.set("chorus.return", 0.5).set("master.gain", 0.450);
    let l = p.add_layer("String Machine");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 2.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.35)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.6)
        .set("f1.res", 0.4)
        .set("f1.cutoff", 2600.0);
    pad_env(l, 2.5, 1.0, 0.95, 5.0);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.4)
        .set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.vowel", 0.15)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn dub_techno_bass() -> Preset {
    let mut p = base(
        "Dub Techno Bass",
        "Bass",
        "Offbeat pulse-sequenced sub stabs with dubby delay; warehouse weight, film restraint.",
    );
    hall(&mut p, 2.5, 0.3, 0.6);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("arp.steps", 8.0)
        .set("master.bpm", 128.0)
        .set("width.bass_mono", 180.0)
        .set("master.gain", 0.500);
    for (i, v) in [0.4, 1.0, 0.45, 0.85, 0.4, 1.0, 0.5, 0.9]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "pingpong")
        .set("dly.feedback", 0.42)
        .set("dly.return", 0.38);
    let l = p.add_layer("Techno Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.45)
        .set("a.sub", 0.5)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.3)
        .set("f1.env", 1.2);
    pad_env(l, 0.003, 0.18, 0.0, 0.2);
    l.set("layer.send_dly", 0.4).set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

fn hydra_braam() -> Preset {
    let mut p = base(
        "Hydra Braam",
        "Braam",
        "Three braam stacks a fifth apart (layer transposes) — cut off one head, two more detune.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.430);
    let mk = |p: &mut Preset, name: &str, transpose: f32, level: f32| {
        let l = p.add_layer(name);
        l.set("osc.uni", 4.0)
            .set("osc.detune", 20.0)
            .set("a.level2", 0.6)
            .set("a.wave2", 1.0)
            .set("a.semi2", -12.0)
            .set("a.sub", 0.5)
            .set("layer.transpose", transpose)
            .set("layer.level", level);
        l.choose("f1.type", "ladder_lp24")
            .set("f1.cutoff", 420.0)
            .set("f1.res", 0.4)
            .set("f1.drive", 0.5)
            .set("f1.env", 4.0)
            .set("f1.vel", 1.0);
        pad_env(l, 0.05, 2.0, 0.7, 2.5);
        l.set("layer.send_rev", 0.35);
    };
    mk(&mut p, "Hydra Root", 0.0, 0.8);
    mk(&mut p, "Hydra Fifth", 7.0, 0.55);
    mk(&mut p, "Hydra Octave", 12.0, 0.45);
    macros(&mut p);
    p
}

fn comet_impact() -> Preset {
    let mut p = base(
        "Comet Impact",
        "Impact",
        "Whoosh pass crashing into sub-drop and glass spray; orbital strike, low register.",
    );
    hall(&mut p, 5.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let w = p.add_layer("Comet Whoosh");
    w.choose("osc.mode", "cinematic")
        .choose("cine.kind", "whoosh")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.6)
        .set("cine.span", 60.0)
        .set("layer.level", 0.7);
    pad_env(w, 0.01, 1.0, 1.0, 1.5);
    w.set("layer.send_rev", 0.4);
    let d = p.add_layer("Comet Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.0)
        .set("cine.span", 36.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    let g = p.add_layer("Ice Spray");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 10.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 5.0)
        .set("layer.level", 0.5);
    pad_env(g, 0.002, 1.5, 0.1, 3.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn elevator_riser() -> Preset {
    let mut p = base(
        "Elevator Riser",
        "Riser",
        "Sine glissando elevator over a soft riser floor; going up, penthouse pending.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("master.gain", 0.470);
    let c = p.add_layer("Riser Floor");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.35)
        .set("cine.noise", 0.45)
        .set("cine.span", 36.0)
        .set("layer.level", 0.55);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Elevator Sine");
    s.set("a.wave1", 3.0).set("layer.level", 0.35);
    pad_env(s, 5.5, 1.0, 0.92, 2.0);
    s.set("e2.a", 5.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 1.0);
    macros(&mut p);
    p
}

fn viola_section() -> Preset {
    let mut p = base(
        "Viola Section",
        "Strings",
        "Bowed viola section, inner-voice warmth with section drift; the middle of the orchestra.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Violas");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.14)
        .set("phy.bright", 0.45)
        .set("phy.pressure", 0.46)
        .set("phy.speed", 0.5)
        .set("osc.uni", 4.0)
        .set("osc.detune", 8.0)
        .set("layer.drift", 0.3)
        .set("layer.level", 1.0);
    pad_env(l, 0.9, 0.7, 0.96, 2.5);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.7)
        .set("lfo1.fade", 1.4);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28);
    macros(&mut p);
    p
}

fn bottle_percussion() -> Preset {
    let mut p = base(
        "Bottle Percussion",
        "Percussion",
        "Blown-bottle FM pings with modal ticks, pulsed festival rhythm; glass orchestra, pocket size.",
    );
    hall(&mut p, 3.5, 0.5, 0.35);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.35)
        .set("arp.steps", 8.0)
        .set("master.bpm", 120.0)
        .set("master.gain", 0.490);
    for (i, v) in [1.0, 0.4, 0.75, 0.5, 0.95, 0.45, 0.8, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let f = p.add_layer("Bottle FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 2.0)
        .set("fm.ratio4", 3.01)
        .set("fm.level2", 0.3)
        .set("fm.level4", 0.12)
        .set("fm.dec2", 1.0)
        .set("fm.sus2", 0.1)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.7);
    pad_env(f, 0.002, 0.6, 0.05, 1.0);
    f.set("layer.send_rev", 0.4);
    let m = p.add_layer("Bottle Ticks");
    m.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 3.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 1.2)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.45);
    pad_env(m, 0.001, 0.4, 0.0, 0.6);
    m.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn ice_bells() -> Preset {
    let mut p = base(
        "Ice Bells",
        "Bell",
        "Additive bell spectrum at altitude with shimmer; icicles deciding to fall.",
    );
    hall(&mut p, 9.0, 0.8, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.850);
    let a = p.add_layer("Ice Additive");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "bell")
        .set("add.partials", 32.0)
        .set("add.tilt", 0.5)
        .set("add.decay", 0.7)
        .set("add.time", 2.5)
        .set("add.stretch", 0.0002)
        .set("layer.level", 0.85);
    pad_env(a, 0.002, 1.5, 0.1, 3.0);
    a.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn countdown_tension() -> Preset {
    let mut p = base(
        "Countdown Tension",
        "Tension",
        "Ticking modal clock over a rising cine tension bed; T-minus, hold for launch.",
    );
    hall(&mut p, 4.0, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 150.0)
        .set("master.gain", 0.460);
    for (i, v) in [0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0, 1.0]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Clock Ticks");
    t.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 0.7)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.65);
    pad_env(t, 0.001, 0.25, 0.0, 0.5);
    t.set("layer.send_rev", 0.3);
    let c = p.add_layer("Countdown Bed");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.tone", 0.3)
        .set("cine.noise", 0.45)
        .set("cine.span", 36.0)
        .set("layer.level", 0.5);
    pad_env(c, 0.01, 1.0, 1.0, 1.5);
    c.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn ashen_choir() -> Preset {
    let mut p = base(
        "Ashen Choir",
        "Dark Ambient",
        "Formant choir through granular ash noise world; voices after the fire, still singing.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("master.gain", 0.460);
    let l = p.add_layer("Ashen Voices");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.4)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 2400.0);
    pad_env(l, 3.5, 1.0, 0.95, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.06)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.35)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn blockbuster_score() -> Preset {
    let mut p = base(
        "Blockbuster Score",
        "Hybrid",
        "The full stack: pulse strings + choir swell + braam floor + sub; one patch, whole trailer.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 118.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.75, 0.55, 0.92, 0.55, 0.8, 0.65]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 13.0)
        .set("layer.level", 0.7);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1700.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.6)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.0, 0.2);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Trailer Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.4)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.3)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4200.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Trailer Braam Floor");
    b.set("osc.uni", 5.0)
        .set("osc.detune", 24.0)
        .set("a.sub", 0.55)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.45)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.8);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.5)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let u = p.add_layer("Trailer Sub");
    u.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(u, 0.02, 0.6, 0.85, 1.2);
    u.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 15 (Iter 61)

fn glasshouse_pad() -> Preset {
    let mut p = base(
        "Glasshouse Pad",
        "Pad",
        "Additive bell spectrum swelling slowly under glass reverb; a conservatory at dawn.",
    );
    hall(&mut p, 11.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.25).set("master.gain", 0.700);
    let a = p.add_layer("Glasshouse");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "bell")
        .set("add.partials", 40.0)
        .set("add.tilt", 0.55)
        .set("add.ripple", 0.5)
        .set("add.ripple_rate", 0.12)
        .set("add.decay", 0.15)
        .set("add.time", 6.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 7.0)
        .set("layer.level", 0.85);
    pad_env(a, 3.5, 1.5, 0.9, 5.0);
    a.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.07);
    a.modulate("lfo1", "add.ripple", 0.25);
    macros(&mut p);
    p
}

fn engine_drone() -> Preset {
    let mut p = base(
        "Engine Drone",
        "Drone",
        "Saw cluster engine over pulsing sub; idle machinery, torque at rest.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Engine");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 17.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.2)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.4);
    pad_env(l, 1.8, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.2)
        .modulate("modwheel", "f1.drive", 0.35);
    let s = p.add_layer("Idle Sub");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.3)
        .set("trem.depth", 0.4);
    pad_env(s, 1.8, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Bass",
        "Bass",
        "Sine sub through diode fuzz for small-speaker harmonics; tiny speakers, huge intent.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.55)
        .set("sat.mix", 0.7)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.6)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.2)
        .set("f1.env", 1.0)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn valkyrie_braam() -> Preset {
    let mut p = base(
        "Valkyrie Braam",
        "Braam",
        "Bright high-vowel formant braam stack; ride of the synthesizers.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.620);
    let l = p.add_layer("Valkyrie Stack");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 15.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.45);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.gender", 0.25)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 5200.0);
    pad_env(l, 0.2, 0.9, 0.93, 2.2);
    l.set("layer.send_rev", 0.5)
        .set("lfo1.rate", 0.12)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn meteor_shower_impact() -> Preset {
    let mut p = base(
        "Meteor Shower Impact",
        "Impact",
        "Glass meteor cluster raining into a sub-drop crater; bring an umbrella made of bass.",
    );
    hall(&mut p, 5.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let w = p.add_layer("Meteor Whoosh");
    w.choose("osc.mode", "cinematic")
        .choose("cine.kind", "whoosh")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.6)
        .set("cine.span", 60.0)
        .set("layer.level", 0.65);
    pad_env(w, 0.01, 1.0, 1.0, 1.5);
    w.set("layer.send_rev", 0.4);
    let d = p.add_layer("Crater Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.35);
    let g = p.add_layer("Meteor Glass");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 14.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.55);
    pad_env(g, 0.002, 2.0, 0.1, 4.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn launch_riser() -> Preset {
    let mut p = base(
        "Launch Riser",
        "Riser",
        "Four-bar beats-synced riser with a sub sine climbing under it; T-minus four bars.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("master.bpm", 120.0)
        .set("width.bass_mono", 110.0)
        .set("master.gain", 0.470);
    let c = p.add_layer("Launch Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.6)
        .set("cine.span", 48.0)
        .set("layer.level", 0.65);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Launch Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.7);
    pad_env(s, 7.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 7.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.3);
    s.modulate("env2", "osc.pitch", 0.75);
    macros(&mut p);
    p
}

fn cello_pizz_solo() -> Preset {
    let mut p = base(
        "Cello Pizz Solo",
        "Strings",
        "Solo Karplus cello pizzicato an octave down, long ring and woody attack.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Cello Pizz");
    l.choose("osc.mode", "string")
        .set("phy.decay", 2.5)
        .set("phy.damp", 0.4)
        .set("phy.bright", 0.5)
        .set("phy.pos", 0.16)
        .set("layer.transpose", -12.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.6);
    l.set("layer.send_rev", 0.4).set("layer.vel_sens", 0.7);
    l.modulate("velocity", "phy.bright", 0.35);
    macros(&mut p);
    p
}

fn hand_drum_percussion() -> Preset {
    let mut p = base(
        "Hand Drum Percussion",
        "Percussion",
        "Hand-played modal tube + skin thump pulse pattern; rhythm from palms, not machines.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 116.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, v) in [1.0, 0.4, 0.75, 0.45, 0.92, 0.5, 0.8, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Hand Tube");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 4.0)
        .set("md.strike", 0.88)
        .set("phy.decay", 2.5)
        .set("layer.level", 0.85);
    pad_env(t, 0.002, 0.7, 0.06, 1.0);
    t.set("layer.send_rev", 0.35);
    let k = p.add_layer("Hand Skin");
    k.choose("osc.mode", "string")
        .set("phy.decay", 1.0)
        .set("phy.damp", 0.55)
        .set("phy.bright", 0.45)
        .set("phy.pos", 0.4)
        .set("layer.level", 0.55);
    pad_env(k, 0.001, 1.0, 1.0, 0.4);
    k.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn music_box_bell() -> Preset {
    let mut p = base(
        "Music Box Bell",
        "Bell",
        "FM music-box voice two octaves up over a soft sine fundamental; clockwork lullaby.",
    );
    hall(&mut p, 7.0, 0.75, 0.3);
    p.set("master.gain", 0.470);
    let f = p.add_layer("Music Box FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.45)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 1.8)
        .set("fm.sus2", 0.12)
        .set("layer.transpose", 24.0)
        .set("layer.level", 0.75);
    pad_env(f, 0.002, 1.4, 0.08, 2.5);
    f.set("layer.send_rev", 0.5);
    let s = p.add_layer("Box Fundamental");
    s.set("a.wave1", 3.0).set("layer.level", 0.4);
    pad_env(s, 0.002, 1.2, 0.1, 2.0);
    s.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn klaxon_drill_tension() -> Preset {
    let mut p = base(
        "Klaxon Drill Tension",
        "Tension",
        "Pulsed formant klaxon over resonant noise drill; the factory floor at shift change.",
    );
    hall(&mut p, 3.5, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 5.0)
        .set("arp.gate", 0.65)
        .set("arp.steps", 4.0)
        .set("master.bpm", 128.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Drill Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.6)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 12.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.4)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3400.0);
    pad_env(l, 0.008, 0.18, 0.0, 0.25);
    l.set("layer.send_rev", 0.3)
        .set("lfo1.rate", 0.5)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "osc.pitch", 0.03);
    let n = p.add_layer("Drill Noise");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.4)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.4);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 2800.0)
        .set("f1.res", 0.6);
    pad_env(n, 0.005, 0.3, 0.0, 0.3);
    n.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn deep_sea() -> Preset {
    let mut p = base(
        "Deep Sea",
        "Dark Ambient",
        "Blown trench drone under slow noise current grains; pressure builds in the dark.",
    );
    hall(&mut p, 12.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.460);
    let t = p.add_layer("Trench Blown");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.35)
        .set("phy.speed", 0.35)
        .set("phy.noise", 0.4)
        .set("phy.bright", 0.3)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.8);
    pad_env(t, 3.5, 1.0, 1.0, 6.0);
    t.set("layer.send_rev", 0.55).set("lfo1.rate", 0.05);
    t.modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    let g = p.add_layer("Current Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 380.0)
        .set("gr.density", 12.0)
        .set("gr.pos_jit", 0.3)
        .set("gr.pitch", -12.0)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.02)
        .set("layer.level", 0.7);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 650.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.5).set("lfo2.rate", 0.04);
    g.modulate("lfo2", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn heist_two_score() -> Preset {
    let mut p = base(
        "Heist Two Score",
        "Hybrid",
        "Upward FM bell arpeggio over pulsing strings and sub; the crew moves, second time lucky.",
    );
    hall(&mut p, 5.0, 0.65, 0.4);
    p.choose("arp.mode_on", "arp")
        .choose("arp.pattern", "up")
        .set("arp.rate", 3.0)
        .set("arp.octaves", 2.0)
        .set("arp.gate", 0.6)
        .set("master.bpm", 122.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.300);
    let f = p.add_layer("Heist Bells Arp");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.45)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 1.8)
        .set("fm.sus2", 0.15)
        .set("layer.level", 0.6);
    pad_env(f, 0.003, 0.5, 0.25, 1.0);
    f.set("layer.send_rev", 0.45).set("layer.send_dly", 0.3);
    let s = p.add_layer("Heist Strings");
    s.set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.level", 0.6);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.15)
        .set("f1.env", 1.5)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.35, 0.8);
    s.set("layer.send_rev", 0.35);
    let u = p.add_layer("Heist Sub");
    u.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(u, 0.02, 0.6, 0.85, 1.2);
    u.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 16 (Iter 63)

fn ember_pad() -> Preset {
    let mut p = base(
        "Ember Pad",
        "Pad",
        "Warm saw/triangle glow over sub sine; dying firelight, still warm.",
    );
    hall(&mut p, 9.0, 0.8, 0.45);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Ember");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.65)
        .set("a.wave2", 0.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1100.0)
        .set("f1.res", 0.2)
        .set("f1.drive", 0.25);
    pad_env(l, 2.6, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.55).set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.1)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let s = p.add_layer("Ember Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.4);
    pad_env(s, 2.6, 1.2, 0.9, 4.5);
    s.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn beacon_drone() -> Preset {
    let mut p = base(
        "Beacon Drone",
        "Drone",
        "Pulsing sine stack rotating slowly (drift+pan); lighthouse breath in fog.",
    );
    hall(&mut p, 10.0, 0.85, 0.4);
    p.set("master.gain", 0.360);
    let l = p.add_layer("Beacon");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("a.sub", 0.7)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("trem.rate", 0.14)
        .set("trem.depth", 0.4)
        .set("layer.level", 0.9);
    pad_env(l, 3.0, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.55)
        .set("layer.drift", 0.35)
        .set("lfo1.rate", 0.05);
    l.modulate("lfo1", "osc.pitch", 0.01);
    macros(&mut p);
    p
}

fn reese_two_bass() -> Preset {
    let mut p = base(
        "Reese Two",
        "Bass",
        "Deeper PWM Reese: square stack at 0.3 duty, sub anchor, slow filter menace.",
    );
    hall(&mut p, 2.0, 0.2, 0.65);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.4)
        .set("sat.mix", 0.65)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("width.bass_mono", 120.0)
        .set("master.gain", 0.700);
    let l = p.add_layer("Reese Two");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.3)
        .set("osc.uni", 5.0)
        .set("osc.detune", 24.0)
        .set("a.level2", 0.85)
        .set("a.wave2", 0.0)
        .set("a.semi2", 0.0)
        .set("a.sub", 0.85);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.55)
        .set("f1.env", 2.5)
        .set("f1.vel", 0.9);
    pad_env(l, 0.008, 0.6, 0.88, 1.0);
    l.set("e2.a", 0.01)
        .set("e2.d", 0.5)
        .set("e2.s", 0.4)
        .set("lfo1.rate", 0.11)
        .set("layer.send_rev", 0.12);
    l.modulate("lfo1", "f1.cutoff", 0.08)
        .modulate("env2", "osc.detune", 0.12)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn citadel_braam() -> Preset {
    let mut p = base(
        "Citadel Braam",
        "Braam",
        "Majestic formant+saw citadel stack with slow crown swell; banners and stone.",
    );
    hall(&mut p, 7.0, 0.7, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Citadel");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 13.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.45);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.7)
        .set("f1.gender", 0.0)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 3400.0);
    pad_env(l, 0.5, 0.8, 0.94, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.18)
        .modulate("modwheel", "f1.cutoff", 0.25);
    macros(&mut p);
    p
}

fn avalanche_impact() -> Preset {
    let mut p = base(
        "Avalanche Impact",
        "Impact",
        "Brown-noise avalanche rolling into boom and sub-drop; the mountain lets go.",
    );
    hall(&mut p, 6.0, 0.7, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Avalanche Noise");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.9)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.75);
    n.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 2500.0)
        .set("f1.env", 1.5)
        .set("f1.vel", 0.8);
    pad_env(n, 0.01, 2.5, 0.7, 3.0);
    n.set("layer.send_rev", 0.4);
    let d = p.add_layer("Avalanche Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 4.0)
        .set("cine.span", 42.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.35);
    let b = p.add_layer("Avalanche Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.4)
        .set("layer.level", 0.7);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn stairwell_riser() -> Preset {
    let mut p = base(
        "Stairwell Riser",
        "Riser",
        "Stepped additive climbs echoing in a stairwell over a beats riser; floors passing.",
    );
    hall(&mut p, 7.0, 0.75, 0.4);
    p.set("master.bpm", 120.0).set("master.gain", 0.470);
    let c = p.add_layer("Stair Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.55)
        .set("cine.span", 48.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.5);
    let a = p.add_layer("Step Glass");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 30.0)
        .set("add.tilt", 0.5)
        .set("add.ripple", 0.8)
        .set("add.ripple_rate", 0.5)
        .set("layer.level", 0.45);
    pad_env(a, 0.3, 0.4, 0.0, 0.4);
    a.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn octave_strings() -> Preset {
    let mut p = base(
        "Octave Strings",
        "Strings",
        "Bowed strings doubled at the octave (layer +12 sine shimmer); section breadth, solo edge.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("master.gain", 0.480);
    let b = p.add_layer("Bowed Octaves");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("phy.pos", 0.15)
        .set("phy.bright", 0.5)
        .set("osc.uni", 3.0)
        .set("osc.detune", 6.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.7, 0.7, 0.96, 2.5);
    b.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.8)
        .set("lfo1.fade", 1.3);
    b.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.28);
    let s = p.add_layer("Octave Shimmer");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 0.7, 0.7, 0.9, 2.5);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn iron_drum_percussion() -> Preset {
    let mut p = base(
        "Iron Drum Percussion",
        "Percussion",
        "Modal plate drum pulse with tube underlay; forge rhythm for the war council.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("arp.steps", 8.0)
        .set("master.bpm", 120.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.480);
    for (i, v) in [1.0, 0.45, 0.8, 0.5, 0.95, 0.5, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let a = p.add_layer("Iron Plate");
    a.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 8.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 3.5)
        .set("layer.level", 0.8);
    pad_env(a, 0.002, 0.9, 0.08, 1.5);
    a.set("layer.send_rev", 0.4);
    let t = p.add_layer("Iron Tube");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 4.0)
        .set("md.strike", 0.85)
        .set("phy.decay", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    pad_env(t, 0.002, 0.8, 0.05, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn bronze_bell() -> Preset {
    let mut p = base(
        "Bronze Bell",
        "Bell",
        "Deep modal bell set with FM crown; swung slowly over the river town.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Bronze");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 16.0)
        .set("md.strike", 0.88)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Bronze Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.4)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.5)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn broadcast_tension() -> Preset {
    let mut p = base(
        "Broadcast Tension",
        "Tension",
        "Pulsed ticking modals under a formant news-room cluster; deadline at six.",
    );
    hall(&mut p, 3.5, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 156.0)
        .set("master.gain", 0.450);
    for (i, v) in [0.85, 0.9, 0.8, 0.95, 0.85, 0.9, 0.8, 1.0]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Studio Ticks");
    t.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 0.7)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.6);
    pad_env(t, 0.001, 0.3, 0.0, 0.5);
    t.set("layer.send_rev", 0.3);
    let c = p.add_layer("News Cluster");
    c.set("a.wave1", 1.0)
        .set("a.pw", 0.35)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 0.8)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 3200.0);
    pad_env(c, 0.01, 0.18, 0.0, 0.3);
    c.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn midnight_rain() -> Preset {
    let mut p = base(
        "Midnight Rain",
        "Dark Ambient",
        "Pitched-down granular rain over a formant sub groan; insomnia weather.",
    );
    hall(&mut p, 10.0, 0.85, 0.45);
    p.set("master.gain", 0.460);
    let g = p.add_layer("Rain Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 140.0)
        .set("gr.density", 45.0)
        .set("gr.pos_jit", 0.45)
        .set("gr.pitch", -7.0)
        .set("gr.pitch_jit", 0.15)
        .set("gr.spread", 0.8)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 1100.0);
    pad_env(g, 2.5, 1.0, 1.0, 4.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.06);
    g.modulate("lfo1", "f1.cutoff", 0.3);
    let s = p.add_layer("Rain Groan");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("a.sub", 0.6)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 3.3)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 750.0);
    pad_env(s, 2.5, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn final_trailer_score() -> Preset {
    let mut p = base(
        "Final Trailer Score",
        "Hybrid",
        "The escalated stack: pulse strings → choir → CC1 braam → impact crown; sequel energy.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    let s = p.add_layer("Final Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.7);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1700.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.6)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.35, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Final Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.3)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4000.0);
    pad_env(c, 2.0, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Final Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.4)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.42)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Final Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.65)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 17 (Iter 65)

fn strata_pad() -> Preset {
    let mut p = base(
        "Strata Pad",
        "Pad",
        "Layered additive strata: glass spectrum over sine bedrock, geological calm.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.380);
    let a = p.add_layer("Glass Strata");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 44.0)
        .set("add.tilt", 0.65)
        .set("add.ripple", 0.6)
        .set("add.ripple_rate", 0.1)
        .set("add.stretch", 0.0003)
        .set("osc.uni", 2.0)
        .set("osc.detune", 6.0)
        .set("layer.level", 0.85);
    pad_env(a, 3.2, 1.5, 0.9, 5.0);
    a.set("layer.send_rev", 0.6).set("layer.send_cho", 0.25);
    let s = p.add_layer("Bedrock Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.45);
    pad_env(s, 3.2, 1.5, 0.9, 5.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn abyss_choir_drone() -> Preset {
    let mut p = base(
        "Abyss Choir Drone",
        "Drone",
        "Sub formant choir (vowel 3.9) over sine bedrock; voices from the trench.",
    );
    hall(&mut p, 12.0, 0.85, 0.55);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.850);
    let l = p.add_layer("Abyss Choir");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 6.0)
        .set("a.sub", 0.65)
        .set("layer.transpose", -12.0)
        .set("layer.drift", 0.2);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 3.9)
        .set("f1.gender", -0.3)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 1500.0);
    pad_env(l, 4.0, 1.0, 1.0, 6.0);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.35);
    macros(&mut p);
    p
}

fn grind_bass() -> Preset {
    let mut p = base(
        "Grind Bass",
        "Bass",
        "FM growl bass with feedback bite over sub sine; teeth, grinding.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.4)
        .set("sat.mix", 0.65)
        .set("width.bass_mono", 130.0)
        .set("master.gain", 0.490);
    let f = p.add_layer("FM Grind");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.0)
        .set("fm.ratio4", 3.0)
        .set("fm.level2", 0.85)
        .set("fm.level3", 0.5)
        .set("fm.level4", 0.3)
        .set("fm.fb", 0.4)
        .set("fm.dec2", 1.5)
        .set("fm.sus2", 0.7)
        .set("fm.dec3", 0.8)
        .set("fm.sus3", 0.4)
        .set("fm.dec4", 0.4)
        .set("fm.sus4", 0.2)
        .set("layer.level", 0.9);
    f.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.35)
        .set("f1.env", 2.0);
    pad_env(f, 0.006, 0.5, 0.88, 0.9);
    f.set("layer.send_rev", 0.15);
    f.modulate("velocity", "fm.level2", 0.25)
        .modulate("modwheel", "fm.fb", 0.2);
    let s = p.add_layer("Grind Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(s, 0.006, 0.5, 0.85, 0.9);
    s.set("layer.send_rev", 0.1);
    macros(&mut p);
    p
}

fn titan_braam() -> Preset {
    let mut p = base(
        "Titan Braam",
        "Braam",
        "Eight-voice saw titan stack + braam generator underneath; the mountain moves.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    let l = p.add_layer("Titan Stack");
    l.set("osc.uni", 8.0)
        .set("osc.detune", 32.0)
        .set("a.level2", 0.85)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 320.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.6)
        .set("f1.env", 4.5)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.5, 0.65, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.28)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.65)
        .set("cine.drive", 0.55)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_impact() -> Preset {
    let mut p = base(
        "Fissure Impact",
        "Impact",
        "Cracking noise fissure splitting into sub-drop; the ice sheet gives way.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Fissure Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3000.0)
        .set("f1.res", 0.5)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.4);
    let d = p.add_layer("Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_riser() -> Preset {
    let mut p = base(
        "Altitude Riser",
        "Riser",
        "Glass additive climb over cinematic riser; cabin pressure dropping, sky rising.",
    );
    hall(&mut p, 7.0, 0.75, 0.35);
    p.set("rev.shimmer", 0.25).set("master.gain", 1.200);
    let c = p.add_layer("Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.55)
        .set("cine.span", 54.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.5);
    let a = p.add_layer("Altitude Glass");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "glass")
        .set("add.partials", 36.0)
        .set("add.tilt", 0.5)
        .set("add.ripple", 0.7)
        .set("add.ripple_rate", 0.35)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.45);
    pad_env(a, 6.5, 1.0, 0.9, 2.5);
    a.set("layer.send_rev", 0.6);
    macros(&mut p);
    p
}

fn bass_section() -> Preset {
    let mut p = base(
        "Bass Section",
        "Strings",
        "Bowed double-bass section two octaves down; the floorboards hum along.",
    );
    hall(&mut p, 4.5, 0.6, 0.5);
    p.set("width.bass_mono", 140.0).set("master.gain", 0.480);
    let l = p.add_layer("Basses");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.52)
        .set("phy.speed", 0.48)
        .set("phy.pos", 0.12)
        .set("phy.bright", 0.38)
        .set("osc.uni", 4.0)
        .set("osc.detune", 6.0)
        .set("layer.transpose", -24.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.9, 0.7, 0.97, 2.5);
    l.set("layer.send_rev", 0.4)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.4);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28);
    macros(&mut p);
    p
}

fn shaman_drum() -> Preset {
    let mut p = base(
        "Shaman Drum",
        "Percussion",
        "Ceremonial modal tube + skin pulse procession; heartbeat of the ritual.",
    );
    hall(&mut p, 4.0, 0.55, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.6)
        .set("arp.steps", 4.0)
        .set("master.bpm", 100.0)
        .set("width.bass_mono", 150.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 3.0)
        .set("comp.makeup", 2.0)
        .set("master.gain", 0.490);
    for (i, v) in [1.0, 0.75, 0.9, 0.8].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Shaman Tube");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 4.0)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 1.0, 0.08, 1.8);
    t.set("layer.send_rev", 0.4);
    let k = p.add_layer("Shaman Skin");
    k.choose("osc.mode", "string")
        .set("phy.decay", 1.4)
        .set("phy.damp", 0.6)
        .set("phy.bright", 0.4)
        .set("phy.pos", 0.35)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(k, 0.001, 1.0, 1.0, 0.6);
    k.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn windchime_bell() -> Preset {
    let mut p = base(
        "Windchime Bell",
        "Bell",
        "Sparse modal glass windchimes with delay wander; porch music, intermittent.",
    );
    hall(&mut p, 10.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.35)
        .set("dly.sync", 7.0)
        .choose("dly.mode", "stereo")
        .set("dly.feedback", 0.38)
        .set("dly.return", 0.3)
        .set("master.gain", 0.460);
    let g = p.add_layer("Windchimes");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 10.0)
        .set("md.strike", 0.8)
        .set("md.stretch", 0.04)
        .set("phy.decay", 7.0)
        .set("layer.level", 0.8);
    pad_env(g, 0.003, 1.6, 0.1, 3.5);
    g.set("layer.send_rev", 0.55).set("layer.send_dly", 0.35);
    macros(&mut p);
    p
}

fn perimeter_tension() -> Preset {
    let mut p = base(
        "Perimeter Tension",
        "Tension",
        "Pulsed formant cluster over sub fence hum; something is patrolling the wire.",
    );
    hall(&mut p, 4.0, 0.45, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.65)
        .set("arp.steps", 4.0)
        .set("master.bpm", 112.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.280);
    for (i, v) in [1.0, 0.8, 0.95, 0.85].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Perimeter Cluster");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.38)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.9)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 3000.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.4)
        .set("lfo1.rate", 0.3)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.25);
    let s = p.add_layer("Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 0.9)
        .set("trem.depth", 0.35);
    pad_env(s, 0.02, 0.5, 0.9, 1.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn ashfall_dark() -> Preset {
    let mut p = base(
        "Ashfall Dark",
        "Dark Ambient",
        "Falling granular ash over a formant drone; the sky is grey and staying.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("master.gain", 0.460);
    let g = p.add_layer("Ashfall Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 240.0)
        .set("gr.density", 26.0)
        .set("gr.pos_jit", 0.4)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.75)
        .set("gr.scan", 0.02)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 800.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.05);
    g.modulate("lfo1", "f1.cutoff", 0.35);
    let s = p.add_layer("Ash Drone");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 5.0)
        .set("a.sub", 0.6)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 3.5)
        .set("f1.res", 0.55)
        .set("f1.cutoff", 900.0);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn blockbuster_two() -> Preset {
    let mut p = base(
        "Blockbuster Two",
        "Hybrid",
        "Sequel energy: pulse strings + choir + CC1 braam + impact crown, bigger dynamics window.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 122.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.75, 0.55, 0.92, 0.55, 0.8, 0.65]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Sequel Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 13.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.6)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Sequel Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.2)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4000.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Sequel Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 27.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.55)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.4)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.42)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Sequel Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.65)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 18 (Iter 68)

fn twilight_pad() -> Preset {
    let mut p = base(
        "Twilight Pad",
        "Pad",
        "Triangle formant pad at day's end; vowels darkening as light fails.",
    );
    hall(&mut p, 10.0, 0.85, 0.45);
    p.set("master.gain", 0.460);
    let l = p.add_layer("Twilight");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 0.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.25);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.6)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 3000.0);
    pad_env(l, 3.0, 1.2, 0.9, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.07)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.3)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn diesel_drone() -> Preset {
    let mut p = base(
        "Diesel Drone",
        "Drone",
        "Low saw cluster idling through ladder growl with pulsing sub; engine at rest, ready.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let l = p.add_layer("Diesel");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 19.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.25)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.4);
    pad_env(l, 1.8, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.2)
        .modulate("modwheel", "f1.drive", 0.35);
    let s = p.add_layer("Idle Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.2)
        .set("trem.depth", 0.45);
    pad_env(s, 1.8, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn breakbeat_bass() -> Preset {
    let mut p = base(
        "Breakbeat Bass",
        "Bass",
        "Pulse-sequenced hoover-ish bassline with transposed steps; jungle weight, film discipline.",
    );
    hall(&mut p, 2.5, 0.3, 0.55);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 140.0)
        .set("width.bass_mono", 160.0)
        .choose("sat.mode", "tube")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.6)
        .set("master.gain", 0.800);
    for (i, (v, t)) in [1.0f32, 0.6, 0.85, 0.55, 1.0, 0.65, 0.9, 0.7]
        .iter()
        .zip([0i8, 0, 12, 0, 10, 0, 12, 7].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let l = p.add_layer("Breakbeat Square");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.42)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.sub", 0.6)
        .set("osc.uni", 2.0)
        .set("osc.detune", 10.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 800.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.4)
        .set("f1.env", 2.5)
        .set("f1.vel", 0.9);
    pad_env(l, 0.003, 0.18, 0.0, 0.2);
    l.set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn warship_braam() -> Preset {
    let mut p = base(
        "Warship Braam",
        "Braam",
        "Dark saw titan stack with braam generator keel; grey water, grey sky, worse coming.",
    );
    hall(&mut p, 5.5, 0.65, 0.55);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Warship Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 24.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 340.0)
        .set("f1.res", 0.48)
        .set("f1.drive", 0.55)
        .set("f1.env", 4.2)
        .set("f1.vel", 1.0);
    pad_env(l, 0.06, 2.2, 0.68, 2.8);
    l.set("e2.a", 0.05)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.4);
    l.modulate("env2", "osc.detune", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Warship Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.55)
        .set("cine.drive", 0.55)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn quake_impact() -> Preset {
    let mut p = base(
        "Quake Impact",
        "Impact",
        "Boom + sub-drop + rolling brown rumble; the seismograph draws its own picture.",
    );
    hall(&mut p, 6.0, 0.7, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let b = p.add_layer("Quake Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.4)
        .set("layer.level", 0.85);
    pad_env(b, 0.01, 1.0, 1.0, 3.0);
    b.set("layer.send_rev", 0.45);
    let d = p.add_layer("Quake Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.8);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.35);
    let n = p.add_layer("Quake Rumble");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.8)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.55);
    n.choose("f1.type", "svf_lp").set("f1.cutoff", 200.0);
    pad_env(n, 0.01, 2.5, 0.7, 3.0);
    n.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn helium_riser() -> Preset {
    let mut p = base(
        "Helium Riser",
        "Riser",
        "Sine whistle glissando to the top of the range over a soft riser floor; lighter than air.",
    );
    hall(&mut p, 7.0, 0.75, 0.35);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Helium Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.35)
        .set("cine.noise", 0.45)
        .set("cine.span", 42.0)
        .set("layer.level", 0.55);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.5);
    let s = p.add_layer("Helium Whistle");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 24.0)
        .set("layer.level", 0.3);
    pad_env(s, 5.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 5.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.75);
    macros(&mut p);
    p
}

fn viola_pizz_solo() -> Preset {
    let mut p = base(
        "Viola Pizz Solo",
        "Strings",
        "Solo Karplus viola pizzicato, warm mid-pluck with long decay.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Pizz");
    l.choose("osc.mode", "string")
        .set("phy.decay", 2.0)
        .set("phy.damp", 0.45)
        .set("phy.bright", 0.55)
        .set("phy.pos", 0.2)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.5);
    l.set("layer.send_rev", 0.4).set("layer.vel_sens", 0.7);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn tom_percussion() -> Preset {
    let mut p = base(
        "Tom Percussion",
        "Percussion",
        "Pulsed modal toms descending by step transposes; the kit drives the scene.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 124.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, 0, -5, 0, -12, 0, -5, -7].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.5)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn dinner_chime() -> Preset {
    let mut p = base(
        "Dinner Chime",
        "Bell",
        "Delicate FM chime with modal glass answer; service is called, warmth included.",
    );
    hall(&mut p, 7.0, 0.75, 0.3);
    p.set("master.gain", 0.470);
    let f = p.add_layer("Dinner FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.42)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.0)
        .set("fm.sus2", 0.14)
        .set("layer.level", 0.8);
    pad_env(f, 0.002, 1.4, 0.1, 2.5);
    f.set("layer.send_rev", 0.5);
    let g = p.add_layer("Dinner Glass");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 6.0)
        .set("md.strike", 0.8)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.45);
    pad_env(g, 0.002, 1.5, 0.08, 3.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn siren_tension() -> Preset {
    let mut p = base(
        "Siren Tension",
        "Tension",
        "Slow formant siren sweep over sub pulse; the wail approaches, then passes.",
    );
    hall(&mut p, 5.0, 0.55, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 9.0)
        .set("arp.gate", 0.8)
        .set("arp.steps", 4.0)
        .set("master.bpm", 92.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.75, 0.95, 0.8].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Siren Formant");
    l.set("osc.uni", 3.0)
        .set("osc.detune", 11.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("layer.level", 0.8);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.8)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 3800.0);
    pad_env(l, 0.01, 0.4, 0.0, 0.6);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 0.25)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.35)
        .modulate("lfo1", "osc.pitch", 0.02);
    let s = p.add_layer("Siren Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.6);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn foghorn_dark() -> Preset {
    let mut p = base(
        "Foghorn Dark",
        "Dark Ambient",
        "Formant foghorn sub over blown harbor breath; visibility: none, mood: total.",
    );
    hall(&mut p, 10.0, 0.8, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let l = p.add_layer("Dark Foghorn");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.42)
        .set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.sub", 0.8)
        .set("layer.transpose", -12.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 3.7)
        .set("f1.gender", -0.2)
        .set("f1.res", 0.6)
        .set("f1.cutoff", 1100.0);
    pad_env(l, 3.0, 1.0, 1.0, 5.0);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let t = p.add_layer("Fog Breath");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.3)
        .set("phy.speed", 0.35)
        .set("phy.noise", 0.55)
        .set("phy.bright", 0.3)
        .set("layer.level", 0.45);
    pad_env(t, 3.0, 1.0, 1.0, 5.0);
    t.set("layer.send_rev", 0.45);
    t.modulate("modwheel", "phy.noise", 0.35);
    macros(&mut p);
    p
}

fn blockbuster_three() -> Preset {
    let mut p = base(
        "Blockbuster Three",
        "Hybrid",
        "Third-act stack: pulse strings + choir + CC1 braam + impact; the sequel escalates.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    let s = p.add_layer("Third Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1600.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Third Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.25)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4100.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Third Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 390.0)
        .set("f1.res", 0.43)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Third Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 19 (Iter 70)

fn mirage_pad() -> Preset {
    let mut p = base(
        "Mirage Pad",
        "Pad",
        "Sync wavetable morphing under shimmer; the oasis that moves when approached.",
    );
    hall(&mut p, 11.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.450);
    let w = p.add_layer("Mirage Sync");
    w.choose("osc.mode", "wavetable")
        .choose("wt.table", "sync")
        .set("wt.pos", 0.45)
        .set("osc.uni", 2.0)
        .set("osc.detune", 8.0);
    w.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 4000.0)
        .set("f1.res", 0.15);
    pad_env(w, 3.0, 1.2, 0.9, 4.5);
    w.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.25)
        .set("lfo1.rate", 0.07);
    w.modulate("lfo1", "wt.pos", 0.3)
        .modulate("modwheel", "wt.pos", 0.35);
    macros(&mut p);
    p
}

fn shipyard_drone() -> Preset {
    let mut p = base(
        "Shipyard Drone",
        "Drone",
        "Saw cluster over pulsing sub with pink-noise air; hulls being born, loudly.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Shipyard");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.3)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 480.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.35);
    pad_env(l, 1.8, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.3);
    let s = p.add_layer("Shipyard Sub");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.0)
        .set("trem.depth", 0.4);
    pad_env(s, 1.8, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn fretless_bass() -> Preset {
    let mut p = base(
        "Fretless Bass",
        "Bass",
        "Mono legato fretless: triangle/saw gliding between notes with mwah filter envelope.",
    );
    hall(&mut p, 2.5, 0.3, 0.5);
    p.choose("sat.mode", "tape")
        .set("sat.drive", 0.25)
        .set("sat.mix", 0.5)
        .set("width.bass_mono", 170.0)
        .set("master.gain", 0.510);
    let l = p.add_layer("Fretless");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.65)
        .set("a.wave2", 0.0)
        .set("a.sub", 0.55)
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.09);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 800.0)
        .set("f1.res", 0.25)
        .set("f1.drive", 0.2)
        .set("f1.env", 1.8)
        .set("f1.vel", 0.9);
    pad_env(l, 0.004, 0.35, 0.88, 0.5);
    l.set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.3)
        .modulate("velocity", "f1.cutoff", 0.15);
    macros(&mut p);
    p
}

fn bastion_braam() -> Preset {
    let mut p = base(
        "Bastion Braam",
        "Braam",
        "Ceremonial formant bastion stack with saw crown; the gates hold.",
    );
    hall(&mut p, 6.5, 0.7, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Bastion Stack");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 14.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.45);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.6)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 3600.0);
    pad_env(l, 0.4, 0.8, 0.93, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn comet_crash() -> Preset {
    let mut p = base(
        "Comet Crash",
        "Impact",
        "Downer plunge into impact and glass spray; orbital debris disposal, successful.",
    );
    hall(&mut p, 5.0, 0.65, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Comet Plunge");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "downer")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.5)
        .set("cine.noise", 0.6)
        .set("cine.span", 54.0)
        .set("layer.level", 0.65);
    pad_env(d, 0.01, 1.0, 1.0, 1.5);
    d.set("layer.send_rev", 0.45);
    let c = p.add_layer("Comet Hit");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.75)
        .set("layer.level", 0.85);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let g = p.add_layer("Comet Spray");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 5.0)
        .set("layer.level", 0.5);
    pad_env(g, 0.002, 1.5, 0.1, 3.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn trill_riser() -> Preset {
    let mut p = base(
        "Trill Riser",
        "Riser",
        "Tremolo-trilled sine climbing over a cinematic riser; excitement, quantified.",
    );
    hall(&mut p, 6.0, 0.7, 0.4);
    p.set("master.gain", 0.850);
    let c = p.add_layer("Trill Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Trill Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3)
        .set("trem.rate", 11.0)
        .set("trem.depth", 0.6);
    pad_env(s, 5.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 5.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.5);
    macros(&mut p);
    p
}

fn viola_pizz_section() -> Preset {
    let mut p = base(
        "Viola Pizz Section",
        "Strings",
        "Karplus viola pizzicato section, warm pluck choir for rhythm writing.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.set("master.gain", 0.490);
    let l = p.add_layer("Viola Pizz Section");
    l.choose("osc.mode", "string")
        .set("phy.decay", 1.6)
        .set("phy.damp", 0.5)
        .set("phy.bright", 0.5)
        .set("phy.pos", 0.18)
        .set("osc.uni", 3.0)
        .set("osc.detune", 5.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.4);
    l.set("layer.send_rev", 0.35).set("layer.vel_sens", 0.75);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn viola_pizz_choir() -> Preset {
    let mut p = base(
        "Viola Pizz Choir",
        "Strings",
        "Karplus viola pizzicato choir, brighter pluck edge and longer ring for rhythm writing.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.set("master.gain", 0.490);
    let l = p.add_layer("Viola Pizz Choir");
    l.choose("osc.mode", "string")
        .set("phy.decay", 1.8)
        .set("phy.damp", 0.45)
        .set("phy.bright", 0.62)
        .set("phy.pos", 0.16)
        .set("osc.uni", 3.0)
        .set("osc.detune", 7.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.5);
    l.set("layer.send_rev", 0.4).set("layer.vel_sens", 0.75);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn bongos_percussion() -> Preset {
    let mut p = base(
        "Bongos Percussion",
        "Percussion",
        "Modal tube bongos with skin accents, pulsed Latin pattern; fiesta, scored.",
    );
    hall(&mut p, 2.5, 0.4, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.35)
        .set("arp.steps", 8.0)
        .set("master.bpm", 128.0)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    for (i, v) in [1.0, 0.4, 0.8, 0.45, 0.95, 0.5, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Bongo Tubes");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 4.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 1.8)
        .set("layer.level", 0.85);
    pad_env(t, 0.002, 0.5, 0.05, 0.8);
    t.set("layer.send_rev", 0.3);
    let k = p.add_layer("Bongo Skin");
    k.choose("osc.mode", "string")
        .set("phy.decay", 0.9)
        .set("phy.damp", 0.5)
        .set("phy.bright", 0.55)
        .set("phy.pos", 0.3)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.5);
    pad_env(k, 0.001, 1.0, 1.0, 0.4);
    k.set("layer.send_rev", 0.3);
    macros(&mut p);
    p
}

fn temple_chime() -> Preset {
    let mut p = base(
        "Temple Chime",
        "Bell",
        "Struck modal bowl bell with FM overtone crown; morning ceremony, bronze and breath.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.470);
    let b = p.add_layer("Temple Bowl");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 12.0)
        .set("md.strike", 0.9)
        .set("md.bow", 0.3)
        .set("phy.decay", 16.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.16, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Temple Crown");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.4)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.2)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn klaxon_two_tension() -> Preset {
    let mut p = base(
        "Klaxon Two Tension",
        "Tension",
        "Second alarm: pulsed formant klaxon over sub drone; the warning escalates.",
    );
    hall(&mut p, 4.0, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 5.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 124.0)
        .set("master.gain", 0.340);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Klaxon Two");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.36)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("layer.transpose", 12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.3)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3300.0);
    pad_env(l, 0.01, 0.18, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.45)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3)
        .modulate("lfo1", "osc.pitch", 0.02);
    let s = p.add_layer("Klaxon Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.3, 0.0, 0.4);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn lava_field_dark() -> Preset {
    let mut p = base(
        "Lava Field Dark",
        "Dark Ambient",
        "Blown magma breath over granular ash fall; the field is still cooling.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let t = p.add_layer("Lava Breath");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.4)
        .set("phy.speed", 0.38)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.32)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.8);
    pad_env(t, 3.5, 1.0, 1.0, 6.0);
    t.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    t.modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    let g = p.add_layer("Lava Ash");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 300.0)
        .set("gr.density", 18.0)
        .set("gr.pos_jit", 0.35)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("layer.level", 0.7);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 700.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.5).set("lfo2.rate", 0.04);
    g.modulate("lfo2", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn blockbuster_four() -> Preset {
    let mut p = base(
        "Blockbuster Four",
        "Hybrid",
        "Fourth-act escalation: pulse strings + bells + choir + CC1 braam; save the explosion for last.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 124.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Fourth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Fourth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.35)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4050.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Fourth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 390.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let u = p.add_layer("Fourth Sub");
    u.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(u, 0.02, 0.6, 0.85, 1.2);
    u.set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 20 (Iter 72)

fn sunset_boulevard_pad() -> Preset {
    let mut p = base(
        "Sunset Boulevard Pad",
        "Pad",
        "Formant triangle pad crawling toward dusk; neon warmth, long shadows.",
    );
    hall(&mut p, 10.0, 0.85, 0.4);
    p.set("master.gain", 0.460);
    let l = p.add_layer("Sunset");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 11.0)
        .set("layer.drift", 0.25);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.2)
        .set("f1.res", 0.45)
        .set("f1.cutoff", 2800.0);
    pad_env(l, 3.0, 1.2, 0.9, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn harbor_fog_drone() -> Preset {
    let mut p = base(
        "Harbor Fog Drone",
        "Drone",
        "Blown foghorn breath over sub sine; visibility zero, mood complete.",
    );
    hall(&mut p, 10.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.460);
    let t = p.add_layer("Fog Breath");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.4)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.35)
        .set("layer.level", 0.8);
    pad_env(t, 3.0, 1.0, 1.0, 5.0);
    t.set("layer.send_rev", 0.55).set("lfo1.rate", 0.06);
    t.modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    let s = p.add_layer("Fog Sub");
    s.set("a.wave1", 3.0)
        .set("a.sub", 0.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn acid_two_bass() -> Preset {
    let mut p = base(
        "Acid Two Bass",
        "Bass",
        "Second-generation acid: legato ladder squelch with slower glide and fatter sub.",
    );
    hall(&mut p, 2.5, 0.3, 0.55);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.6)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Acid Two");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.75)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.42)
        .set("a.sub", 0.65)
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.09);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 520.0)
        .set("f1.res", 0.75)
        .set("f1.drive", 0.4)
        .set("f1.env", 3.5)
        .set("f1.vel", 1.0);
    pad_env(l, 0.003, 0.3, 0.8, 0.5);
    l.set("e2.a", 0.002)
        .set("e2.d", 0.18)
        .set("e2.s", 0.15)
        .set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.35)
        .modulate("velocity", "f1.res", 0.15);
    macros(&mut p);
    p
}

fn colossus_braam() -> Preset {
    let mut p = base(
        "Colossus Braam",
        "Braam",
        "Festival colossus stack: eight saws, braam generator keel, sub bedrock.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    let l = p.add_layer("Colossus Stack");
    l.set("osc.uni", 8.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.85)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 360.0)
        .set("f1.res", 0.48)
        .set("f1.drive", 0.55)
        .set("f1.env", 4.2)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.2, 0.68, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.27)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Colossus Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.6)
        .set("cine.drive", 0.55)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn cave_in_impact() -> Preset {
    let mut p = base(
        "Cave-In Impact",
        "Impact",
        "Brown-noise collapse into boom and sub-drop; the roof gives way, politely.",
    );
    hall(&mut p, 5.5, 0.7, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Cave Collapse");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "brown")
        .set("layer.level", 0.7);
    n.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 900.0)
        .set("f1.env", 1.8)
        .set("f1.vel", 0.7);
    pad_env(n, 0.01, 2.2, 0.6, 3.0);
    n.set("layer.send_rev", 0.4);
    let b = p.add_layer("Cave Boom");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "boom")
        .set("cine.len", 5.0)
        .set("cine.tone", 0.38)
        .set("layer.level", 0.8);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.4);
    let d = p.add_layer("Cave Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.0)
        .set("cine.span", 36.0)
        .set("layer.level", 0.75);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn vibrato_riser() -> Preset {
    let mut p = base(
        "Vibrato Riser",
        "Riser",
        "Cinematic riser under a vibrato sine gliss; excitement with classical manners.",
    );
    hall(&mut p, 6.5, 0.7, 0.4);
    p.set("master.gain", 0.470);
    let c = p.add_layer("Vibrato Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.4)
        .set("cine.noise", 0.5)
        .set("cine.span", 42.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Vibrato Sine");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.3)
        .set("lfo1.rate", 5.0)
        .set("lfo1.fade", 3.0);
    pad_env(s, 5.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 5.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.75)
        .modulate("lfo1", "osc.pitch", 0.02);
    macros(&mut p);
    p
}

fn cello_pizz_section() -> Preset {
    let mut p = base(
        "Cello Pizz Section",
        "Strings",
        "Karplus cello pizzicato section an octave down; rhythmic pluck choir.",
    );
    hall(&mut p, 3.5, 0.5, 0.5);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.490);
    let l = p.add_layer("Cello Pizz Section");
    l.choose("osc.mode", "string")
        .set("phy.decay", 1.8)
        .set("phy.damp", 0.45)
        .set("phy.bright", 0.5)
        .set("phy.pos", 0.18)
        .set("osc.uni", 3.0)
        .set("osc.detune", 5.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 1.0);
    pad_env(l, 0.001, 1.0, 1.0, 0.5);
    l.set("layer.send_rev", 0.35).set("layer.vel_sens", 0.75);
    l.modulate("velocity", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn click_percussion() -> Preset {
    let mut p = base(
        "Click Percussion",
        "Percussion",
        "Dry modal bar clicks pulsed at sixteenth accents; metronome with attitude.",
    );
    hall(&mut p, 2.5, 0.35, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.25)
        .set("arp.steps", 8.0)
        .set("master.bpm", 140.0)
        .set("master.gain", 0.480);
    for (i, v) in [1.0, 0.45, 0.8, 0.5, 0.95, 0.5, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let m = p.add_layer("Click Bars");
    m.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 0.5)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.7);
    pad_env(m, 0.001, 0.25, 0.0, 0.4);
    m.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn porcelain_tower_bell() -> Preset {
    let mut p = base(
        "Porcelain Tower Bell",
        "Bell",
        "High modal glass tower bell with FM crown echo; porcelain against the sky.",
    );
    hall(&mut p, 10.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.25).set("master.gain", 0.460);
    let g = p.add_layer("Tower Glass");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.85)
        .set("md.stretch", 0.02)
        .set("phy.decay", 9.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.8);
    pad_env(g, 0.003, 1.8, 0.12, 4.0);
    g.set("layer.send_rev", 0.55);
    let f = p.add_layer("Tower Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.42)
        .set("fm.level4", 0.18)
        .set("fm.dec2", 2.2)
        .set("fm.sus2", 0.13)
        .set("layer.transpose", 12.0);
    pad_env(f, 0.003, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55).set("layer.level", 0.5);
    macros(&mut p);
    p
}

fn perimeter_two_tension() -> Preset {
    let mut p = base(
        "Perimeter Two Tension",
        "Tension",
        "Second perimeter watch: formant klaxon pulse over sub fence drone; still patrolling.",
    );
    hall(&mut p, 4.0, 0.5, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 5.0)
        .set("arp.gate", 0.65)
        .set("arp.steps", 4.0)
        .set("master.bpm", 118.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.450);
    for (i, v) in [1.0, 0.85, 1.0, 0.9].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.37)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.5)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3400.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.45)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Perimeter Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn ashfall_two_dark() -> Preset {
    let mut p = base(
        "Ashfall Two Dark",
        "Dark Ambient",
        "Second ashfall: blown ember breath over granular fall; the field cools slower.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("master.gain", 0.460);
    let t = p.add_layer("Ember Breath");
    t.choose("osc.mode", "blown")
        .set("phy.pressure", 0.42)
        .set("phy.speed", 0.38)
        .set("phy.noise", 0.5)
        .set("phy.bright", 0.34)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.8);
    pad_env(t, 3.5, 1.0, 1.0, 6.0);
    t.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.05)
        .set("lfo1.shape", 7.0);
    t.modulate("lfo1", "phy.speed", 0.15)
        .modulate("modwheel", "phy.noise", 0.35);
    let g = p.add_layer("Second Ash");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 320.0)
        .set("gr.density", 16.0)
        .set("gr.pos_jit", 0.35)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("layer.level", 0.7);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 720.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.5).set("lfo2.rate", 0.04);
    g.modulate("lfo2", "f1.cutoff", 0.35);
    macros(&mut p);
    p
}

fn blockbuster_five() -> Preset {
    let mut p = base(
        "Blockbuster Five",
        "Hybrid",
        "Fifth-act escalation: pulse strings + choir + CC1 braam + impact crown; sequel's sequel.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 126.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Fifth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Fifth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.28)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4050.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Fifth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.43)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Fifth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 21 (Iter 74)

fn highland_pad() -> Preset {
    let mut p = base(
        "Highland Pad",
        "Pad",
        "Formant triangle mist over soft saw; heather, granite, and distance.",
    );
    hall(&mut p, 10.0, 0.85, 0.45);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Highland");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 0.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 11.0)
        .set("layer.drift", 0.25);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.4)
        .set("f1.res", 0.45)
        .set("f1.cutoff", 2600.0);
    pad_env(l, 2.8, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.6)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn cathedral_drone() -> Preset {
    let mut p = base(
        "Cathedral Drone",
        "Drone",
        "Organ additive spectrum (drawbars) under sub sine; stone, height, and time.",
    );
    hall(&mut p, 12.0, 0.9, 0.35);
    p.set("master.gain", 0.450);
    let a = p.add_layer("Cathedral Organ");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "organ")
        .set("add.partials", 18.0)
        .set("add.tilt", 0.25)
        .set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("layer.level", 0.85);
    pad_env(a, 2.5, 1.0, 1.0, 5.0);
    a.set("layer.send_rev", 0.65);
    let s = p.add_layer("Cathedral Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(s, 2.5, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn hoover_bass() -> Preset {
    let mut p = base(
        "Hoover Bass",
        "Bass",
        "Detuned saw-stack hoover with square sub core; rave-era pressure for trailer use.",
    );
    hall(&mut p, 2.0, 0.2, 0.65);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.6)
        .set("width.bass_mono", 130.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Hoover Stack");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 34.0)
        .set("a.level2", 0.75)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.45)
        .set("a.sub", 0.7);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.35)
        .set("f1.drive", 0.45)
        .set("f1.env", 2.0);
    pad_env(l, 0.006, 0.5, 0.9, 0.9);
    l.set("layer.send_rev", 0.15);
    l.modulate("modwheel", "f1.cutoff", 0.35)
        .modulate("velocity", "f1.res", 0.15);
    macros(&mut p);
    p
}

fn valhalla_braam() -> Preset {
    let mut p = base(
        "Valhalla Braam",
        "Braam",
        "Epic formant+saw stack ascending through vowel space; the hall echoes back.",
    );
    hall(&mut p, 7.0, 0.75, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Valhalla Stack");
    l.set("osc.uni", 6.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.5);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.0)
        .set("f1.gender", 0.15)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 3800.0);
    pad_env(l, 0.3, 0.8, 0.94, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.1)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.2)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn glacier_impact() -> Preset {
    let mut p = base(
        "Glacier Impact",
        "Impact",
        "Sub-drop calving crack with glass spray overhead; tons of ice, personal.",
    );
    hall(&mut p, 5.5, 0.7, 0.4);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Glacier Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 4.0)
        .set("cine.span", 42.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.4);
    let g = p.add_layer("Glacier Crack");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.92)
        .set("md.stretch", 0.04)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.6);
    pad_env(g, 0.002, 1.8, 0.1, 3.5);
    g.set("layer.send_rev", 0.5);
    let n = p.add_layer("Glacier Spray");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.5)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.35);
    n.choose("f1.type", "svf_hp").set("f1.cutoff", 4500.0);
    pad_env(n, 0.001, 0.8, 0.0, 1.5);
    n.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn staircase_two_riser() -> Preset {
    let mut p = base(
        "Staircase Two Riser",
        "Riser",
        "Second flight: stepped additive partials climbing over beats riser; keep climbing.",
    );
    hall(&mut p, 6.5, 0.7, 0.4);
    p.set("master.bpm", 120.0)
        .set("width.bass_mono", 100.0)
        .set("master.gain", 1.400);
    let c = p.add_layer("Second Flight Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .choose("cine.sync", "beats")
        .set("cine.beats", 16.0)
        .set("cine.tone", 0.42)
        .set("cine.noise", 0.55)
        .set("cine.span", 48.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let a = p.add_layer("Second Flight Partials");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "saw")
        .set("add.partials", 34.0)
        .set("add.tilt", 0.48)
        .set("osc.uni", 2.0)
        .set("osc.detune", 7.0)
        .set("layer.level", 0.55);
    a.choose("f1.type", "svf_lp").set("f1.cutoff", 2100.0);
    pad_env(a, 0.4, 0.3, 0.0, 0.3);
    a.set("e2.a", 0.01)
        .set("e2.d", 0.25)
        .set("e2.s", 0.0)
        .set("layer.send_rev", 0.4);
    a.modulate("env2", "osc.pitch", 0.12);
    macros(&mut p);
    p
}

fn octave_violins() -> Preset {
    let mut p = base(
        "Octave Violins",
        "Strings",
        "Bowed violins doubled at the octave with sine shimmer; brilliance with body.",
    );
    hall(&mut p, 6.0, 0.65, 0.4);
    p.set("master.gain", 0.480);
    let b = p.add_layer("Octave Bowed");
    b.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.54)
        .set("phy.pos", 0.13)
        .set("phy.bright", 0.52)
        .set("osc.uni", 3.0)
        .set("osc.detune", 6.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.7, 0.7, 0.96, 2.5);
    b.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.8)
        .set("lfo1.fade", 1.3);
    b.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28);
    let s = p.add_layer("Octave Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 0.7, 0.7, 0.9, 2.5);
    s.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn anvil_two_percussion() -> Preset {
    let mut p = base(
        "Anvil Two Percussion",
        "Percussion",
        "Second forge: pulsed plate + bar strikes alternating; the hammer falls twice.",
    );
    hall(&mut p, 3.5, 0.5, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.35)
        .set("arp.steps", 8.0)
        .set("master.bpm", 116.0)
        .set("master.gain", 0.480);
    for (i, v) in [1.0, 0.45, 0.8, 0.5, 0.95, 0.5, 0.85, 0.6]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let a = p.add_layer("Forge Plate");
    a.choose("osc.mode", "modal")
        .choose("md.set", "plate")
        .set("md.modes", 8.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 3.0)
        .set("layer.level", 0.8);
    pad_env(a, 0.002, 0.9, 0.08, 1.5);
    a.set("layer.send_rev", 0.4);
    let b = p.add_layer("Forge Bar");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 4.0)
        .set("md.strike", 0.88)
        .set("phy.decay", 1.4)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.45);
    pad_env(b, 0.002, 0.5, 0.0, 0.8);
    b.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn crystal_bells_two() -> Preset {
    let mut p = base(
        "Crystal Bells Two",
        "Bell",
        "Additive crystal bell spectrum with glass strike; frozen music-box precision, second set.",
    );
    hall(&mut p, 9.0, 0.85, 0.3);
    p.set("rev.shimmer", 0.3).set("master.gain", 0.850);
    let a = p.add_layer("Crystal Additive");
    a.choose("osc.mode", "additive")
        .choose("add.spectrum", "bell")
        .set("add.partials", 28.0)
        .set("add.tilt", 0.45)
        .set("add.decay", 0.75)
        .set("add.time", 2.0)
        .set("add.stretch", 0.00015)
        .set("layer.level", 0.85);
    pad_env(a, 0.002, 1.4, 0.1, 3.0);
    a.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn deadline_two_tension() -> Preset {
    let mut p = base(
        "Deadline Two Tension",
        "Tension",
        "Accelerating tick modals over cluster drone; the deadline moves closer.",
    );
    hall(&mut p, 3.5, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 2.0)
        .set("arp.gate", 0.3)
        .set("arp.steps", 8.0)
        .set("master.bpm", 152.0)
        .set("master.gain", 0.460);
    for (i, v) in [0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0, 1.0]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let t = p.add_layer("Deadline Ticks");
    t.choose("osc.mode", "modal")
        .choose("md.set", "bar")
        .set("md.modes", 3.0)
        .set("md.strike", 0.95)
        .set("phy.decay", 0.8)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.65);
    pad_env(t, 0.001, 0.3, 0.0, 0.5);
    t.set("layer.send_rev", 0.3);
    let b = p.add_layer("Deadline Cluster");
    b.choose("osc.mode", "bowed")
        .set("phy.pos", 0.09)
        .set("phy.bright", 0.6)
        .set("phy.pressure", 0.5)
        .set("phy.speed", 0.5)
        .set("osc.uni", 3.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.55);
    pad_env(b, 1.0, 0.8, 0.95, 2.5);
    b.set("layer.send_rev", 0.4);
    b.modulate("modwheel", "phy.bright", 0.3);
    macros(&mut p);
    p
}

fn midnight_surf_dark() -> Preset {
    let mut p = base(
        "Midnight Surf Dark",
        "Dark Ambient",
        "Granular surf wash over formant sub; the tide comes in at midnight.",
    );
    hall(&mut p, 11.0, 0.85, 0.45);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let g = p.add_layer("Surf Grains");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 300.0)
        .set("gr.density", 22.0)
        .set("gr.pos_jit", 0.35)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.1)
        .set("gr.spread", 0.75)
        .set("gr.scan", 0.02)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 750.0);
    pad_env(g, 3.0, 1.0, 1.0, 5.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.05);
    g.modulate("lfo1", "f1.cutoff", 0.4);
    let s = p.add_layer("Surf Sub");
    s.set("osc.uni", 2.0)
        .set("osc.detune", 4.0)
        .set("a.sub", 0.65)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.55);
    s.choose("f1.type", "formant")
        .set("f1.vowel", 3.5)
        .set("f1.res", 0.58)
        .set("f1.cutoff", 850.0);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.45);
    macros(&mut p);
    p
}

fn blockbuster_six() -> Preset {
    let mut p = base(
        "Blockbuster Six",
        "Hybrid",
        "Sixth-act stack: pulse strings + choir + CC1 braam + impact; the franchise continues.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 128.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Sixth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Sixth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.32)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4080.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Sixth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Sixth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 22 (Iter 75)

fn polar_night_pad() -> Preset {
    let mut p = base(
        "Polar Night Pad",
        "Pad",
        "Triangle formant polar pad, lightless and wide; the aurora is only rumor here.",
    );
    hall(&mut p, 11.0, 0.85, 0.45);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Polar Night");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.5)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 2700.0);
    pad_env(l, 3.0, 1.2, 0.9, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.25)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn harbor_bell_drone() -> Preset {
    let mut p = base(
        "Harbor Bell Drone",
        "Drone",
        "Struck-and-bowed modal bowl over sub sine; harbor bell tolling through fog.",
    );
    hall(&mut p, 11.0, 0.85, 0.4);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.460);
    let b = p.add_layer("Harbor Bowl");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bowl")
        .set("md.modes", 10.0)
        .set("md.strike", 0.85)
        .set("md.bow", 0.45)
        .set("phy.decay", 18.0)
        .set("layer.level", 0.85);
    pad_env(b, 0.004, 2.0, 0.2, 5.0);
    b.set("layer.send_rev", 0.6).set("lfo1.rate", 0.07);
    b.modulate("lfo1", "md.bow", 0.12);
    let s = p.add_layer("Harbor Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.5);
    pad_env(s, 3.0, 1.0, 1.0, 5.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn sub_pulse_two() -> Preset {
    let mut p = base(
        "Sub Pulse Two",
        "Bass",
        "Second pulse sub: dotted pulse pattern sine thump with delay ghosts.",
    );
    hall(&mut p, 2.5, 0.3, 0.65);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 4.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 112.0)
        .set("width.bass_mono", 250.0)
        .set("master.gain", 0.500);
    for (i, v) in [1.0, 0.45, 0.8, 0.5, 0.95, 0.5, 0.85, 0.65]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    p.set("dly.sync", 7.0)
        .choose("dly.mode", "stereo")
        .set("dly.feedback", 0.4)
        .set("dly.return", 0.35);
    let l = p.add_layer("Pulse Two Sub");
    l.set("a.wave1", 3.0)
        .set("a.sub", 0.45)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp").set("f1.cutoff", 220.0);
    pad_env(l, 0.002, 0.25, 0.0, 0.3);
    l.set("layer.send_dly", 0.4).set("layer.send_rev", 0.15);
    macros(&mut p);
    p
}

fn citadel_two_braam() -> Preset {
    let mut p = base(
        "Citadel Two Braam",
        "Braam",
        "Second citadel: formant stack with slower crown swell; the walls hold, for now.",
    );
    hall(&mut p, 6.5, 0.7, 0.42);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Citadel Two Stack");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 15.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.48);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.65)
        .set("f1.res", 0.52)
        .set("f1.cutoff", 3500.0);
    pad_env(l, 0.45, 0.8, 0.94, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.18)
        .modulate("modwheel", "f1.cutoff", 0.28);
    macros(&mut p);
    p
}

fn comet_crash_two() -> Preset {
    let mut p = base(
        "Comet Crash Two",
        "Impact",
        "Second comet: whoosh plunge into impact with glass spray; debris field, incoming.",
    );
    hall(&mut p, 5.0, 0.65, 0.42);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let w = p.add_layer("Second Whoosh");
    w.choose("osc.mode", "cinematic")
        .choose("cine.kind", "whoosh")
        .set("cine.len", 2.5)
        .set("cine.tone", 0.62)
        .set("cine.span", 64.0)
        .set("layer.level", 0.7);
    pad_env(w, 0.01, 1.0, 1.0, 1.5);
    w.set("layer.send_rev", 0.4);
    let c = p.add_layer("Second Hit");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.62)
        .set("cine.noise", 0.72)
        .set("layer.level", 0.85);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.4);
    let g = p.add_layer("Second Spray");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.9)
        .set("phy.decay", 5.0)
        .set("layer.level", 0.5);
    pad_env(g, 0.002, 1.5, 0.1, 3.0);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn altitude_two_riser() -> Preset {
    let mut p = base(
        "Altitude Two Riser",
        "Riser",
        "Second altitude climb: sine gliss over riser floor, cabin pressurizing upward.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("width.bass_mono", 100.0).set("master.gain", 0.700);
    let c = p.add_layer("Second Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.42)
        .set("cine.noise", 0.52)
        .set("cine.span", 48.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Second Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.32);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.8);
    macros(&mut p);
    p
}

fn viola_section_two() -> Preset {
    let mut p = base(
        "Viola Section Two",
        "Strings",
        "Second viola section: bowed inner voices with softer vibrato for underscore beds.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.480);
    let l = p.add_layer("Violas Two");
    l.choose("osc.mode", "bowed")
        .set("phy.pressure", 0.44)
        .set("phy.speed", 0.48)
        .set("phy.pos", 0.17)
        .set("phy.bright", 0.42)
        .set("osc.uni", 4.0)
        .set("osc.detune", 8.0)
        .set("layer.drift", 0.3)
        .set("layer.level", 1.0);
    pad_env(l, 0.9, 0.7, 0.96, 2.5);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.6)
        .set("lfo1.fade", 1.4);
    l.modulate("lfo1", "osc.pitch", 0.005)
        .modulate("expression", "phy.speed", 0.28);
    macros(&mut p);
    p
}

fn tom_two_percussion() -> Preset {
    let mut p = base(
        "Tom Two Percussion",
        "Percussion",
        "Second tom kit: modal tubes descending by fifth, processional pulse.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 120.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, 0, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Second Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.5)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_two() -> Preset {
    let mut p = base(
        "Temple Bell Two",
        "Bell",
        "Second temple bell: modal bell set an octave down with FM crown; morning, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Second Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.88)
        .set("phy.decay", 14.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Second Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.42)
        .set("fm.level4", 0.17)
        .set("fm.dec2", 2.2)
        .set("fm.sus2", 0.13);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_three_tension() -> Preset {
    let mut p = base(
        "Perimeter Three Tension",
        "Tension",
        "Third perimeter watch: slower klaxon pulse over fence hum; the wire sings at night.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 108.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Third Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.39)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.55)
        .set("f1.res", 0.62)
        .set("f1.cutoff", 3250.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.42)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.28);
    let s = p.add_layer("Third Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_two() -> Preset {
    let mut p = base(
        "Deep Current Two",
        "Dark Ambient",
        "Second trench current: granular tide over formant sub stack; pressure, patient.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.340);
    let g = p.add_layer("Second Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 400.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 680.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.38);
    let s = p.add_layer("Second Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_seven() -> Preset {
    let mut p = base(
        "Blockbuster Seven",
        "Hybrid",
        "Seventh-act stack: pulse strings + choir + CC1 braam + impact; the saga refuses to end.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 130.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Seventh Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Seventh Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.3)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4080.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Seventh Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Seventh Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 23 (Iter 77)

fn harvest_pad() -> Preset {
    let mut p = base(
        "Harvest Pad",
        "Pad",
        "Warm saw/triangle harvest glow with slow filter breathing; fields at golden hour.",
    );
    hall(&mut p, 9.0, 0.8, 0.4);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Harvest");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 2.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.25);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1200.0)
        .set("f1.res", 0.18)
        .set("f1.drive", 0.18);
    pad_env(l, 2.6, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.55).set("lfo1.rate", 0.08);
    l.modulate("lfo1", "f1.cutoff", 0.12)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_drone() -> Preset {
    let mut p = base(
        "Kiln Drone",
        "Drone",
        "Saw cluster firing through ladder growl with pulsing sub; brick kilns at night.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 18.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.sub", 0.5)
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 460.0)
        .set("f1.res", 0.38)
        .set("f1.drive", 0.4);
    pad_env(l, 1.8, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.3);
    let s = p.add_layer("Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.15)
        .set("trem.depth", 0.45);
    pad_env(s, 1.8, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_saw_bass() -> Preset {
    let mut p = base(
        "Sub Saw Bass",
        "Bass",
        "Saw stack riding a sine sub core; trailer bass with harmonic teeth.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "tube")
        .set("sat.drive", 0.35)
        .set("sat.mix", 0.6)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Sub Saw");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 16.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.45)
        .set("a.sub", 0.8);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 650.0)
        .set("f1.res", 0.4)
        .set("f1.drive", 0.4)
        .set("f1.env", 2.2)
        .set("f1.vel", 0.9);
    pad_env(l, 0.005, 0.5, 0.9, 0.9);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn citadel_three_braam() -> Preset {
    let mut p = base(
        "Citadel Three Braam",
        "Braam",
        "Third citadel watch: formant stack with slower crown swell; walls reporting all quiet.",
    );
    hall(&mut p, 6.5, 0.7, 0.42);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Third Citadel");
    l.set("osc.uni", 5.0)
        .set("osc.detune", 15.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0)
        .set("a.sub", 0.48);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 1.75)
        .set("f1.res", 0.52)
        .set("f1.cutoff", 3450.0);
    pad_env(l, 0.45, 0.8, 0.94, 2.5);
    l.set("layer.send_rev", 0.55)
        .set("lfo1.rate", 0.09)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.18)
        .modulate("modwheel", "f1.cutoff", 0.28);
    macros(&mut p);
    p
}

fn glacier_two_impact() -> Preset {
    let mut p = base(
        "Glacier Two Impact",
        "Impact",
        "Second calving: sub-drop tonnage with glass crack spray; the fjord answers.",
    );
    hall(&mut p, 5.5, 0.7, 0.42);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let d = p.add_layer("Second Berg Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 4.0)
        .set("cine.span", 44.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.5);
    d.set("layer.send_rev", 0.4);
    let g = p.add_layer("Second Ice Crack");
    g.choose("osc.mode", "modal")
        .choose("md.set", "glass")
        .set("md.modes", 12.0)
        .set("md.strike", 0.92)
        .set("md.stretch", 0.045)
        .set("phy.decay", 6.0)
        .set("layer.level", 0.6);
    pad_env(g, 0.002, 1.8, 0.1, 3.5);
    g.set("layer.send_rev", 0.5);
    macros(&mut p);
    p
}

fn altitude_three_riser() -> Preset {
    let mut p = base(
        "Altitude Three Riser",
        "Riser",
        "Third climb: sine gliss soprano over riser floor; cruising altitude, captain speaking.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Third Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.42)
        .set("cine.noise", 0.52)
        .set("cine.span", 50.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Third Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.78);
    macros(&mut p);
    p
}

fn viola_solo_two() -> Preset {
    let mut p = base(
        "Viola Solo Two",
        "Strings",
        "Second viola solo: bowed inner melody with slow vibrato; the inner voice at dusk.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Two");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.16)
        .set("phy.bright", 0.48)
        .set("phy.pressure", 0.44)
        .set("phy.speed", 0.48)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.7)
        .set("lfo1.fade", 1.3);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_three_percussion() -> Preset {
    let mut p = base(
        "Tom Three Percussion",
        "Percussion",
        "Third tom pattern: modal tubes in racing thirds; the drumline turns the corner.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 126.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -4, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Third Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.5)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_three() -> Preset {
    let mut p = base(
        "Temple Bell Three",
        "Bell",
        "Third temple bell: deep modal bell with FM crown; evening ceremony, second sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Third Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.88)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Third Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.42)
        .set("fm.level4", 0.17)
        .set("fm.dec2", 2.2)
        .set("fm.sus2", 0.13);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_four_tension() -> Preset {
    let mut p = base(
        "Perimeter Four Tension",
        "Tension",
        "Fourth perimeter watch: slower klaxon pulse over fence hum; still patrolling, dawn coming.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 104.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Fourth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.39)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.58)
        .set("f1.res", 0.63)
        .set("f1.cutoff", 3350.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.42)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.28);
    let s = p.add_layer("Fourth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_three() -> Preset {
    let mut p = base(
        "Deep Current Three",
        "Dark Ambient",
        "Third trench current: granular tide over formant sub; pressure, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Third Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 400.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 680.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.38);
    let s = p.add_layer("Third Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_eight() -> Preset {
    let mut p = base(
        "Blockbuster Eight",
        "Hybrid",
        "Eighth-act stack: pulse strings + choir + CC1 braam + impact; the saga escalates again.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 132.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Eighth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Eighth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.32)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4080.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Eighth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Eighth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 24 (Iter 79)

fn ember_sky_pad() -> Preset {
    let mut p = base(
        "Ember Sky Pad",
        "Pad",
        "Saw/triangle ember glow under a wide sky; warmth holding against the dark.",
    );
    hall(&mut p, 9.5, 0.8, 0.42);
    p.set("master.gain", 0.370);
    let l = p.add_layer("Ember Sky");
    l.set("a.wave1", 0.0)
        .set("a.level2", 0.6)
        .set("a.wave2", 2.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 13.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1150.0)
        .set("f1.res", 0.18)
        .set("f1.drive", 0.2);
    pad_env(l, 2.7, 1.2, 0.9, 4.5);
    l.set("layer.send_rev", 0.55)
        .set("layer.send_cho", 0.3)
        .set("lfo1.rate", 0.09);
    l.modulate("lfo1", "f1.cutoff", 0.1)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_two_drone() -> Preset {
    let mut p = base(
        "Kiln Two Drone",
        "Drone",
        "Second kiln firing: saw cluster over pulsing sub; bricks hardening overnight.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.440);
    let l = p.add_layer("Kiln Two");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 19.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 440.0)
        .set("f1.res", 0.36)
        .set("f1.drive", 0.42);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Kiln Two Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.25)
        .set("trem.depth", 0.42);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn grind_two_bass() -> Preset {
    let mut p = base(
        "Grind Two Bass",
        "Bass",
        "Second FM grind: feedback stack over sine sub; teeth marks, deeper.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.45)
        .set("sat.mix", 0.68)
        .set("width.bass_mono", 130.0)
        .set("master.gain", 0.490);
    let f = p.add_layer("FM Grind Two");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "stack")
        .set("fm.ratio2", 1.0)
        .set("fm.ratio3", 2.02)
        .set("fm.ratio4", 3.01)
        .set("fm.level2", 0.8)
        .set("fm.level3", 0.48)
        .set("fm.level4", 0.28)
        .set("fm.fb", 0.42)
        .set("fm.dec2", 1.4)
        .set("fm.sus2", 0.72)
        .set("fm.dec3", 0.7)
        .set("fm.sus3", 0.42)
        .set("fm.dec4", 0.35)
        .set("fm.sus4", 0.22)
        .set("layer.level", 0.9);
    f.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 720.0)
        .set("f1.res", 0.42)
        .set("f1.drive", 0.38)
        .set("f1.env", 2.0);
    pad_env(f, 0.006, 0.5, 0.88, 0.9);
    f.set("layer.send_rev", 0.15);
    f.modulate("velocity", "fm.level2", 0.25)
        .modulate("modwheel", "fm.fb", 0.18);
    let s = p.add_layer("Grind Two Sub");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.6);
    pad_env(s, 0.006, 0.5, 0.85, 0.9);
    s.set("layer.send_rev", 0.1);
    macros(&mut p);
    p
}

fn titan_two_braam() -> Preset {
    let mut p = base(
        "Titan Two Braam",
        "Braam",
        "Second titan: eight-voice stack a fifth up with generator keel; the mountain answers.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Two Stack");
    l.set("osc.uni", 8.0)
        .set("osc.detune", 31.0)
        .set("a.level2", 0.85)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .set("layer.transpose", 7.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 350.0)
        .set("f1.res", 0.49)
        .set("f1.drive", 0.56)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Two Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.62)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_two_impact() -> Preset {
    let mut p = base(
        "Fissure Two Impact",
        "Impact",
        "Second fissure: crack noise splitting wider into sub-drop; the sheet calves again.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Second Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3100.0)
        .set("f1.res", 0.52)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.42);
    let d = p.add_layer("Second Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 44.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_four_riser() -> Preset {
    let mut p = base(
        "Altitude Four Riser",
        "Riser",
        "Fourth climb: soprano sine gliss over riser floor; cruising altitude, again higher.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Fourth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.43)
        .set("cine.noise", 0.53)
        .set("cine.span", 52.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Fourth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.79);
    macros(&mut p);
    p
}

fn viola_solo_three() -> Preset {
    let mut p = base(
        "Viola Solo Three",
        "Strings",
        "Third viola solo: bowed melody with slower vibrato bloom; dusk, inner voice.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Three");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.15)
        .set("phy.bright", 0.47)
        .set("phy.pressure", 0.44)
        .set("phy.speed", 0.49)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.6)
        .set("lfo1.fade", 1.3);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_four_percussion() -> Preset {
    let mut p = base(
        "Tom Four Percussion",
        "Percussion",
        "Fourth tom pattern: modal tubes in racing unisons; the drumline hits the corner.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 128.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Fourth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_four() -> Preset {
    let mut p = base(
        "Temple Bell Four",
        "Bell",
        "Fourth temple bell: deep modal bell with FM crown; evening ceremony, final sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Fourth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Fourth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_five_tension() -> Preset {
    let mut p = base(
        "Perimeter Five Tension",
        "Tension",
        "Fifth perimeter watch: slower klaxon pulse over fence hum; dawn shift incoming.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 100.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Fifth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.38)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.62)
        .set("f1.res", 0.63)
        .set("f1.cutoff", 3350.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.42)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.28);
    let s = p.add_layer("Fifth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_four() -> Preset {
    let mut p = base(
        "Deep Current Four",
        "Dark Ambient",
        "Fourth trench current: granular tide over formant sub; pressure holds, patient.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Fourth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 410.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 690.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.38);
    let s = p.add_layer("Fourth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_nine() -> Preset {
    let mut p = base(
        "Blockbuster Nine",
        "Hybrid",
        "Ninth-act stack: pulse strings + choir + CC1 braam + impact; the saga escalates once more.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 134.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Ninth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Ninth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.35)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4090.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Ninth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Ninth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 25 (Iter 81)

fn dune_sea_pad() -> Preset {
    let mut p = base(
        "Dune Sea Pad",
        "Pad",
        "Triangle/sine dune swell with slow formant drift; the sea of sand, breathing.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.450);
    let l = p.add_layer("Dune Sea");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 11.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.3)
        .set("f1.res", 0.48)
        .set("f1.cutoff", 2700.0);
    pad_env(l, 3.0, 1.2, 0.9, 5.0);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.28)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn foundry_drone() -> Preset {
    let mut p = base(
        "Foundry Drone",
        "Drone",
        "Saw cluster over pulsing sub with pink-noise air; the forge never cools.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Foundry");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 19.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.28)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 460.0)
        .set("f1.res", 0.37)
        .set("f1.drive", 0.42);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Foundry Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.2)
        .set("trem.depth", 0.42);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_two_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Two Bass",
        "Bass",
        "Second fuzz sub: sine core through diode grit with square teeth on top.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.6)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Two Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.5)
        .set("a.sub", 0.65)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 620.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_three_braam() -> Preset {
    let mut p = base(
        "Titan Three Braam",
        "Braam",
        "Third titan: a fifth above the first, generator keel below; two mountains arguing.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Titan Three Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 29.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 7.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 360.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.3)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Three Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.58)
        .set("cine.drive", 0.54)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_three_impact() -> Preset {
    let mut p = base(
        "Fissure Three Impact",
        "Impact",
        "Third fissure: wider crack into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Third Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3200.0)
        .set("f1.res", 0.54)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Third Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 44.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_five_riser() -> Preset {
    let mut p = base(
        "Altitude Five Riser",
        "Riser",
        "Fifth climb: soprano sine gliss over riser floor; cruising altitude, captain speaking.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Fifth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.44)
        .set("cine.noise", 0.54)
        .set("cine.span", 53.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Fifth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.8);
    macros(&mut p);
    p
}

fn viola_solo_four() -> Preset {
    let mut p = base(
        "Viola Solo Four",
        "Strings",
        "Fourth viola solo: bowed melody with slower vibrato bloom; dusk, inner voice, again.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Four");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.17)
        .set("phy.bright", 0.49)
        .set("phy.pressure", 0.45)
        .set("phy.speed", 0.49)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.6)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.31);
    macros(&mut p);
    p
}

fn tom_five_percussion() -> Preset {
    let mut p = base(
        "Tom Five Percussion",
        "Percussion",
        "Fifth tom pattern: modal tubes in racing fourths; the drumline turns again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 130.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Fifth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_five() -> Preset {
    let mut p = base(
        "Temple Bell Five",
        "Bell",
        "Fifth temple bell: deep modal bell with FM crown; evening ceremony, final sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Fifth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Fifth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_six_tension() -> Preset {
    let mut p = base(
        "Perimeter Six Tension",
        "Tension",
        "Sixth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 96.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Sixth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.39)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.64)
        .set("f1.res", 0.64)
        .set("f1.cutoff", 3380.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.43)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.29);
    let s = p.add_layer("Sixth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_five() -> Preset {
    let mut p = base(
        "Deep Current Five",
        "Dark Ambient",
        "Fifth trench current: granular tide over formant sub; pressure, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Fifth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 420.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 700.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Fifth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_ten() -> Preset {
    let mut p = base(
        "Blockbuster Ten",
        "Hybrid",
        "Tenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to eleven.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 136.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Tenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Tenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.38)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4120.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Tenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Tenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 26 (Iter 83)

fn dune_meadow_pad() -> Preset {
    let mut p = base(
        "Dusk Meadow Pad",
        "Pad",
        "Triangle meadow swell with formant dusk drift; grass, settling light.",
    );
    hall(&mut p, 10.0, 0.85, 0.4);
    p.set("master.gain", 0.440);
    let l = p.add_layer("Meadow");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.35)
        .set("f1.res", 0.47)
        .set("f1.cutoff", 2650.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.58)
        .set("layer.send_cho", 0.28)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.27)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_three_drone() -> Preset {
    let mut p = base(
        "Kiln Three Drone",
        "Drone",
        "Third kiln firing: cluster over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Three");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.24)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.23)
        .modulate("modwheel", "f1.drive", 0.33);
    let s = p.add_layer("Third Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.22)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_three_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Three Bass",
        "Bass",
        "Third fuzz sub: sine core, diode grit, square teeth; small speakers, big intent.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.58)
        .set("sat.mix", 0.7)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Three Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.48)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 630.0)
        .set("f1.res", 0.21)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_four_braam() -> Preset {
    let mut p = base(
        "Titan Four Braam",
        "Braam",
        "Fourth titan: stack a fourth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Titan Four Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 5.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 365.0)
        .set("f1.res", 0.49)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.3)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Four Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.6)
        .set("cine.drive", 0.55)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_four_impact() -> Preset {
    let mut p = base(
        "Fissure Four Impact",
        "Impact",
        "Fourth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Fourth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3150.0)
        .set("f1.res", 0.53)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.43);
    let d = p.add_layer("Fourth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 43.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_six_riser() -> Preset {
    let mut p = base("Altitude Six Riser", "Riser", "Sixth climb: soprano sine gliss over riser floor; cruising altitude, captain speaking again.");
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Sixth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.43)
        .set("cine.noise", 0.53)
        .set("cine.span", 51.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Sixth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.79);
    macros(&mut p);
    p
}

fn viola_solo_five() -> Preset {
    let mut p = base(
        "Viola Solo Five",
        "Strings",
        "Fifth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Five");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.18)
        .set("phy.bright", 0.5)
        .set("phy.pressure", 0.46)
        .set("phy.speed", 0.5)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.55)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.31);
    macros(&mut p);
    p
}

fn tom_six_percussion() -> Preset {
    let mut p = base(
        "Tom Six Percussion",
        "Percussion",
        "Sixth tom pattern: modal tubes in racing fourths; drumline hits the corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 132.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -4, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Sixth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_six() -> Preset {
    let mut p = base(
        "Temple Bell Six",
        "Bell",
        "Sixth temple bell: deep modal bell with FM crown; evening ceremony, sixth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Sixth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Sixth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_seven_tension() -> Preset {
    let mut p = base(
        "Perimeter Seven Tension",
        "Tension",
        "Seventh perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 96.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Seventh Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.39)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.66)
        .set("f1.res", 0.64)
        .set("f1.cutoff", 3380.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.44)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.29);
    let s = p.add_layer("Seventh Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_six() -> Preset {
    let mut p = base(
        "Deep Current Six",
        "Dark Ambient",
        "Sixth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Sixth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 430.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 710.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Sixth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_eleven() -> Preset {
    let mut p = base(
        "Blockbuster Eleven",
        "Hybrid",
        "Eleventh-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to eleven.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 138.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Eleventh Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Eleventh Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.42)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4150.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Eleventh Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Eleventh Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 27 (Iter 87)

fn dune_sea_two_pad() -> Preset {
    let mut p = base(
        "Dune Sea Two Pad",
        "Pad",
        "Second dune swell: triangle formant seas over sub bedrock.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Two");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.4)
        .set("f1.res", 0.48)
        .set("f1.cutoff", 2620.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.28)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_four_drone() -> Preset {
    let mut p = base(
        "Kiln Four Drone",
        "Drone",
        "Fourth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Four");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.38)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.2)
        .modulate("modwheel", "f1.drive", 0.31);
    let s = p.add_layer("Fourth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.22)
        .set("trem.depth", 0.42);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_four_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Four Bass",
        "Bass",
        "Fourth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.62)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Four Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 640.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_five_braam() -> Preset {
    let mut p = base(
        "Titan Five Braam",
        "Braam",
        "Fifth titan: stack a fourth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.450);
    let l = p.add_layer("Titan Five Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 5.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 355.0)
        .set("f1.res", 0.49)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.3)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Five Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.6)
        .set("cine.drive", 0.55)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_five_impact() -> Preset {
    let mut p = base(
        "Fissure Five Impact",
        "Impact",
        "Fifth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Fifth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3250.0)
        .set("f1.res", 0.54)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Fifth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 44.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_seven_riser() -> Preset {
    let mut p = base("Altitude Seven Riser", "Riser", "Seventh climb: soprano sine gliss over riser floor; cruising altitude, captain speaking again.");
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.470);
    let c = p.add_layer("Seventh Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.44)
        .set("cine.noise", 0.54)
        .set("cine.span", 54.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Seventh Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.81);
    macros(&mut p);
    p
}

fn viola_solo_six() -> Preset {
    let mut p = base(
        "Viola Solo Six",
        "Strings",
        "Sixth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Six");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.19)
        .set("phy.bright", 0.51)
        .set("phy.pressure", 0.47)
        .set("phy.speed", 0.51)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.55)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.31);
    macros(&mut p);
    p
}

fn tom_seven_percussion() -> Preset {
    let mut p = base(
        "Tom Seven Percussion",
        "Percussion",
        "Seventh tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 134.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Seventh Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_seven() -> Preset {
    let mut p = base(
        "Temple Bell Seven",
        "Bell",
        "Seventh temple bell: deep modal bell with FM crown; evening ceremony, seventh sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Seventh Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Seventh Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_eight_tension() -> Preset {
    let mut p = base(
        "Perimeter Eight Tension",
        "Tension",
        "Eighth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 92.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Eighth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.39)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.68)
        .set("f1.res", 0.64)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.44)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.29);
    let s = p.add_layer("Eighth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_seven() -> Preset {
    let mut p = base(
        "Deep Current Seven",
        "Dark Ambient",
        "Seventh trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Seventh Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 440.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 730.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Seventh Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twelve() -> Preset {
    let mut p = base(
        "Blockbuster Twelve",
        "Hybrid",
        "Twelfth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to twelve.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 140.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twelfth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twelfth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.45)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4180.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twelfth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twelfth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 28 (Iter 89)

fn dune_sea_three_pad() -> Preset {
    let mut p = base(
        "Dune Sea Three Pad",
        "Pad",
        "Third dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Three");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.45)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2680.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_five_drone() -> Preset {
    let mut p = base(
        "Kiln Five Drone",
        "Drone",
        "Fifth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Five");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 460.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Fifth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.24)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_five_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Five Bass",
        "Bass",
        "Fifth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.64)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Five Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 650.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_six_braam() -> Preset {
    let mut p = base(
        "Titan Six Braam",
        "Braam",
        "Sixth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Six Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 9.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 370.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Six Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_six_impact() -> Preset {
    let mut p = base(
        "Fissure Six Impact",
        "Impact",
        "Sixth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Sixth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3350.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Sixth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 45.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_eight_riser() -> Preset {
    let mut p = base(
        "Altitude Eight Riser",
        "Riser",
        "Eighth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Eighth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 55.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Eighth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_seven() -> Preset {
    let mut p = base(
        "Viola Solo Seven",
        "Strings",
        "Seventh viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Seven");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.2)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_eight_percussion() -> Preset {
    let mut p = base(
        "Tom Eight Percussion",
        "Percussion",
        "Eighth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 132.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Eighth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_eight() -> Preset {
    let mut p = base(
        "Temple Bell Eight",
        "Bell",
        "Eighth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Eighth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Eighth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_nine_tension() -> Preset {
    let mut p = base(
        "Perimeter Nine Tension",
        "Tension",
        "Ninth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 88.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Ninth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.46)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Ninth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_eight() -> Preset {
    let mut p = base(
        "Deep Current Eight",
        "Dark Ambient",
        "Eighth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Eighth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 450.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 740.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Eighth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_thirteen() -> Preset {
    let mut p = base(
        "Blockbuster Thirteen",
        "Hybrid",
        "Thirteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 142.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Thirteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Thirteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.48)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Thirteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Thirteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 29 (Iter 92)

fn dune_sea_four_pad() -> Preset {
    let mut p = base(
        "Dune Sea Four Pad",
        "Pad",
        "Fourth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Four");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.50)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2700.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_six_drone() -> Preset {
    let mut p = base(
        "Kiln Six Drone",
        "Drone",
        "Sixth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Six");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 470.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Sixth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.26)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_six_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Six Bass",
        "Bass",
        "Sixth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.66)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Six Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 660.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_seven_braam() -> Preset {
    let mut p = base(
        "Titan Seven Braam",
        "Braam",
        "Seventh titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Seven Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 8.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 380.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Seven Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_seven_impact() -> Preset {
    let mut p = base(
        "Fissure Seven Impact",
        "Impact",
        "Seventh fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Seventh Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3450.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Seventh Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 46.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_nine_riser() -> Preset {
    let mut p = base(
        "Altitude Nine Riser",
        "Riser",
        "Ninth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Ninth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 56.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Ninth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_eight() -> Preset {
    let mut p = base(
        "Viola Solo Eight",
        "Strings",
        "Eighth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Eight");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.21)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_nine_percussion() -> Preset {
    let mut p = base(
        "Tom Nine Percussion",
        "Percussion",
        "Ninth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 136.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Ninth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_nine() -> Preset {
    let mut p = base(
        "Temple Bell Nine",
        "Bell",
        "Ninth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Ninth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 15.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Ninth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_ten_tension() -> Preset {
    let mut p = base(
        "Perimeter Ten Tension",
        "Tension",
        "Tenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 86.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Tenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Tenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_nine() -> Preset {
    let mut p = base(
        "Deep Current Nine",
        "Dark Ambient",
        "Ninth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Ninth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 460.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 750.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Ninth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_fourteen() -> Preset {
    let mut p = base(
        "Blockbuster Fourteen",
        "Hybrid",
        "Fourteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 144.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Fourteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Fourteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.52)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Fourteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Fourteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 30 (Iter 96)

fn dune_sea_five_pad() -> Preset {
    let mut p = base(
        "Dune Sea Five Pad",
        "Pad",
        "Fifth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Five");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.55)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2720.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_seven_drone() -> Preset {
    let mut p = base(
        "Kiln Seven Drone",
        "Drone",
        "Seventh kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Seven");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 480.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Seventh Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.28)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_seven_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Seven Bass",
        "Bass",
        "Seventh fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.68)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Seven Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 670.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_eight_braam() -> Preset {
    let mut p = base(
        "Titan Eight Braam",
        "Braam",
        "Eighth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Eight Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 9.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 390.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Eight Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_eight_impact() -> Preset {
    let mut p = base(
        "Fissure Eight Impact",
        "Impact",
        "Eighth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Eighth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3550.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Eighth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 47.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_ten_riser() -> Preset {
    let mut p = base(
        "Altitude Ten Riser",
        "Riser",
        "Tenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Tenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 57.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Tenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_nine() -> Preset {
    let mut p = base(
        "Viola Solo Nine",
        "Strings",
        "Ninth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Nine");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.22)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_ten_percussion() -> Preset {
    let mut p = base(
        "Tom Ten Percussion",
        "Percussion",
        "Tenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 138.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Tenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_ten() -> Preset {
    let mut p = base(
        "Temple Bell Ten",
        "Bell",
        "Tenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Tenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 16.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Tenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_eleven_tension() -> Preset {
    let mut p = base(
        "Perimeter Eleven Tension",
        "Tension",
        "Eleventh perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 84.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Eleventh Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Eleventh Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_ten() -> Preset {
    let mut p = base(
        "Deep Current Ten",
        "Dark Ambient",
        "Tenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Tenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 470.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 760.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Tenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_fifteen() -> Preset {
    let mut p = base(
        "Blockbuster Fifteen",
        "Hybrid",
        "Fifteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 146.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Fifteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Fifteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.56)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Fifteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Fifteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 31 (Iter 105)

fn dune_sea_six_pad() -> Preset {
    let mut p = base(
        "Dune Sea Six Pad",
        "Pad",
        "Sixth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Six");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.60)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2740.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_eight_drone() -> Preset {
    let mut p = base(
        "Kiln Eight Drone",
        "Drone",
        "Eighth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Eight");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 490.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Eighth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.30)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_eight_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Eight Bass",
        "Bass",
        "Eighth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.70)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Eight Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 680.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_nine_braam() -> Preset {
    let mut p = base(
        "Titan Nine Braam",
        "Braam",
        "Ninth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Nine Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 10.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Nine Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_nine_impact() -> Preset {
    let mut p = base(
        "Fissure Nine Impact",
        "Impact",
        "Ninth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Ninth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3650.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Ninth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 48.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_eleven_riser() -> Preset {
    let mut p = base(
        "Altitude Eleven Riser",
        "Riser",
        "Eleventh climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Eleventh Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 58.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Eleventh Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_ten() -> Preset {
    let mut p = base(
        "Viola Solo Ten",
        "Strings",
        "Tenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Ten");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.23)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_eleven_percussion() -> Preset {
    let mut p = base(
        "Tom Eleven Percussion",
        "Percussion",
        "Eleventh tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 140.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Eleventh Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_eleven() -> Preset {
    let mut p = base(
        "Temple Bell Eleven",
        "Bell",
        "Eleventh temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Eleventh Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 16.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Eleventh Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twelve_tension() -> Preset {
    let mut p = base(
        "Perimeter Twelve Tension",
        "Tension",
        "Twelfth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 82.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twelfth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twelfth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_eleven() -> Preset {
    let mut p = base(
        "Deep Current Eleven",
        "Dark Ambient",
        "Eleventh trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Eleventh Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 480.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 770.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Eleventh Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_sixteen() -> Preset {
    let mut p = base(
        "Blockbuster Sixteen",
        "Hybrid",
        "Sixteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 148.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Sixteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Sixteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.60)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Sixteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Sixteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 32 (Iter 109)

fn dune_sea_seven_pad() -> Preset {
    let mut p = base(
        "Dune Sea Seven Pad",
        "Pad",
        "Seventh dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Seven");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.62)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2760.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_nine_drone() -> Preset {
    let mut p = base(
        "Kiln Nine Drone",
        "Drone",
        "Ninth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Nine");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Ninth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.32)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_nine_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Nine Bass",
        "Bass",
        "Ninth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.72)
        .set("sat.mix", 0.72)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Nine Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 690.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_ten_braam() -> Preset {
    let mut p = base(
        "Titan Ten Braam",
        "Braam",
        "Tenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Ten Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 11.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 410.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Ten Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_ten_impact() -> Preset {
    let mut p = base(
        "Fissure Ten Impact",
        "Impact",
        "Tenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Tenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3750.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Tenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 49.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twelve_riser() -> Preset {
    let mut p = base(
        "Altitude Twelve Riser",
        "Riser",
        "Twelfth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twelfth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 59.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twelfth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_eleven() -> Preset {
    let mut p = base(
        "Viola Solo Eleven",
        "Strings",
        "Eleventh viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Eleven");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.24)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twelve_percussion() -> Preset {
    let mut p = base(
        "Tom Twelve Percussion",
        "Percussion",
        "Twelfth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 142.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twelfth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twelve() -> Preset {
    let mut p = base(
        "Temple Bell Twelve",
        "Bell",
        "Twelfth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twelfth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 17.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twelfth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_thirteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Thirteen Tension",
        "Tension",
        "Thirteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 80.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Thirteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Thirteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twelve() -> Preset {
    let mut p = base(
        "Deep Current Twelve",
        "Dark Ambient",
        "Twelfth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twelfth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 490.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 780.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twelfth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_seventeen() -> Preset {
    let mut p = base(
        "Blockbuster Seventeen",
        "Hybrid",
        "Seventeenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 150.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Seventeenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Seventeenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.64)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Seventeenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Seventeenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 33 (Iter 114)

fn dune_sea_eight_pad() -> Preset {
    let mut p = base(
        "Dune Sea Eight Pad",
        "Pad",
        "Eighth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Eight");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.65)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2780.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_ten_drone() -> Preset {
    let mut p = base(
        "Kiln Ten Drone",
        "Drone",
        "Tenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Ten");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 510.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Tenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.34)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_ten_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Ten Bass",
        "Bass",
        "Tenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.74)
        .set("sat.mix", 0.74)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Ten Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 700.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_eleven_braam() -> Preset {
    let mut p = base(
        "Titan Eleven Braam",
        "Braam",
        "Eleventh titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Eleven Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 12.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 420.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Eleven Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_eleven_impact() -> Preset {
    let mut p = base(
        "Fissure Eleven Impact",
        "Impact",
        "Eleventh fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Eleventh Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3850.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Eleventh Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 50.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_thirteen_riser() -> Preset {
    let mut p = base(
        "Altitude Thirteen Riser",
        "Riser",
        "Thirteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Thirteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 60.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Thirteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twelve() -> Preset {
    let mut p = base(
        "Viola Solo Twelve",
        "Strings",
        "Twelfth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twelve");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.25)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_thirteen_percussion() -> Preset {
    let mut p = base(
        "Tom Thirteen Percussion",
        "Percussion",
        "Thirteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 144.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Thirteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_thirteen() -> Preset {
    let mut p = base(
        "Temple Bell Thirteen",
        "Bell",
        "Thirteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Thirteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 17.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Thirteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_fourteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Fourteen Tension",
        "Tension",
        "Fourteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 78.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Fourteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Fourteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_thirteen() -> Preset {
    let mut p = base(
        "Deep Current Thirteen",
        "Dark Ambient",
        "Thirteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Thirteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 500.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 790.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Thirteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_eighteen() -> Preset {
    let mut p = base(
        "Blockbuster Eighteen",
        "Hybrid",
        "Eighteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 152.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Eighteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Eighteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.68)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Eighteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Eighteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 34 (Iter 118)

fn dune_sea_nine_pad() -> Preset {
    let mut p = base(
        "Dune Sea Nine Pad",
        "Pad",
        "Ninth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Nine");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.68)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2800.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_eleven_drone() -> Preset {
    let mut p = base(
        "Kiln Eleven Drone",
        "Drone",
        "Eleventh kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Eleven");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 520.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Eleventh Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.36)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_eleven_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Eleven Bass",
        "Bass",
        "Eleventh fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.76)
        .set("sat.mix", 0.76)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Eleven Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 710.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twelve_braam() -> Preset {
    let mut p = base(
        "Titan Twelve Braam",
        "Braam",
        "Twelfth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twelve Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 13.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 430.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twelve Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twelve_impact() -> Preset {
    let mut p = base(
        "Fissure Twelve Impact",
        "Impact",
        "Twelfth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twelfth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 3950.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twelfth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 51.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_fourteen_riser() -> Preset {
    let mut p = base(
        "Altitude Fourteen Riser",
        "Riser",
        "Fourteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Fourteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 61.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Fourteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_thirteen() -> Preset {
    let mut p = base(
        "Viola Solo Thirteen",
        "Strings",
        "Thirteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Thirteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.26)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_fourteen_percussion() -> Preset {
    let mut p = base(
        "Tom Fourteen Percussion",
        "Percussion",
        "Fourteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 146.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Fourteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_fourteen() -> Preset {
    let mut p = base(
        "Temple Bell Fourteen",
        "Bell",
        "Fourteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Fourteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 18.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Fourteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_fifteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Fifteen Tension",
        "Tension",
        "Fifteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 76.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Fifteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Fifteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_fourteen() -> Preset {
    let mut p = base(
        "Deep Current Fourteen",
        "Dark Ambient",
        "Fourteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Fourteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 510.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 800.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Fourteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_nineteen() -> Preset {
    let mut p = base(
        "Blockbuster Nineteen",
        "Hybrid",
        "Nineteenth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 154.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Nineteenth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Nineteenth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.72)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Nineteenth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Nineteenth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 35 (Iter 125)

fn dune_sea_ten_pad() -> Preset {
    let mut p = base(
        "Dune Sea Ten Pad",
        "Pad",
        "Tenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.70)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2820.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_twelve_drone() -> Preset {
    let mut p = base(
        "Kiln Twelve Drone",
        "Drone",
        "Twelfth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Twelve");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 530.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Twelfth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.38)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_twelve_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Twelve Bass",
        "Bass",
        "Twelfth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.78)
        .set("sat.mix", 0.78)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Twelve Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 720.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_thirteen_braam() -> Preset {
    let mut p = base(
        "Titan Thirteen Braam",
        "Braam",
        "Thirteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Thirteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 14.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 440.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Thirteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_thirteen_impact() -> Preset {
    let mut p = base(
        "Fissure Thirteen Impact",
        "Impact",
        "Thirteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Thirteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4050.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Thirteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 52.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_fifteen_riser() -> Preset {
    let mut p = base(
        "Altitude Fifteen Riser",
        "Riser",
        "Fifteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Fifteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 62.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Fifteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_fourteen() -> Preset {
    let mut p = base(
        "Viola Solo Fourteen",
        "Strings",
        "Fourteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Fourteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.27)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_fifteen_percussion() -> Preset {
    let mut p = base(
        "Tom Fifteen Percussion",
        "Percussion",
        "Fifteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 148.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Fifteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_fifteen() -> Preset {
    let mut p = base(
        "Temple Bell Fifteen",
        "Bell",
        "Fifteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Fifteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 18.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Fifteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_sixteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Sixteen Tension",
        "Tension",
        "Sixteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 74.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Sixteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Sixteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_fifteen() -> Preset {
    let mut p = base(
        "Deep Current Fifteen",
        "Dark Ambient",
        "Fifteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Fifteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 520.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 810.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Fifteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty() -> Preset {
    let mut p = base(
        "Blockbuster Twenty",
        "Hybrid",
        "Twentieth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 156.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twentieth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twentieth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.76)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twentieth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twentieth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 36 (Iter 128)

fn dune_sea_eleven_pad() -> Preset {
    let mut p = base(
        "Dune Sea Eleven Pad",
        "Pad",
        "Eleventh dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.72)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2840.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_thirteen_drone() -> Preset {
    let mut p = base(
        "Kiln Thirteen Drone",
        "Drone",
        "Thirteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Thirteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 540.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Thirteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.40)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_thirteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Thirteen Bass",
        "Bass",
        "Thirteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.80)
        .set("sat.mix", 0.80)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Thirteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 730.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_fourteen_braam() -> Preset {
    let mut p = base(
        "Titan Fourteen Braam",
        "Braam",
        "Fourteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Fourteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 15.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 450.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Fourteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_fourteen_impact() -> Preset {
    let mut p = base(
        "Fissure Fourteen Impact",
        "Impact",
        "Fourteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Fourteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4150.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Fourteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 53.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_sixteen_riser() -> Preset {
    let mut p = base(
        "Altitude Sixteen Riser",
        "Riser",
        "Sixteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Sixteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 63.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Sixteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_fifteen() -> Preset {
    let mut p = base(
        "Viola Solo Fifteen",
        "Strings",
        "Fifteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Fifteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.28)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_sixteen_percussion() -> Preset {
    let mut p = base(
        "Tom Sixteen Percussion",
        "Percussion",
        "Sixteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 150.0)
        .set("width.bass_mono", 150.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Sixteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_sixteen() -> Preset {
    let mut p = base(
        "Temple Bell Sixteen",
        "Bell",
        "Sixteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Sixteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 19.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Sixteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_seventeen_tension() -> Preset {
    let mut p = base(
        "Perimeter Seventeen Tension",
        "Tension",
        "Seventeenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 72.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Seventeenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Seventeenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_sixteen() -> Preset {
    let mut p = base(
        "Deep Current Sixteen",
        "Dark Ambient",
        "Sixteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Sixteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 530.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 820.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Sixteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_one() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-One",
        "Hybrid",
        "Twenty-first-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 158.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-first Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-first Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.80)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-first Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-first Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 37 (Iter 134)

fn dune_sea_twelve_pad() -> Preset {
    let mut p = base(
        "Dune Sea Twelve Pad",
        "Pad",
        "Twelfth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.75)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2860.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_fourteen_drone() -> Preset {
    let mut p = base(
        "Kiln Fourteen Drone",
        "Drone",
        "Fourteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Fourteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 550.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Fourteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.42)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_fourteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Fourteen Bass",
        "Bass",
        "Fourteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.82)
        .set("sat.mix", 0.82)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Fourteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 740.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_fifteen_braam() -> Preset {
    let mut p = base(
        "Titan Fifteen Braam",
        "Braam",
        "Fifteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Fifteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 16.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 460.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Fifteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_fifteen_impact() -> Preset {
    let mut p = base(
        "Fissure Fifteen Impact",
        "Impact",
        "Fifteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Fifteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4250.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Fifteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 54.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_seventeen_riser() -> Preset {
    let mut p = base(
        "Altitude Seventeen Riser",
        "Riser",
        "Seventeenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Seventeenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 64.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Seventeenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_sixteen() -> Preset {
    let mut p = base(
        "Viola Solo Sixteen",
        "Strings",
        "Sixteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Sixteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.29)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_seventeen_percussion() -> Preset {
    let mut p = base(
        "Tom Seventeen Percussion",
        "Percussion",
        "Seventeenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 152.0)
        .set("width.bass_mono", 152.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Seventeenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_seventeen() -> Preset {
    let mut p = base(
        "Temple Bell Seventeen",
        "Bell",
        "Seventeenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Seventeenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 19.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Seventeenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_eighteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Eighteen Tension",
        "Tension",
        "Eighteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 70.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Eighteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Eighteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_seventeen() -> Preset {
    let mut p = base(
        "Deep Current Seventeen",
        "Dark Ambient",
        "Seventeenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Seventeenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 540.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 830.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Seventeenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_two() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Two",
        "Hybrid",
        "Twenty-second-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 160.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-second Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-second Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.84)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-second Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-second Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 38 (Iter 137)

fn dune_sea_thirteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Thirteen Pad",
        "Pad",
        "Thirteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.78)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2880.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_fifteen_drone() -> Preset {
    let mut p = base(
        "Kiln Fifteen Drone",
        "Drone",
        "Fifteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Fifteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 560.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Fifteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.44)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_fifteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Fifteen Bass",
        "Bass",
        "Fifteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.84)
        .set("sat.mix", 0.84)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Fifteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 750.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_sixteen_braam() -> Preset {
    let mut p = base(
        "Titan Sixteen Braam",
        "Braam",
        "Sixteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Sixteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 17.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 470.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Sixteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_sixteen_impact() -> Preset {
    let mut p = base(
        "Fissure Sixteen Impact",
        "Impact",
        "Sixteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Sixteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4350.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Sixteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 55.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_eighteen_riser() -> Preset {
    let mut p = base(
        "Altitude Eighteen Riser",
        "Riser",
        "Eighteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Eighteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 65.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Eighteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_seventeen() -> Preset {
    let mut p = base(
        "Viola Solo Seventeen",
        "Strings",
        "Seventeenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Seventeen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.30)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_eighteen_percussion() -> Preset {
    let mut p = base(
        "Tom Eighteen Percussion",
        "Percussion",
        "Eighteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 154.0)
        .set("width.bass_mono", 154.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Eighteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_eighteen() -> Preset {
    let mut p = base(
        "Temple Bell Eighteen",
        "Bell",
        "Eighteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Eighteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 20.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Eighteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_nineteen_tension() -> Preset {
    let mut p = base(
        "Perimeter Nineteen Tension",
        "Tension",
        "Nineteenth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 68.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Nineteenth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Nineteenth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_eighteen() -> Preset {
    let mut p = base(
        "Deep Current Eighteen",
        "Dark Ambient",
        "Eighteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Eighteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 550.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 840.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Eighteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_three() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Three",
        "Hybrid",
        "Twenty-third-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 162.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-third Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-third Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.88)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-third Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-third Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 39 (Iter 140)

fn dune_sea_fourteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Fourteen Pad",
        "Pad",
        "Fourteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.80)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2900.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_sixteen_drone() -> Preset {
    let mut p = base(
        "Kiln Sixteen Drone",
        "Drone",
        "Sixteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Sixteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 570.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Sixteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.46)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_sixteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Sixteen Bass",
        "Bass",
        "Sixteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.86)
        .set("sat.mix", 0.86)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Sixteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 760.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_seventeen_braam() -> Preset {
    let mut p = base(
        "Titan Seventeen Braam",
        "Braam",
        "Seventeenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Seventeen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 18.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 480.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Seventeen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_seventeen_impact() -> Preset {
    let mut p = base(
        "Fissure Seventeen Impact",
        "Impact",
        "Seventeenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Seventeenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4450.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Seventeenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 56.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_nineteen_riser() -> Preset {
    let mut p = base(
        "Altitude Nineteen Riser",
        "Riser",
        "Nineteenth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Nineteenth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 66.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Nineteenth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_eighteen() -> Preset {
    let mut p = base(
        "Viola Solo Eighteen",
        "Strings",
        "Eighteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Eighteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.31)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_nineteen_percussion() -> Preset {
    let mut p = base(
        "Tom Nineteen Percussion",
        "Percussion",
        "Nineteenth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 156.0)
        .set("width.bass_mono", 156.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Nineteenth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_nineteen() -> Preset {
    let mut p = base(
        "Temple Bell Nineteen",
        "Bell",
        "Nineteenth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Nineteenth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 20.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Nineteenth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty Tension",
        "Tension",
        "Twentieth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 66.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twentieth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twentieth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_nineteen() -> Preset {
    let mut p = base(
        "Deep Current Nineteen",
        "Dark Ambient",
        "Nineteenth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Nineteenth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 560.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 850.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Nineteenth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_four() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Four",
        "Hybrid",
        "Twenty-fourth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 164.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-fourth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-fourth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.92)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-fourth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-fourth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 40 (Iter 143)

fn dune_sea_fifteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Fifteen Pad",
        "Pad",
        "Fifteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.82)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2920.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_seventeen_drone() -> Preset {
    let mut p = base(
        "Kiln Seventeen Drone",
        "Drone",
        "Seventeenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Seventeen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 580.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Seventeenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.48)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_seventeen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Seventeen Bass",
        "Bass",
        "Seventeenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.88)
        .set("sat.mix", 0.88)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Seventeen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 770.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_eighteen_braam() -> Preset {
    let mut p = base(
        "Titan Eighteen Braam",
        "Braam",
        "Eighteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Eighteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 19.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 490.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Eighteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_eighteen_impact() -> Preset {
    let mut p = base(
        "Fissure Eighteen Impact",
        "Impact",
        "Eighteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Eighteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4550.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Eighteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 57.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty Riser",
        "Riser",
        "Twentieth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twentieth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 67.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twentieth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_nineteen() -> Preset {
    let mut p = base(
        "Viola Solo Nineteen",
        "Strings",
        "Nineteenth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Nineteen");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.32)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty Percussion",
        "Percussion",
        "Twentieth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 158.0)
        .set("width.bass_mono", 158.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twentieth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty() -> Preset {
    let mut p = base(
        "Temple Bell Twenty",
        "Bell",
        "Twentieth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twentieth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 21.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twentieth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_one_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-One Tension",
        "Tension",
        "Twenty-first perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 64.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-first Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-first Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty() -> Preset {
    let mut p = base(
        "Deep Current Twenty",
        "Dark Ambient",
        "Twentieth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twentieth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 570.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 860.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twentieth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_five() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Five",
        "Hybrid",
        "Twenty-fifth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 166.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-fifth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-fifth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 1.96)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-fifth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-fifth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 41 (Iter 146)

fn dune_sea_sixteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Sixteen Pad",
        "Pad",
        "Sixteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.85)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2940.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_eighteen_drone() -> Preset {
    let mut p = base(
        "Kiln Eighteen Drone",
        "Drone",
        "Eighteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Eighteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 590.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Eighteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.50)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_eighteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Eighteen Bass",
        "Bass",
        "Eighteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.90)
        .set("sat.mix", 0.90)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Eighteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 780.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_nineteen_braam() -> Preset {
    let mut p = base(
        "Titan Nineteen Braam",
        "Braam",
        "Nineteenth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Nineteen Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 20.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Nineteen Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_nineteen_impact() -> Preset {
    let mut p = base(
        "Fissure Nineteen Impact",
        "Impact",
        "Nineteenth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Nineteenth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4650.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Nineteenth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 58.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_one_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-One Riser",
        "Riser",
        "Twenty-first climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-first Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 68.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-first Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty() -> Preset {
    let mut p = base(
        "Viola Solo Twenty",
        "Strings",
        "Twentieth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.33)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_one_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-One Percussion",
        "Percussion",
        "Twenty-first tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 160.0)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-first Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_one() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-One",
        "Bell",
        "Twenty-first temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-first Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 21.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-first Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_two_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Two Tension",
        "Tension",
        "Twenty-second perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 62.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-second Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-second Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_one() -> Preset {
    let mut p = base(
        "Deep Current Twenty-One",
        "Dark Ambient",
        "Twenty-first trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-first Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 580.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 870.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-first Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_six() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Six",
        "Hybrid",
        "Twenty-sixth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 168.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-sixth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-sixth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.00)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-sixth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-sixth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 42 (Iter 153)

fn dune_sea_seventeen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Seventeen Pad",
        "Pad",
        "Seventeenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.88)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2960.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_nineteen_drone() -> Preset {
    let mut p = base(
        "Kiln Nineteen Drone",
        "Drone",
        "Nineteenth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Nineteen");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 600.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Nineteenth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.52)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_nineteen_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Nineteen Bass",
        "Bass",
        "Nineteenth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.92)
        .set("sat.mix", 0.92)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Nineteen Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 790.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.92, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twenty_braam() -> Preset {
    let mut p = base(
        "Titan Twenty Braam",
        "Braam",
        "Twentieth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twenty Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 21.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 510.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twenty Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twenty_impact() -> Preset {
    let mut p = base(
        "Fissure Twenty Impact",
        "Impact",
        "Twentieth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twentieth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4750.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twentieth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 59.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_two_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-Two Riser",
        "Riser",
        "Twenty-second climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-second Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 69.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-second Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty_one() -> Preset {
    let mut p = base(
        "Viola Solo Twenty-One",
        "Strings",
        "Twenty-first viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.34)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_two_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-Two Percussion",
        "Percussion",
        "Twenty-second tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 162.0)
        .set("width.bass_mono", 162.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-second Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_two() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-Two",
        "Bell",
        "Twenty-second temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-second Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 22.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-second Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_three_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Three Tension",
        "Tension",
        "Twenty-third perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 60.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-third Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-third Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_two() -> Preset {
    let mut p = base(
        "Deep Current Twenty-Two",
        "Dark Ambient",
        "Twenty-second trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-second Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 590.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 880.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-second Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_seven() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Seven",
        "Hybrid",
        "Twenty-seventh-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 170.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-seventh Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-seventh Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.04)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-seventh Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-seventh Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 43 (Iter 158)

fn dune_sea_eighteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Eighteen Pad",
        "Pad",
        "Eighteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.90)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 2980.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_twenty_drone() -> Preset {
    let mut p = base(
        "Kiln Twenty Drone",
        "Drone",
        "Twentieth kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Twenty");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 610.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Twentieth Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.54)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_twenty_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Twenty Bass",
        "Bass",
        "Twentieth fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.94)
        .set("sat.mix", 0.94)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Twenty Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 800.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.94, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twenty_one_braam() -> Preset {
    let mut p = base(
        "Titan Twenty-One Braam",
        "Braam",
        "Twenty-first titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twenty Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 22.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 520.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twenty Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twenty_one_impact() -> Preset {
    let mut p = base(
        "Fissure Twenty-One Impact",
        "Impact",
        "Twenty-first fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twenty-first Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4850.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twenty-first Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 60.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_three_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-Three Riser",
        "Riser",
        "Twenty-third climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-third Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 70.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-third Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty_two() -> Preset {
    let mut p = base(
        "Viola Solo Twenty-Two",
        "Strings",
        "Twenty-second viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.35)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_three_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-Three Percussion",
        "Percussion",
        "Twenty-third tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 164.0)
        .set("width.bass_mono", 164.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-third Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_three() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-Three",
        "Bell",
        "Twenty-third temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-third Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 22.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-third Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_four_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Four Tension",
        "Tension",
        "Twenty-fourth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 58.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-fourth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-fourth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_three() -> Preset {
    let mut p = base(
        "Deep Current Twenty-Three",
        "Dark Ambient",
        "Twenty-third trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-third Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 600.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 890.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-third Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_eight() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Eight",
        "Hybrid",
        "Twenty-eighth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 172.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-eighth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-eighth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.08)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-eighth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-eighth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 44 (Iter 161)

fn dune_sea_nineteen_pad() -> Preset {
    let mut p = base(
        "Dune Sea Nineteen Pad",
        "Pad",
        "Nineteenth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.92)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 3000.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_twenty_one_drone() -> Preset {
    let mut p = base(
        "Kiln Twenty-One Drone",
        "Drone",
        "Twenty-first kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Twenty");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 620.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Twenty-first Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.56)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_twenty_one_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Twenty-One Bass",
        "Bass",
        "Twenty-first fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.96)
        .set("sat.mix", 0.96)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Twenty Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 810.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.96, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twenty_two_braam() -> Preset {
    let mut p = base(
        "Titan Twenty-Two Braam",
        "Braam",
        "Twenty-second titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twenty Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 23.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 530.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twenty Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twenty_two_impact() -> Preset {
    let mut p = base(
        "Fissure Twenty-Two Impact",
        "Impact",
        "Twenty-second fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twenty-second Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 4950.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twenty-second Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 61.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_four_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-Four Riser",
        "Riser",
        "Twenty-fourth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-fourth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 71.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-fourth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty_three() -> Preset {
    let mut p = base(
        "Viola Solo Twenty-Three",
        "Strings",
        "Twenty-third viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.36)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_four_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-Four Percussion",
        "Percussion",
        "Twenty-fourth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 166.0)
        .set("width.bass_mono", 166.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-fourth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_four() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-Four",
        "Bell",
        "Twenty-fourth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-fourth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 23.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-fourth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_five_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Five Tension",
        "Tension",
        "Twenty-fifth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 56.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-fifth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-fifth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_four() -> Preset {
    let mut p = base(
        "Deep Current Twenty-Four",
        "Dark Ambient",
        "Twenty-fourth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-fourth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 610.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 900.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-fourth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_twenty_nine() -> Preset {
    let mut p = base(
        "Blockbuster Twenty-Nine",
        "Hybrid",
        "Twenty-ninth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 174.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Twenty-ninth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Twenty-ninth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.12)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Twenty-ninth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Twenty-ninth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 45 (Iter 164)

fn dune_sea_twenty_pad() -> Preset {
    let mut p = base(
        "Dune Sea Twenty Pad",
        "Pad",
        "Twentieth dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.95)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 3020.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_twenty_two_drone() -> Preset {
    let mut p = base(
        "Kiln Twenty-Two Drone",
        "Drone",
        "Twenty-second kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Twenty");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 630.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Twenty-second Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.58)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_twenty_two_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Twenty-Two Bass",
        "Bass",
        "Twenty-second fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 0.98)
        .set("sat.mix", 0.98)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Twenty Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 820.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 0.98, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twenty_three_braam() -> Preset {
    let mut p = base(
        "Titan Twenty-Three Braam",
        "Braam",
        "Twenty-third titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twenty Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 24.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 540.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twenty Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twenty_three_impact() -> Preset {
    let mut p = base(
        "Fissure Twenty-Three Impact",
        "Impact",
        "Twenty-third fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twenty-third Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 5050.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twenty-third Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 62.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_five_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-Five Riser",
        "Riser",
        "Twenty-fifth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-fifth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 72.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-fifth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty_four() -> Preset {
    let mut p = base(
        "Viola Solo Twenty-Four",
        "Strings",
        "Twenty-fourth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.37)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_five_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-Five Percussion",
        "Percussion",
        "Twenty-fifth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 168.0)
        .set("width.bass_mono", 168.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-fifth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_five() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-Five",
        "Bell",
        "Twenty-fifth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-fifth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 23.5)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-fifth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_six_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Six Tension",
        "Tension",
        "Twenty-sixth perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 54.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-sixth Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-sixth Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_five() -> Preset {
    let mut p = base(
        "Deep Current Twenty-Five",
        "Dark Ambient",
        "Twenty-fifth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-fifth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 620.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 910.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-fifth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_thirty() -> Preset {
    let mut p = base(
        "Blockbuster Thirty",
        "Hybrid",
        "Thirtieth-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 176.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Thirtieth Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Thirtieth Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.16)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Thirtieth Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Thirtieth Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

// ---------------------------------------------------------------- Phase 16 batch 46 (Iter 167)

fn dune_sea_twenty_one_pad() -> Preset {
    let mut p = base(
        "Dune Sea Twenty-One Pad",
        "Pad",
        "Twenty-first dune swell: triangle seas over sub bedrock; sand, breathing, again.",
    );
    hall(&mut p, 10.0, 0.85, 0.42);
    p.set("master.gain", 0.380);
    let l = p.add_layer("Dune Sea Ten");
    l.set("a.wave1", 2.0)
        .set("a.level2", 0.55)
        .set("a.wave2", 3.0)
        .set("a.semi2", 12.0)
        .set("osc.uni", 3.0)
        .set("osc.detune", 12.0)
        .set("layer.drift", 0.3);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 2.98)
        .set("f1.res", 0.49)
        .set("f1.cutoff", 3040.0);
    pad_env(l, 2.9, 1.2, 0.9, 4.8);
    l.set("layer.send_rev", 0.6)
        .set("lfo1.rate", 0.08)
        .set("lfo1.shape", 7.0);
    l.modulate("lfo1", "f1.vowel", 0.29)
        .modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn kiln_twenty_three_drone() -> Preset {
    let mut p = base(
        "Kiln Twenty-Three Drone",
        "Drone",
        "Twenty-third kiln firing: cluster growl over pulsing sub; bricks hardening overnight, again.",
    );
    hall(&mut p, 6.0, 0.6, 0.55);
    p.set("width.bass_mono", 150.0).set("master.gain", 0.450);
    let l = p.add_layer("Kiln Twenty");
    l.set("osc.uni", 4.0)
        .set("osc.detune", 20.0)
        .set("a.level2", 0.7)
        .set("a.wave2", 1.0)
        .set("a.semi2", 7.0)
        .set("a.noise", 0.22)
        .choose("a.noise_type", "pink")
        .set("layer.drift", 0.35);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 640.0)
        .set("f1.res", 0.39)
        .set("f1.drive", 0.41);
    pad_env(l, 1.9, 1.0, 1.0, 4.0);
    l.set("layer.send_rev", 0.35).set("lfo1.rate", 0.1);
    l.modulate("lfo1", "f1.cutoff", 0.22)
        .modulate("modwheel", "f1.drive", 0.32);
    let s = p.add_layer("Twenty-third Kiln Pulse");
    s.set("a.wave1", 3.0)
        .set("layer.level", 0.65)
        .set("trem.rate", 1.60)
        .set("trem.depth", 0.43);
    pad_env(s, 1.9, 1.0, 1.0, 4.0);
    s.set("layer.send_rev", 0.2);
    macros(&mut p);
    p
}

fn sub_fuzz_twenty_three_bass() -> Preset {
    let mut p = base(
        "Sub Fuzz Twenty-Three Bass",
        "Bass",
        "Twenty-third fuzz sub: sine core, diode grit, square teeth; tiny speakers, huge intent, again.",
    );
    hall(&mut p, 2.0, 0.2, 0.6);
    p.choose("sat.mode", "diode")
        .set("sat.drive", 1.00)
        .set("sat.mix", 1.00)
        .set("width.bass_mono", 160.0)
        .set("master.gain", 0.500);
    let l = p.add_layer("Fuzz Twenty Sub");
    l.set("a.wave1", 3.0)
        .set("a.level2", 0.58)
        .set("a.wave2", 1.0)
        .set("a.pw", 0.49)
        .set("a.sub", 0.62)
        .set("layer.level", 1.0);
    l.choose("f1.type", "svf_lp")
        .set("f1.cutoff", 830.0)
        .set("f1.res", 0.22)
        .set("f1.env", 1.1)
        .set("f1.vel", 0.7);
    pad_env(l, 0.004, 0.5, 1.00, 0.8);
    l.set("layer.send_rev", 0.12);
    l.modulate("modwheel", "f1.cutoff", 0.3);
    macros(&mut p);
    p
}

fn titan_twenty_four_braam() -> Preset {
    let mut p = base(
        "Titan Twenty-Four Braam",
        "Braam",
        "Twenty-fourth titan: stack a sixth above the first, generator keel; mountains in conversation.",
    );
    hall(&mut p, 5.5, 0.65, 0.5);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 3.5)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let l = p.add_layer("Titan Twenty Stack");
    l.set("osc.uni", 7.0)
        .set("osc.detune", 30.0)
        .set("a.level2", 0.82)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.58)
        .set("layer.transpose", 25.0);
    l.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 550.0)
        .set("f1.res", 0.5)
        .set("f1.drive", 0.54)
        .set("f1.env", 4.4)
        .set("f1.vel", 1.0);
    pad_env(l, 0.05, 2.4, 0.66, 2.8);
    l.set("e2.a", 0.04)
        .set("e2.d", 2.0)
        .set("e2.s", 0.3)
        .set("layer.send_rev", 0.35);
    l.modulate("env2", "osc.detune", 0.26)
        .modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Titan Twenty Generator");
    b.choose("osc.mode", "cinematic")
        .choose("cine.kind", "braam")
        .set("cine.len", 6.0)
        .set("cine.tone", 0.61)
        .set("cine.drive", 0.56)
        .set("layer.level", 0.5);
    pad_env(b, 0.01, 1.0, 1.0, 2.5);
    b.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn fissure_twenty_four_impact() -> Preset {
    let mut p = base(
        "Fissure Twenty-Four Impact",
        "Impact",
        "Twenty-fourth fissure: crack splitting wider into sub-drop; the sheet calves again, louder.",
    );
    hall(&mut p, 5.0, 0.65, 0.45);
    p.set("width.bass_mono", 110.0)
        .set("comp.threshold", -17.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.460);
    let n = p.add_layer("Twenty-fourth Crack");
    n.set("a.wave1", 3.0)
        .set("a.level1", 0.0)
        .set("a.noise", 0.85)
        .choose("a.noise_type", "white")
        .set("layer.level", 0.65);
    n.choose("f1.type", "svf_bp")
        .set("f1.cutoff", 5150.0)
        .set("f1.res", 0.55)
        .set("f1.env", 2.0);
    pad_env(n, 0.001, 1.5, 0.1, 2.5);
    n.set("e2.a", 0.001)
        .set("e2.d", 0.8)
        .set("e2.s", 0.1)
        .set("layer.send_rev", 0.4);
    n.modulate("env2", "f1.cutoff", 0.44);
    let d = p.add_layer("Twenty-fourth Fissure Drop");
    d.choose("osc.mode", "cinematic")
        .choose("cine.kind", "subdrop")
        .set("cine.len", 3.5)
        .set("cine.span", 63.0)
        .set("layer.level", 0.85);
    pad_env(d, 0.01, 1.0, 1.0, 2.0);
    d.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn altitude_twenty_six_riser() -> Preset {
    let mut p = base(
        "Altitude Twenty-Six Riser",
        "Riser",
        "Twenty-sixth climb: soprano sine gliss over riser floor; cruising altitude, captain again.",
    );
    hall(&mut p, 7.0, 0.75, 0.38);
    p.set("rev.shimmer", 0.2).set("master.gain", 0.750);
    let c = p.add_layer("Twenty-sixth Altitude Gen");
    c.choose("osc.mode", "cinematic")
        .choose("cine.kind", "riser")
        .set("cine.len", 7.0)
        .set("cine.tone", 0.45)
        .set("cine.noise", 0.55)
        .set("cine.span", 73.0)
        .set("layer.level", 0.6);
    pad_env(c, 0.01, 1.0, 1.0, 2.0);
    c.set("layer.send_rev", 0.45);
    let s = p.add_layer("Twenty-sixth Altitude Sine");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", 12.0)
        .set("layer.level", 0.3);
    pad_env(s, 6.5, 1.0, 0.9, 2.0);
    s.set("e2.a", 6.5)
        .set("e2.d", 1.0)
        .set("e2.s", 0.85)
        .set("layer.send_rev", 0.55);
    s.modulate("env2", "osc.pitch", 0.82);
    macros(&mut p);
    p
}

fn viola_solo_twenty_five() -> Preset {
    let mut p = base(
        "Viola Solo Twenty-Five",
        "Strings",
        "Twenty-fifth viola solo: bowed melody with slow vibrato bloom; dusk, inner voice, once more.",
    );
    hall(&mut p, 5.5, 0.6, 0.45);
    p.set("master.gain", 0.500);
    let l = p.add_layer("Viola Solo Twenty");
    l.choose("osc.mode", "bowed")
        .set("phy.pos", 0.38)
        .set("phy.bright", 0.52)
        .set("phy.pressure", 0.48)
        .set("phy.speed", 0.52)
        .set("layer.level", 1.0);
    pad_env(l, 0.5, 0.6, 0.97, 2.0);
    l.set("layer.send_rev", 0.45)
        .set("lfo1.rate", 4.5)
        .set("lfo1.fade", 1.35);
    l.modulate("lfo1", "osc.pitch", 0.006)
        .modulate("expression", "phy.speed", 0.3)
        .modulate("aftertouch", "phy.bright", 0.32);
    macros(&mut p);
    p
}

fn tom_twenty_six_percussion() -> Preset {
    let mut p = base(
        "Tom Twenty-Six Percussion",
        "Percussion",
        "Twenty-sixth tom pattern: modal tubes in racing unisons; drumline hits corner again.",
    );
    hall(&mut p, 3.0, 0.45, 0.5);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.45)
        .set("arp.steps", 8.0)
        .set("master.bpm", 170.0)
        .set("width.bass_mono", 170.0)
        .set("master.gain", 0.490);
    for (i, (v, t)) in [1.0f32, 0.7, 0.9, 0.65, 1.0, 0.7, 0.85, 0.75]
        .iter()
        .zip([0i8, -3, -7, 0, -12, 0, -7, -10].iter())
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
        p.arp_steps[i].transpose = *t;
    }
    let t = p.add_layer("Twenty-sixth Toms");
    t.choose("osc.mode", "modal")
        .choose("md.set", "tube")
        .set("md.modes", 5.0)
        .set("md.strike", 0.92)
        .set("phy.decay", 2.8)
        .set("layer.level", 0.9);
    pad_env(t, 0.002, 0.8, 0.06, 1.2);
    t.set("layer.send_rev", 0.35);
    macros(&mut p);
    p
}

fn temple_bell_twenty_six() -> Preset {
    let mut p = base(
        "Temple Bell Twenty-Six",
        "Bell",
        "Twenty-sixth temple bell: deep modal bell with FM crown; evening ceremony, eighth sitting.",
    );
    hall(&mut p, 10.0, 0.85, 0.35);
    p.set("master.gain", 0.460);
    let b = p.add_layer("Twenty-sixth Temple Bell");
    b.choose("osc.mode", "modal")
        .choose("md.set", "bell")
        .set("md.modes", 14.0)
        .set("md.strike", 0.89)
        .set("phy.decay", 24.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.9);
    pad_env(b, 0.004, 2.2, 0.14, 5.0);
    b.set("layer.send_rev", 0.6);
    let f = p.add_layer("Twenty-sixth Crown FM");
    f.choose("osc.mode", "fm")
        .choose("fm.algo", "twin")
        .set("fm.ratio2", 3.5)
        .set("fm.ratio4", 8.9)
        .set("fm.level2", 0.41)
        .set("fm.level4", 0.16)
        .set("fm.dec2", 2.4)
        .set("fm.sus2", 0.12);
    pad_env(f, 0.004, 1.5, 0.08, 3.0);
    f.set("layer.send_rev", 0.55);
    macros(&mut p);
    p
}

fn perimeter_twenty_seven_tension() -> Preset {
    let mut p = base(
        "Perimeter Twenty-Seven Tension",
        "Tension",
        "Twenty-seventh perimeter watch: slow klaxon pulse over fence hum; dawn shift, still listening.",
    );
    hall(&mut p, 4.0, 0.5, 0.52);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 7.0)
        .set("arp.gate", 0.7)
        .set("arp.steps", 4.0)
        .set("master.bpm", 52.0)
        .set("width.bass_mono", 140.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.82, 0.97, 0.88].iter().enumerate() {
        p.arp_steps[i].vel = *v;
    }
    let l = p.add_layer("Twenty-seventh Perimeter Klaxon");
    l.set("a.wave1", 1.0)
        .set("a.pw", 0.4)
        .set("a.level2", 0.7)
        .set("a.wave2", 0.0)
        .set("a.semi2", 1.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 13.0);
    l.choose("f1.type", "formant")
        .set("f1.vowel", 0.7)
        .set("f1.res", 0.65)
        .set("f1.cutoff", 3410.0);
    pad_env(l, 0.01, 0.2, 0.0, 0.3);
    l.set("layer.send_rev", 0.35)
        .set("lfo1.rate", 0.47)
        .set("lfo1.shape", 1.0);
    l.modulate("lfo1", "f1.vowel", 0.3);
    let s = p.add_layer("Twenty-seventh Fence Hum");
    s.set("a.wave1", 3.0)
        .set("layer.transpose", -12.0)
        .set("layer.level", 0.65);
    pad_env(s, 0.01, 0.4, 0.0, 0.5);
    s.set("layer.send_rev", 0.25);
    macros(&mut p);
    p
}

fn deep_current_twenty_six() -> Preset {
    let mut p = base(
        "Deep Current Twenty-Six",
        "Dark Ambient",
        "Twenty-sixth trench current: granular tide over formant sub; pressure holds, patient, eternal.",
    );
    hall(&mut p, 11.0, 0.85, 0.5);
    p.set("width.bass_mono", 160.0).set("master.gain", 0.320);
    let g = p.add_layer("Twenty-sixth Current");
    g.choose("osc.mode", "granular")
        .choose("gr.source", "noise")
        .set("gr.size", 630.0)
        .set("gr.density", 11.0)
        .set("gr.pos_jit", 0.28)
        .set("gr.pitch", -12.0)
        .set("gr.pitch_jit", 0.08)
        .set("gr.spread", 0.7)
        .set("gr.scan", 0.018)
        .set("layer.level", 0.85);
    g.choose("f1.type", "svf_lp").set("f1.cutoff", 920.0);
    pad_env(g, 3.5, 1.0, 1.0, 6.0);
    g.set("layer.send_rev", 0.55).set("lfo1.rate", 0.045);
    g.modulate("lfo1", "f1.cutoff", 0.39);
    let s = p.add_layer("Twenty-sixth Trench Stack");
    s.set("a.wave1", 3.0)
        .set("a.level2", 0.5)
        .set("a.wave2", 3.0)
        .set("a.semi2", 7.0)
        .set("layer.transpose", -12.0)
        .set("osc.uni", 2.0)
        .set("osc.detune", 3.0)
        .set("layer.level", 0.6);
    pad_env(s, 3.5, 1.0, 1.0, 6.0);
    s.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

fn blockbuster_thirty_one() -> Preset {
    let mut p = base(
        "Blockbuster Thirty-One",
        "Hybrid",
        "Thirty-first-act stack: pulse strings + choir + CC1 braam + impact; the saga goes to thirteen.",
    );
    hall(&mut p, 6.0, 0.7, 0.45);
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.5)
        .set("arp.steps", 8.0)
        .set("master.bpm", 178.0)
        .set("width.bass_mono", 120.0)
        .set("comp.threshold", -16.0)
        .set("comp.ratio", 4.0)
        .set("comp.makeup", 3.0)
        .set("master.gain", 0.440);
    for (i, v) in [1.0, 0.55, 0.78, 0.55, 0.95, 0.55, 0.82, 0.68]
        .iter()
        .enumerate()
    {
        p.arp_steps[i].vel = *v;
    }
    let s = p.add_layer("Thirty-first Pulse Strings");
    s.set("osc.uni", 4.0)
        .set("osc.detune", 14.0)
        .set("layer.level", 0.65);
    s.choose("f1.type", "ladder_lp12")
        .set("f1.cutoff", 1650.0)
        .set("f1.res", 0.16)
        .set("f1.env", 1.7)
        .set("f1.vel", 1.0);
    pad_env(s, 0.008, 0.2, 0.3, 0.8);
    s.set("layer.send_rev", 0.35);
    let c = p.add_layer("Thirty-first Choir");
    c.set("osc.uni", 3.0)
        .set("osc.detune", 10.0)
        .set("a.level2", 0.45)
        .set("a.wave2", 1.0)
        .set("a.semi2", 12.0);
    c.choose("f1.type", "formant")
        .set("f1.vowel", 2.20)
        .set("f1.res", 0.5)
        .set("f1.cutoff", 4210.0);
    pad_env(c, 2.2, 1.0, 0.94, 3.5);
    c.set("layer.send_rev", 0.6);
    c.modulate("modwheel", "f1.cutoff", 0.3);
    let b = p.add_layer("Thirty-first Braam");
    b.set("osc.uni", 6.0)
        .set("osc.detune", 28.0)
        .set("a.level2", 0.8)
        .set("a.wave2", 1.0)
        .set("a.semi2", -12.0)
        .set("a.sub", 0.6)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.42)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.25)
        .set("layer.level", 0.85);
    b.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 395.0)
        .set("f1.res", 0.44)
        .set("f1.drive", 0.5)
        .set("f1.env", 3.8)
        .set("f1.vel", 1.0);
    pad_env(b, 0.06, 1.8, 0.75, 2.2);
    b.set("layer.send_rev", 0.4);
    let i = p.add_layer("Thirty-first Impact");
    i.choose("osc.mode", "cinematic")
        .choose("cine.kind", "impact")
        .set("cine.len", 3.0)
        .set("cine.tone", 0.6)
        .set("cine.noise", 0.7)
        .set("layer.level", 0.65)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.68)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.15);
    pad_env(i, 0.01, 1.0, 1.0, 2.0);
    i.set("layer.send_rev", 0.4);
    macros(&mut p);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_least_thirty_unique_presets() {
        let all = all();
        assert!(all.len() >= 30, "{} presets", all.len());
        let mut names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(n, names.len(), "duplicate preset names");
    }

    #[test]
    fn all_presets_roundtrip_through_json_and_validate() {
        for p in all() {
            let s = io::to_json(&p);
            let rep = io::validate(&s);
            assert!(rep.ok(), "{}: {:?}", p.name, rep.errors);
            let q = io::from_json(&s).unwrap();
            assert_eq!(q.name, p.name);
            assert_eq!(q.global, p.global, "{}", p.name);
            assert_eq!(q.layers.len(), p.layers.len());
            for (a, b) in q.layers.iter().zip(p.layers.iter()) {
                assert_eq!(a.p, b.p, "{}", p.name);
            }
            assert_eq!(q.macro_maps, p.macro_maps);
        }
    }

    #[test]
    fn categories_cover_the_brief() {
        let cats: std::collections::HashSet<String> =
            all().into_iter().map(|p| p.category).collect();
        for c in [
            "Pad",
            "Drone",
            "Braam",
            "Riser",
            "Impact",
            "Texture",
            "Strings",
            "Percussion",
            "Bass",
            "Arp",
            "Bell",
            "Choir",
            "Dark Ambient",
            "Tension",
        ] {
            assert!(cats.contains(c), "missing category {c}");
        }
    }
}
