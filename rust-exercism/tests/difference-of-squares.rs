use submission::{difference, square_of_sum, sum_of_squares};

#[test]
fn zero_and_one() {
    for n in [0, 1] {
        assert_eq!(square_of_sum(n), n);
        assert_eq!(sum_of_squares(n), n);
        assert_eq!(difference(n), 0);
    }
}

#[test]
fn small_range() {
    assert_eq!(square_of_sum(5), 225);
    assert_eq!(sum_of_squares(5), 55);
    assert_eq!(difference(5), 170);
}

#[test]
fn larger_range() {
    assert_eq!(square_of_sum(100), 25_502_500);
    assert_eq!(sum_of_squares(100), 338_350);
    assert_eq!(difference(100), 25_164_150);
}
