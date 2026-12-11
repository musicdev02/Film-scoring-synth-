//! Live playback: cpal audio output + midir MIDI input. Compiled only with `--features realtime`.
//!
//! The audio callback owns the synth. MIDI (and anything else) reaches it through a bounded
//! `std::sync::mpsc::sync_channel` (a preallocated ring buffer) that the callback drains with
//! `try_recv`, so the audio thread never blocks on a lock and never allocates or frees. (An
//! unbounded channel is a linked list whose blocks the receiver frees.)

use crate::args::Args;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use filmsynth_engine::{Event, Synth, SynthConfig};
use std::sync::mpsc::{sync_channel, Receiver};

const MAX_FRAMES: usize = 16384;
/// Events buffered between the MIDI thread and the audio callback (extra events are dropped).
const QUEUE: usize = 4096;

fn decode_midi(bytes: &[u8]) -> Option<Event> {
    let st = *bytes.first()?;
    let ch = st & 0x0F;
    let d1 = bytes.get(1).copied().unwrap_or(0) & 0x7F;
    let d2 = bytes.get(2).copied().unwrap_or(0) & 0x7F;
    match st & 0xF0 {
        0x80 => Some(Event::NoteOff { ch, note: d1 }),
        0x90 if d2 == 0 => Some(Event::NoteOff { ch, note: d1 }),
        0x90 => Some(Event::NoteOn {
            ch,
            note: d1,
            vel: d2,
        }),
        0xA0 => Some(Event::PolyPressure {
            ch,
            note: d1,
            val: d2 as f32 / 127.0,
        }),
        0xB0 => Some(Event::Cc {
            ch,
            cc: d1,
            val: d2,
        }),
        0xD0 => Some(Event::ChannelPressure {
            ch,
            val: d1 as f32 / 127.0,
        }),
        0xE0 => {
            let v = ((d2 as i32) << 7 | d1 as i32) - 8192;
            Some(Event::PitchBend {
                ch,
                val: (v as f32 / 8192.0).clamp(-1.0, 1.0),
            })
        }
        _ => None,
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut synth: Synth,
    rx: Receiver<Event>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let mut left = vec![0.0f32; MAX_FRAMES];
    let mut right = vec![0.0f32; MAX_FRAMES];
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                while let Ok(ev) = rx.try_recv() {
                    synth.schedule(0, ev);
                }
                let frames = data.len() / channels;
                let mut done = 0;
                while done < frames {
                    let n = (frames - done).min(MAX_FRAMES);
                    synth.process(&mut left[..n], &mut right[..n]);
                    for i in 0..n {
                        let frame = &mut data[(done + i) * channels..(done + i + 1) * channels];
                        if channels == 1 {
                            frame[0] = T::from_sample(0.5 * (left[i] + right[i]));
                        } else {
                            frame[0] = T::from_sample(left[i]);
                            frame[1] = T::from_sample(right[i]);
                            for x in frame.iter_mut().skip(2) {
                                *x = T::from_sample(0.0);
                            }
                        }
                    }
                    done += n;
                }
            },
            |e| eprintln!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| e.to_string())
}

pub fn main(args: &Args) -> Result<(), String> {
    let host = cpal::default_host();
    if args.flag("list") {
        println!("audio outputs:");
        for d in host.output_devices().map_err(|e| e.to_string())? {
            println!("  {}", d.name().unwrap_or_default());
        }
        let midi = midir::MidiInput::new("filmsynth").map_err(|e| e.to_string())?;
        println!("midi inputs:");
        for (i, p) in midi.ports().iter().enumerate() {
            println!("  {i}: {}", midi.port_name(p).unwrap_or_default());
        }
        return Ok(());
    }
    let device = host
        .default_output_device()
        .ok_or("no default audio output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let preset = crate::load_preset(args.get("preset").unwrap_or("Vast Strings"))?;
    let mut synth = Synth::new(SynthConfig {
        sample_rate: config.sample_rate.0 as f32,
        ..Default::default()
    });
    synth.load_preset(&preset);
    let (tx, rx) = sync_channel::<Event>(QUEUE);
    let stream = match format {
        SampleFormat::F32 => build_stream::<f32>(&device, &config, synth, rx)?,
        SampleFormat::I16 => build_stream::<i16>(&device, &config, synth, rx)?,
        SampleFormat::U16 => build_stream::<u16>(&device, &config, synth, rx)?,
        other => return Err(format!("unsupported device sample format {other:?}")),
    };
    // MIDI input is optional: without a port the synth can still be driven by the demo notes.
    let midi_in = midir::MidiInput::new("filmsynth").map_err(|e| e.to_string())?;
    let ports = midi_in.ports();
    let _conn = if ports.is_empty() {
        eprintln!("no MIDI input ports found; playing a test chord instead");
        for n in [48u8, 55, 60, 63] {
            let _ = tx.try_send(Event::NoteOn {
                ch: 0,
                note: n,
                vel: 90,
            });
        }
        None
    } else {
        let idx = args.num("midi-port", 0.0)? as usize;
        let port = ports.get(idx).ok_or("MIDI port index out of range")?;
        eprintln!(
            "MIDI input: {}",
            midi_in.port_name(port).unwrap_or_default()
        );
        let tx2 = tx.clone();
        Some(
            midi_in
                .connect(
                    port,
                    "filmsynth-in",
                    move |_, bytes, _| {
                        if let Some(ev) = decode_midi(bytes) {
                            let _ = tx2.try_send(ev);
                        }
                    },
                    (),
                )
                .map_err(|e| e.to_string())?,
        )
    };
    stream.play().map_err(|e| e.to_string())?;
    eprintln!(
        "playing '{}' at {} Hz; press Enter to quit",
        preset.name, config.sample_rate.0
    );
    let secs = args.num("seconds", 0.0)?;
    if secs > 0.0 {
        std::thread::sleep(std::time::Duration::from_secs_f32(secs));
    } else {
        let mut s = String::new();
        let _ = std::io::stdin().read_line(&mut s);
    }
    Ok(())
}
