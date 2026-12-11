use submission::brackets_are_balanced;

#[test]
fn empty_and_non_brackets() {
    assert!(brackets_are_balanced(""));
    assert!(brackets_are_balanced("Rust 123 + 水"));
}

#[test]
fn nested_and_adjacent_pairs() {
    assert!(brackets_are_balanced("{a + [b * (c)]} ()[]{}"));
}

#[test]
fn invalid_order_and_unclosed_pairs() {
    for input in ["([)]", ")(", "{]", "((", "[]]"] {
        assert!(!brackets_are_balanced(input), "input: {input:?}");
    }
}
