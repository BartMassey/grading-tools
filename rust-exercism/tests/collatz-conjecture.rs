use submission::collatz;

#[test]
fn zero_is_invalid_and_one_is_done() {
    assert_eq!(collatz(0), None);
    assert_eq!(collatz(1), Some(0));
}

#[test]
fn powers_of_two() {
    assert_eq!(collatz(2), Some(1));
    assert_eq!(collatz(1024), Some(10));
}

#[test]
fn mixed_odd_and_even_steps() {
    assert_eq!(collatz(12), Some(9));
    assert_eq!(collatz(27), Some(111));
}
