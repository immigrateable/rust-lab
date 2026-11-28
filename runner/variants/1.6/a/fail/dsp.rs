// Calling the private dsp module from outside
#[test]
fn dsp() {
    let _ = variant::dsp::gain(1, 1);
}
