use basics_fizzbuzz::fizzbuzz;

#[test]
fn empty() {
    assert_eq!(fizzbuzz(0), "");
}

#[test]
fn five() {
    assert_eq!(fizzbuzz(5), "1 2 Fizz 4 Buzz");
}

#[test]
fn fifteen_ends_with_fizzbuzz() {
    assert!(fizzbuzz(15).ends_with("14 FizzBuzz"));
}
