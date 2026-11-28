use variant::{Speed, SpeedError};

#[test]
fn parses() {
    assert_eq!("1.5x".parse::<Speed>(), Ok(Speed(150)));
    assert_eq!(" 0.75x ".parse::<Speed>(), Ok(Speed(75)));
    assert_eq!("2x".parse::<Speed>(), Ok(Speed(200)));
    assert_eq!("0.5x".parse::<Speed>(), Ok(Speed(50)));
}

#[test]
fn errors() {
    assert_eq!("1.5".parse::<Speed>(), Err(SpeedError::NoX));
    assert!(matches!("fastx".parse::<Speed>(), Err(SpeedError::Bad(_))));
    assert_eq!("3x".parse::<Speed>(), Err(SpeedError::OutOfRange));
    assert_eq!("0.25x".parse::<Speed>(), Err(SpeedError::OutOfRange));
    assert_eq!("NaNx".parse::<Speed>(), Err(SpeedError::OutOfRange));
}
