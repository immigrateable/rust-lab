// Naming the private model module from outside
#[test]
fn model() {
    let _ = variant::model::Clip {
        at_ms: 0,
        len_ms: 0,
    };
}
