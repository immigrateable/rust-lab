use variant::Clip;
use variant::mix::duck;

#[test]
fn public_api() {
    assert_eq!(duck(&Clip::new(100)).volume(), 30);
}
