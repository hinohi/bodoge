use crate::{board::Game, cpu, Action, State, Wall, WallKind};

fn horizontal(row: u8, col: u8) -> Wall {
    Wall {
        row,
        col,
        kind: WallKind::Horizontal,
    }
}

fn vertical(row: u8, col: u8) -> Wall {
    Wall {
        row,
        col,
        kind: WallKind::Vertical,
    }
}

fn game(pawns: [u8; 2], turn: u8, walls: &[Wall], remaining: [u8; 2]) -> Game {
    Game::try_from(State {
        pawns,
        walls: walls.to_vec(),
        remaining,
        turn,
    })
    .unwrap()
}

fn moves(game: &Game) -> Vec<u8> {
    let mut cells: Vec<_> = game.position.moves().collect();
    cells.sort_unstable();
    cells
}

#[test]
fn initial_setup_and_turn_order() {
    let initial = Game::initial().view();
    assert_eq!(initial.state.pawns, [76, 4]);
    assert_eq!(initial.state.remaining, [10, 10]);
    assert_eq!(initial.state.turn, 0);
    assert!(initial.state.walls.is_empty());
    assert_eq!(initial.winner, None);
    assert_eq!(moves(&Game::initial()), [67, 75, 77]);
    assert_eq!(initial.actions.len(), 131);

    let game = Game::initial().play(Action::Move { cell: 67 }).unwrap();
    assert_eq!(moves(&game), [3, 5, 13]);
    let view = game
        .play(Action::Vertical { row: 7, col: 7 })
        .unwrap()
        .view();
    assert_eq!(view.state.pawns, [67, 4]);
    assert_eq!(view.state.turn, 0);
    assert_eq!(view.state.walls, [vertical(7, 7)]);
    assert_eq!(view.state.remaining, [10, 9]);
}

#[test]
fn normal_steps_cannot_jump_an_empty_square_or_wrap_rows() {
    let edge = game([36, 4], 0, &[], [10, 10]);
    assert_eq!(moves(&edge), [27, 37, 45]);
    assert!(edge.play(Action::Move { cell: 18 }).is_err());
    assert!(Game::initial().play(Action::Move { cell: 81 }).is_err());
}

#[test]
fn adjacent_pawn_is_jumped_instead_of_entered_or_sidestepped() {
    let adjacent = game([40, 31], 0, &[], [10, 10]);
    assert_eq!(moves(&adjacent), [22, 39, 41, 49]);
    assert!(adjacent.play(Action::Move { cell: 31 }).is_err());
    let reverse = game([40, 31], 1, &[], [10, 10]);
    assert!(moves(&reverse).contains(&49));
}

#[test]
fn blocked_jump_allows_only_open_perpendicular_steps() {
    let behind = horizontal(2, 4);
    let wall_jump = game([40, 31], 0, &[behind], [9, 10]);
    assert_eq!(moves(&wall_jump), [30, 32, 39, 41, 49]);
    let one_side = game([40, 31], 0, &[behind, vertical(3, 3)], [9, 9]);
    assert_eq!(moves(&one_side), [32, 41, 49]);
    let no_approach = game([40, 31], 0, &[horizontal(3, 4)], [9, 10]);
    assert_eq!(moves(&no_approach), [39, 41, 49]);
    let edge_jump = game([13, 4], 0, &[], [10, 10]);
    assert_eq!(moves(&edge_jump), [3, 5, 12, 14, 22]);
}

#[test]
fn walls_block_each_of_their_two_edges_in_both_directions() {
    let h = horizontal(4, 4);
    for (from, to) in [(40, 49), (49, 40), (41, 50), (50, 41)] {
        assert!(!moves(&game([from, 4], 0, &[h], [9, 10])).contains(&to));
    }
    let v = vertical(4, 4);
    for (from, to) in [(40, 41), (41, 40), (49, 50), (50, 49)] {
        assert!(!moves(&game([from, 4], 0, &[v], [9, 10])).contains(&to));
    }
}

#[test]
fn walls_cannot_overlap_or_cross_but_can_touch() {
    let setup = || game([76, 4], 0, &[horizontal(3, 3)], [10, 9]);
    let view = setup().view();
    for wall in [
        horizontal(3, 2),
        horizontal(3, 3),
        horizontal(3, 4),
        vertical(3, 3),
        vertical(8, 0),
        horizontal(0, 8),
    ] {
        assert!(!view.actions.contains(&wall.into()));
        assert!(setup().play(wall.into()).is_err());
    }
    assert!(setup().play(horizontal(3, 5).into()).is_ok());
    assert!(setup().play(vertical(2, 3).into()).is_ok());

    let vertical_setup = || game([76, 4], 0, &[vertical(3, 3)], [10, 9]);
    assert!(vertical_setup().play(vertical(2, 3).into()).is_err());
    assert!(vertical_setup().play(vertical(4, 3).into()).is_err());
    assert!(vertical_setup().play(vertical(5, 3).into()).is_ok());
}

#[test]
fn neither_own_nor_opponent_route_may_be_closed() {
    // A horizontal wall borders the top-left pocket; the vertical wall would
    // close the only exit from the pawn's two-cell pocket.
    for turn in [0, 1] {
        let setup = || game([76, 0], turn, &[horizontal(0, 0)], [9, 10]);
        let closing = vertical(0, 1).into();
        assert!(!setup().view().actions.contains(&closing));
        assert!(setup().play(closing).is_err());
        assert!(setup().play(vertical(0, 2).into()).is_ok());
    }
}

#[test]
fn pawn_occupancy_does_not_close_a_wall_route() {
    // The only exit from the left two-cell pocket is through player 0's
    // square, but player 1's route for wall legality ignores that pawn.
    let setup = game([9, 0], 0, &[], [10, 10]);
    assert!(setup.play(vertical(0, 0).into()).is_ok());
}

#[test]
fn no_wall_actions_after_inventory_is_spent() {
    let walls: Vec<_> = (0..3)
        .flat_map(|col| (0..8).step_by(2).map(move |row| vertical(row, col)))
        .take(10)
        .collect();
    let setup = || game([76, 4], 0, &walls, [0, 10]);
    assert_eq!(setup().view().actions.len(), 3);
    let candidate = vertical(0, 7).into();
    assert!(setup().play(candidate).is_err());
    assert!(game([76, 4], 1, &walls, [0, 10]).play(candidate).is_ok());
}

#[test]
fn both_players_can_win_and_cannot_play_afterward() {
    for (pawns, turn, goal) in [([13, 53], 0, 4), ([22, 67], 1, 76)] {
        let setup = || game(pawns, turn, &[], [10, 10]);
        let win = Action::Move { cell: goal };
        let won = setup().play(win).unwrap().view();
        assert_eq!(won.state.pawns[turn as usize], goal);
        assert_eq!(won.winner, Some(turn));
        assert!(won.actions.is_empty());
        let terminal = || game(won.state.pawns, won.state.turn, &[], [10, 10]);
        assert!(terminal().play(Action::Move { cell: 40 }).is_err());
        assert!(terminal().play(horizontal(0, 0).into()).is_err());
        assert_eq!(cpu::choose(terminal().position), None);
    }
}

#[test]
fn rejects_malformed_snapshots() {
    for (pawns, turn, walls, remaining) in [
        ([81, 4], 0, vec![], [10, 10]),
        ([40, 40], 0, vec![], [10, 10]),
        ([76, 4], 2, vec![], [10, 10]),
        ([76, 4], 0, vec![], [11, 10]),
        ([76, 4], 0, vec![], [9, 10]),
        ([76, 4], 0, vec![horizontal(0, 0)], [10, 10]),
        ([0, 80], 0, vec![], [10, 10]),
        ([76, 4], 0, vec![horizontal(8, 0)], [9, 10]),
        ([76, 4], 0, vec![horizontal(0, 0), vertical(0, 0)], [9, 9]),
        ([76, 0], 0, vec![horizontal(0, 0), vertical(0, 1)], [9, 9]),
    ] {
        assert!(Game::try_from(State {
            pawns,
            turn,
            walls,
            remaining,
        })
        .is_err());
    }
}

#[test]
fn cpu_is_deterministic_and_advances_in_the_opening() {
    let initial = Game::initial();
    let selected = cpu::choose(initial.position).unwrap();
    assert_eq!(selected, Action::Move { cell: 67 });
    assert_eq!(cpu::choose(initial.position), Some(selected));
    assert!(initial.play(selected).is_ok());
}

#[test]
fn cpu_takes_an_immediate_winning_jump() {
    let setup = game([22, 13], 0, &[], [10, 10]);
    assert_eq!(cpu::choose(setup.position), Some(Action::Move { cell: 4 }));
}

#[test]
fn cpu_blocks_an_opponent_winning_on_the_next_turn() {
    let setup = game([40, 67], 0, &[], [10, 10]);
    let selected = cpu::choose(setup.position).unwrap();
    assert!(matches!(
        selected,
        Action::Horizontal { row: 7, col: 3 | 4 }
    ));
    let reply = setup.play(selected).unwrap();
    assert!(!moves(&reply).contains(&76));
}
