use crate::board::{at_goal, Action, Position};

const WALL_CANDIDATES: usize = 12;
const WIN: i16 = 10_000;

fn evaluation(position: Position, player: usize) -> i16 {
    let opponent = 1 - player;
    let race = i16::from(position.distances[opponent]) - i16::from(position.distances[player]);
    let reserve = i16::from(position.remaining[player]) - i16::from(position.remaining[opponent]);
    12 * race + 2 * reserve
}

fn winning_move(position: Position) -> Option<Action> {
    if position.distances[position.turn] > 2 {
        // A step, jump, or sidestep traverses at most two open edges.
        return None;
    }
    position
        .moves()
        .find(|&cell| at_goal(position.turn, cell))
        .map(|cell| Action::Move { cell })
}

fn replies(position: Position) -> impl Iterator<Item = Position> {
    position
        .moves()
        .map(move |cell| position.after_move(cell))
        .chain(position.wall_actions().map(|(_, reply)| reply))
}

pub(crate) fn choose(position: Position) -> Option<Action> {
    if position.winner().is_some() {
        return None;
    }
    if let Some(action) = winning_move(position) {
        return Some(action);
    }
    let player = position.turn;

    // Search every pawn move, but only the most promising walls. After each
    // candidate, examine every opponent reply (including all legal walls).
    let moves = position
        .moves()
        .map(|cell| (Action::Move { cell }, position.after_move(cell)));
    let mut walls: Vec<_> = position
        .wall_actions()
        .map(|(action, next)| {
            // Retain defenses before ordinary walls even when stopping a jump
            // does not improve the wall-only path distance.
            let score = if winning_move(next).is_some() {
                -WIN
            } else {
                evaluation(next, player)
            };
            (action, next, score)
        })
        .collect();
    walls.sort_by_key(|&(_, _, score)| std::cmp::Reverse(score));
    let walls = walls
        .into_iter()
        .take(WALL_CANDIDATES)
        .map(|(action, next, _)| (action, next));

    let mut best = None;
    let mut best_score = i16::MIN;
    for (action, next) in moves.chain(walls) {
        let worst = if winning_move(next).is_some() {
            -WIN
        } else {
            let mut worst = WIN;
            for reply in replies(next) {
                let score = if winning_move(reply).is_some() {
                    WIN / 2
                } else {
                    evaluation(reply, player)
                };
                worst = worst.min(score);
                if worst <= best_score {
                    break;
                }
            }
            worst
        };
        if worst > best_score {
            best = Some(action);
            best_score = worst;
        }
    }
    best
}
