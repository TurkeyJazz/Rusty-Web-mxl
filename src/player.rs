use web_sys::{
    AudioContext,
    OscillatorType
};

pub fn note_to_midi(
    step: &str,
    octave: u8,
) -> u8 {
    let semitone = match step {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => 0,
    };

    ((octave + 1) * 12 + semitone) as u8
}

pub fn midi_to_freq(
    midi: u8
) -> f32 {
    440.0 * (2.0f32).powf((midi as f32 - 69.0) / 12.0)
}

pub fn play_note(freq: f32) {
    let ctx = AudioContext::new().unwrap();
    let osc = ctx.create_oscillator().unwrap();

    osc.frequency().set_value(freq);
    osc.set_type(OscillatorType::Sine);

    osc.connect_with_audio_node(&ctx.destination()).unwrap();

    osc.start().unwrap();

    osc.stop_with_when(ctx.current_time() + 0.5).unwrap();
}