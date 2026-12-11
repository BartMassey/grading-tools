use chomp_ai::{Chomp, ChompError};

// The supplied winning-move test, also check the returned move.
#[test]
fn test_winning_move() -> Result<(), ChompError> {
    let mut board = Chomp::new(2, 2)?;
    assert_eq!(board.winning_move(), Some((1, 1)));
    for row in 0..2 {
        for col in 0..2 {
            assert!(board.is_present(row, col));
        }
    }
    board.make_move(1, 1)?;
    assert_eq!(board.winning_move(), None);
    assert_eq!(Chomp::new(1, 3)?.winning_move(), Some((0, 1)));
    Ok(())
}

// The supplied invalid-size test.
#[test]
fn test_invalid_sizes() {
    for (nrows, ncols) in [(0, 1), (1, 0), (0, 0), (5, 1), (1, 6), (usize::MAX, 1)] {
        assert!(matches!(
            Chomp::new(nrows, ncols),
            Err(ChompError::InvalidSize { .. })
        ));
    }
}

#[test]
fn test_dimensions_and_presence() -> Result<(), ChompError> {
    for (nrows, ncols) in [(1, 1), (2, 3), (4, 5)] {
        let board = Chomp::new(nrows, ncols)?;
        assert_eq!(board.dimensions(), (nrows, ncols));
        for row in 0..nrows {
            for col in 0..ncols {
                assert!(board.is_present(row, col));
            }
        }
        assert!(!board.is_present(nrows, 0));
        assert!(!board.is_present(0, ncols));
        assert!(!board.is_present(usize::MAX, 0));
    }
    Ok(())
}

#[test]
fn test_moves() -> Result<(), ChompError> {
    let mut board = Chomp::new(3, 4)?;
    board.make_move(1, 2)?;
    for (row, col) in [(3, 0), (0, 4), (2, 3)] {
        assert_eq!(
            board.make_move(row, col),
            Err(ChompError::InvalidMove { row, col })
        );
    }
    assert_eq!(board.dimensions(), (3, 4));
    for row in 0..3 {
        for col in 0..4 {
            assert_eq!(board.is_present(row, col), row < 1 || col < 2);
        }
    }
    Ok(())
}

#[test]
fn test_clone() -> Result<(), ChompError> {
    let mut original = Chomp::new(2, 3)?;
    let mut copy = original.clone();
    copy.make_move(1, 2)?;
    assert!(original.is_present(1, 2));
    assert!(!copy.is_present(1, 2));
    original.make_move(0, 1)?;
    assert!(copy.is_present(0, 1));
    Ok(())
}

#[test]
fn test_poison() -> Result<(), ChompError> {
    let mut board = Chomp::new(1, 1)?;
    assert_eq!(board.winning_move(), None);
    assert!(board.is_present(0, 0));
    board.make_move(0, 0)?;
    assert!(!board.is_present(0, 0));
    assert_eq!(board.dimensions(), (1, 1));
    assert_eq!(board.winning_move(), None);
    assert!(matches!(
        board.make_move(0, 0),
        Err(ChompError::InvalidMove { .. })
    ));
    Ok(())
}

#[test]
fn test_rectangular_winning_move() -> Result<(), ChompError> {
    let board = Chomp::new(3, 2)?;
    assert_eq!(board.winning_move(), Some((2, 1)));
    assert!(board.is_present(2, 1));
    Ok(())
}

#[test]
fn test_multiple_winning_moves() -> Result<(), ChompError> {
    let mut board = Chomp::new(3, 3)?;
    board.make_move(2, 1)?;
    // A board with row lengths 3, 3, 1 has two winning moves.
    assert!(matches!(board.winning_move(), Some((0, 2) | (1, 1))));
    assert!(board.is_present(0, 2));
    assert!(board.is_present(1, 1));
    Ok(())
}
