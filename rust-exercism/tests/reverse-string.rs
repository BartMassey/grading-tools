use submission::reverse;

#[test]
fn empty_and_single_character() {
    assert_eq!(reverse(""), "");
    assert_eq!(reverse("x"), "x");
}

#[test]
fn words_spaces_and_punctuation() {
    assert_eq!(reverse("Rust is fun!"), "!nuf si tsuR");
    assert_eq!(reverse("racecar"), "racecar");
}

#[test]
fn unicode_characters() {
    assert_eq!(reverse("水🙂é"), "é🙂水");
}
