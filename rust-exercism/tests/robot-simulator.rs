use submission::{Direction, Robot};

#[test]
fn initial_state_and_empty_instructions() {
    let robot = Robot::new(-2, 3, Direction::West).instructions("");
    assert_eq!(robot.position(), (-2, 3));
    assert_eq!(robot.direction(), &Direction::West);
}

#[test]
fn turns_wrap_in_both_directions() {
    let robot = Robot::new(0, 0, Direction::North).turn_right();
    assert_eq!(robot.direction(), &Direction::East);
    let robot = robot.turn_right();
    assert_eq!(robot.direction(), &Direction::South);
    let robot = robot.turn_right();
    assert_eq!(robot.direction(), &Direction::West);
    let robot = robot.turn_right();
    assert_eq!(robot.direction(), &Direction::North);
    let robot = robot.turn_left();
    assert_eq!(robot.direction(), &Direction::West);
    let robot = robot.turn_left();
    assert_eq!(robot.direction(), &Direction::South);
    let robot = robot.turn_left();
    assert_eq!(robot.direction(), &Direction::East);
    let robot = robot.turn_left();
    assert_eq!(robot.direction(), &Direction::North);
    assert_eq!(robot.position(), (0, 0));
}

#[test]
fn advances_in_each_direction() {
    for (direction, position) in [
        (Direction::North, (0, 1)),
        (Direction::East, (1, 0)),
        (Direction::South, (0, -1)),
        (Direction::West, (-1, 0)),
    ] {
        let robot = Robot::new(0, 0, direction).advance();
        assert_eq!(robot.position(), position);
    }
}

#[test]
fn executes_instructions_in_order() {
    let robot = Robot::new(7, 3, Direction::North).instructions("RAALAL");
    assert_eq!(robot.position(), (9, 4));
    assert_eq!(robot.direction(), &Direction::West);
}
