use mod_parsons::format::srt_time;
use mod_parsons::shift;

#[test]
fn public_api() {
    assert_eq!(shift(500, -800), 0);
    assert_eq!(shift(1000, 250), 1250);
    assert_eq!(srt_time(3_723_004), "01:02:03,004");
}
