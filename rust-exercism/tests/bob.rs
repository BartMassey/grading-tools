use submission::reply;

#[test]
fn silence_and_ordinary_speech() {
    assert_eq!(reply(" \t\r\n"), "Fine. Be that way!");
    assert_eq!(reply("Hello there."), "Whatever.");
    assert_eq!(reply("123!"), "Whatever.");
}

#[test]
fn questions_and_shouting() {
    assert_eq!(reply("Are you ready?  \t"), "Sure.");
    assert_eq!(reply("123?"), "Sure.");
    assert_eq!(reply("HELLO!"), "Whoa, chill out!");
}

#[test]
fn shouted_question_and_embedded_question_mark() {
    assert_eq!(reply("ARE YOU READY?"), "Calm down, I know what I'm doing!");
    assert_eq!(reply("What? Fine."), "Whatever.");
}
