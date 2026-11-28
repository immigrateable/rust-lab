// Changing the inner value of a valid Volume from outside
#[test]
fn change() {
    if let Some(mut v) = variant::Volume::new(1) {
        v.0 = 200;
    }
}
