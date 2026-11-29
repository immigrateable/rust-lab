use tracing::{Level, debug, error, info, info_span, warn};
use variant::count_levels;

#[test]
fn counts_per_level() {
    let counts = count_levels(|| {
        info!("a");
        info!("b");
        let _s = info_span!("not an event").entered();
        warn!("c");
        error!(x = 1, "d");
        debug!("e");
    });
    assert_eq!(counts.get(&Level::INFO), Some(&2));
    assert_eq!(counts.get(&Level::WARN), Some(&1));
    assert_eq!(counts.get(&Level::ERROR), Some(&1));
    assert_eq!(counts.get(&Level::DEBUG), Some(&1));
    assert_eq!(counts.get(&Level::TRACE), None);
    assert!(count_levels(|| {}).is_empty());
}
