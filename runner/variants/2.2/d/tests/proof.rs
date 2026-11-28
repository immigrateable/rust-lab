use std::collections::BTreeMap;
use variant::describe;

#[test]
fn describes() {
    let m = BTreeMap::from([("volumen", 80), ("brillo", 5)]);
    assert_eq!(describe(&m), "brillo=5, volumen=80");
    let m = BTreeMap::from([(2, 'b'), (1, 'a')]);
    assert_eq!(describe(&m), "1=a, 2=b");
    assert_eq!(describe(&BTreeMap::<u8, u8>::new()), "");
}
