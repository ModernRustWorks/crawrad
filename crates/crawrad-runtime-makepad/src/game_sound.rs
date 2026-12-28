//! Sound for a game, made from numbers: no audio files to ship. A handler says
//! what is heard, as it says what is drawn; the frame hands it to the mixer.
//!
//! ```
//! use crawrad_runtime_makepad::game::{Sound, Tone, Wave};
//!
//! let mut sound = Sound::default();
//! // Once: a beep that rises.
//! sound.play(Tone::new(Wave::Sine, 440.0, 0.3).sliding_to(880.0));
//! // For as long as every frame asks for it: an engine.
//! sound.hold("engine", Tone::new(Wave::Saw, 90.0, 0.0).volume(0.2));
//! assert_eq!((sound.effects().len(), sound.held().len()), (1, 1));
//! ```

use std::sync::{Arc, Mutex, PoisonError};

use makepad_widgets::*;

/// Samples in a second: the platform opens every output at this rate.
const RATE: f64 = 48_000.0;
/// The most effects heard at once; the oldest one gives its place.
const MOST_EFFECTS: usize = 24;
/// How long an effect takes to reach its volume, so that it does not click.
const ATTACK: f64 = 0.004;
/// How soon a held sound reaches a new pitch or volume, in seconds.
const GLIDE: f64 = 0.03;
/// A held sound nobody asks for in this time goes silent: the game stopped.
const FORGOTTEN: f64 = 0.25;
/// Where the harsh top of a square, a saw or a noise is cut, in hertz.
const SOFTEN: f64 = 2_400.0;

/// The colour of a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// Round and clean: bells, beeps.
    Sine,
    /// Hollow: the sound of the first consoles.
    Square,
    /// Rough: engines.
    Saw,
    /// No note at all: bumps, wind, an explosion. A low pitch rumbles.
    Noise,
}

/// One sound: its wave, its pitch in hertz, how long and how loud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub wave: Wave,
    pub from: f64,
    pub to: f64,
    pub seconds: f64,
    /// From 0 (silent) to 1.
    pub volume: f64,
}

impl Tone {
    /// A sound of one pitch, at half of the volume.
    pub fn new(wave: Wave, hertz: f64, seconds: f64) -> Self {
        Self {
            wave,
            from: hertz,
            to: hertz,
            seconds,
            volume: 0.5,
        }
    }

    /// The pitch goes to `hertz` while it plays.
    pub fn sliding_to(mut self, hertz: f64) -> Self {
        self.to = hertz;
        self
    }

    /// How loud, from 0 to 1.
    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }
}

/// What a frame of the game wants heard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sound {
    effects: Vec<Tone>,
    held: Vec<(&'static str, Tone)>,
}

impl Sound {
    /// Plays `tone` once, over whatever is already heard.
    pub fn play(&mut self, tone: Tone) {
        self.effects.push(tone);
    }

    /// Keeps the sound called `name` going. Ask again in every frame, with the
    /// pitch and the volume of now; the frame that does not ask ends it.
    pub fn hold(&mut self, name: &'static str, tone: Tone) {
        self.held.retain(|(held, _)| *held != name);
        self.held.push((name, tone));
    }

    /// The effects this frame starts.
    pub fn effects(&self) -> &[Tone] {
        &self.effects
    }

    /// The sounds this frame keeps going.
    pub fn held(&self) -> &[(&'static str, Tone)] {
        &self.held
    }
}

/// Turns a pitch into samples.
#[derive(Clone, Debug)]
struct Oscillator {
    wave: Wave,
    phase: f64,
    noise: u32,
    level: f64,
    soft: f64,
}

impl Oscillator {
    fn new(wave: Wave) -> Self {
        Self {
            wave,
            phase: 0.0,
            noise: 0x9e37_79b9,
            level: 0.0,
            soft: 0.0,
        }
    }

    fn next(&mut self, hertz: f64) -> f64 {
        self.phase += hertz.clamp(0.0, RATE * 0.5) / RATE;
        let turned = self.phase >= 1.0;
        self.phase = self.phase.fract();
        let raw = match self.wave {
            Wave::Sine => return (self.phase * std::f64::consts::TAU).sin(),
            Wave::Square if self.phase < 0.5 => 1.0,
            Wave::Square => -1.0,
            Wave::Saw => self.phase * 2.0 - 1.0,
            Wave::Noise => {
                if turned {
                    self.noise ^= self.noise << 13;
                    self.noise ^= self.noise >> 17;
                    self.noise ^= self.noise << 5;
                    self.level = f64::from(self.noise) / f64::from(u32::MAX) * 2.0 - 1.0;
                }
                self.level
            }
        };
        self.soft += (raw - self.soft) * (SOFTEN * std::f64::consts::TAU / RATE).min(1.0);
        self.soft
    }
}

struct Effect {
    tone: Tone,
    age: f64,
    wave: Oscillator,
}

struct Held {
    name: &'static str,
    wanted: Tone,
    hertz: f64,
    volume: f64,
    wave: Oscillator,
}

/// Mixes the sounds of a game. The frame writes to it, the sound card reads.
#[derive(Default)]
pub struct Mixer {
    effects: Vec<Effect>,
    held: Vec<Held>,
    since_heard: f64,
}

impl Mixer {
    /// Takes in what a frame wants heard.
    pub fn hear(&mut self, sound: &Sound) {
        self.since_heard = 0.0;
        // A sound of no length has nothing to be heard.
        for tone in sound.effects.iter().filter(|tone| tone.seconds > 0.0) {
            if self.effects.len() == MOST_EFFECTS {
                self.effects.remove(0);
            }
            self.effects.push(Effect {
                tone: *tone,
                age: 0.0,
                wave: Oscillator::new(tone.wave),
            });
        }
        for held in &mut self.held {
            held.wanted.volume = 0.0;
        }
        for (name, tone) in &sound.held {
            match self.held.iter_mut().find(|held| held.name == *name) {
                Some(held) => {
                    held.wanted = *tone;
                    held.wave.wave = tone.wave;
                }
                None => self.held.push(Held {
                    name,
                    wanted: *tone,
                    hertz: tone.from,
                    volume: 0.0,
                    wave: Oscillator::new(tone.wave),
                }),
            }
        }
    }

    /// The next sample, from -1 to 1.
    fn next(&mut self) -> f64 {
        const STEP: f64 = 1.0 / RATE;
        self.since_heard += STEP;
        let mut sum = 0.0;
        for effect in &mut self.effects {
            let Tone { from, to, .. } = effect.tone;
            let part = effect.age / effect.tone.seconds;
            let loud = (effect.age / ATTACK).min(1.0) * (1.0 - part);
            sum += effect.wave.next(from + (to - from) * part) * loud * effect.tone.volume;
            effect.age += STEP;
        }
        self.effects
            .retain(|effect| effect.age < effect.tone.seconds);

        let forgotten = self.since_heard > FORGOTTEN;
        for held in &mut self.held {
            let volume = if forgotten { 0.0 } else { held.wanted.volume };
            held.volume += (volume - held.volume) * (STEP / GLIDE);
            held.hertz += (held.wanted.from - held.hertz) * (STEP / GLIDE);
            sum += held.wave.next(held.hertz) * held.volume;
        }
        self.held
            .retain(|held| held.volume > 1e-4 || (!forgotten && held.wanted.volume > 0.0));
        // Many sounds at once get dense, and never leave the range.
        sum.tanh()
    }

    /// Fills `buffer` with what comes next, the same in every channel.
    pub fn fill(&mut self, buffer: &mut AudioBuffer) {
        for frame in 0..buffer.frame_count() {
            let sample = self.next() as f32;
            for channel in 0..buffer.channel_count() {
                buffer.channel_mut(channel)[frame] = sample;
            }
        }
    }
}

/// The way from a game to the sound card, opened by its first sound: a silent
/// game never touches the card.
#[derive(Default)]
pub(crate) struct Speaker {
    mixer: Option<Arc<Mutex<Mixer>>>,
}

impl Speaker {
    /// Follows the default output: the first one, and the one plugged in later.
    pub(crate) fn follow(&self, cx: &mut Cx, event: &Event) {
        if let Event::AudioDevices(devices) = event
            && self.mixer.is_some()
        {
            cx.use_audio_outputs(&devices.default_output());
        }
    }

    pub(crate) fn play(&mut self, cx: &mut Cx, sound: &Sound) {
        if self.mixer.is_none() && *sound == Sound::default() {
            return;
        }
        let mixer = self.mixer.get_or_insert_with(|| {
            let mixer = Arc::new(Mutex::new(Mixer::default()));
            let heard = mixer.clone();
            // The platform answers with `AudioDevices`, and `follow` picks one.
            cx.audio_output(0, move |_info, buffer| {
                let mut mixer = heard.lock().unwrap_or_else(PoisonError::into_inner);
                mixer.fill(buffer);
            });
            mixer
        });
        let mut mixer = mixer.lock().unwrap_or_else(PoisonError::into_inner);
        mixer.hear(sound);
    }
}

#[cfg(test)]
#[path = "test/game_sound/test.rs"]
mod tests;
