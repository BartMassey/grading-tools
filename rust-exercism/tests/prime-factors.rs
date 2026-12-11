use submission::factors;

#[test]
fn unit_and_prime() {
    assert_eq!(factors(1), Vec::<u64>::new());
    assert_eq!(factors(97), vec![97]);
}

#[test]
fn repeated_factors() {
    assert_eq!(factors(64), vec![2, 2, 2, 2, 2, 2]);
    assert_eq!(factors(729), vec![3, 3, 3, 3, 3, 3]);
}

#[test]
fn mixed_factors_in_order() {
    assert_eq!(factors(360), vec![2, 2, 2, 3, 3, 5]);
    assert_eq!(factors(901), vec![17, 53]);
}
