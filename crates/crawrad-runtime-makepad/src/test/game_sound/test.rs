use super::*;

fn heard(mixer: &mut Mixer, seconds: f64) -> Vec<f32> {
    let mut buffer = AudioBuffer::new_with_size((seconds * RATE) as usize, 2);
    mixer.fill(&mut buffer);
    assert_eq!(
        buffer.channel(0),
        buffer.channel(1),
        "both ears hear the same"
    );
    buffer.channel(0).to_vec()
}

fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |top, s| top.max(s.abs()))
}

/// How many times a second the sound goes from below zero to above it.
fn pitch(samples: &[f32]) -> f64 {
    let ups = samples.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0);
    ups.count() as f64 * RATE / samples.len() as f64
}

fn frame(tones: &[Tone], held: Option<Tone>) -> Sound {
    let mut sound = Sound::default();
    tones.iter().for_each(|tone| sound.play(*tone));
    if let Some(tone) = held {
        sound.hold("engine", tone);
    }
    sound
}

#[test]
fn nothing_asked_is_silence() {
    assert_eq!(loudest(&heard(&mut Mixer::default(), 0.1)), 0.0);
}

#[test]
fn an_effect_is_heard_at_its_pitch_and_ends() {
    let mut mixer = Mixer::default();
    mixer.hear(&frame(&[Tone::new(Wave::Sine, 440.0, 0.5)], None));
    let during = heard(&mut mixer, 0.5);
    assert!(loudest(&during) > 0.4, "{}", loudest(&during));
    assert!((pitch(&during) - 440.0).abs() < 5.0, "{}", pitch(&during));
    assert!(during[0].abs() < 0.01, "it starts without a click");
    assert!(loudest(&during[during.len() - 50..]) < 0.01, "and ends so");
    heard(&mut mixer, 0.01);
    assert!(mixer.effects.is_empty());
}

#[test]
fn an_effect_slides_to_its_last_pitch() {
    let mut mixer = Mixer::default();
    let tone = Tone::new(Wave::Sine, 200.0, 1.0).sliding_to(800.0);
    mixer.hear(&frame(&[tone], None));
    let all = heard(&mut mixer, 1.0);
    assert!(pitch(&all[..4_800]) < 300.0);
    assert!(pitch(&all[38_400..43_200]) > 650.0);
}

#[test]
fn a_held_sound_goes_on_while_asked_and_follows_the_pitch() {
    let mut mixer = Mixer::default();
    let mut last = Vec::new();
    for step in 0..60 {
        let hertz = if step < 30 { 100.0 } else { 300.0 };
        mixer.hear(&frame(&[], Some(Tone::new(Wave::Saw, hertz, 0.0))));
        last = heard(&mut mixer, 1.0 / 60.0);
        assert!(step < 15 || loudest(&last) > 0.3, "silent at frame {step}");
        assert_eq!(mixer.held.len(), 1);
    }
    assert!((pitch(&last) - 300.0).abs() < 61.0, "{}", pitch(&last));
}

#[test]
fn the_frame_that_does_not_ask_ends_a_held_sound() {
    let mut mixer = Mixer::default();
    mixer.hear(&frame(&[], Some(Tone::new(Wave::Saw, 100.0, 0.0))));
    heard(&mut mixer, 0.2);
    mixer.hear(&Sound::default());
    heard(&mut mixer, 0.4);
    assert!(mixer.held.is_empty());
}

#[test]
fn a_game_that_stops_goes_silent() {
    let mut mixer = Mixer::default();
    mixer.hear(&frame(&[], Some(Tone::new(Wave::Saw, 100.0, 0.0))));
    assert!(loudest(&heard(&mut mixer, 0.2)) > 0.3);
    heard(&mut mixer, 0.5);
    assert_eq!(loudest(&heard(&mut mixer, 0.1)), 0.0);
}

#[test]
fn many_loud_sounds_stay_in_range_and_have_a_limit() {
    let mut mixer = Mixer::default();
    let tone = Tone::new(Wave::Square, 220.0, 1.0).volume(1.0);
    mixer.hear(&frame(&[tone; MOST_EFFECTS + 10], None));
    assert_eq!(mixer.effects.len(), MOST_EFFECTS);
    assert!(loudest(&heard(&mut mixer, 0.5)) <= 1.0);
}

#[test]
fn an_effect_without_length_or_pitch_makes_no_broken_sample() {
    let mut mixer = Mixer::default();
    let empty = Tone::new(Wave::Noise, 0.0, 0.0);
    mixer.hear(&frame(&[empty, Tone::new(Wave::Saw, -5.0, 0.1)], None));
    assert!(heard(&mut mixer, 0.2).iter().all(|s| s.is_finite()));
}

#[test]
fn the_same_name_is_one_sound() {
    let mut sound = Sound::default();
    sound.hold("engine", Tone::new(Wave::Saw, 90.0, 0.0));
    sound.hold("engine", Tone::new(Wave::Saw, 120.0, 0.0));
    assert_eq!(sound.held().len(), 1);
    assert_eq!(sound.held()[0].1.from, 120.0);
}
