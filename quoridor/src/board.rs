use serde::{Deserialize, Serialize};

const SIZE: usize = 9;
const CELLS: usize = SIZE * SIZE;
const ANCHORS: u8 = (SIZE - 1) as u8;
const WALLS_PER_PLAYER: u8 = 10;
const TOTAL_WALLS: usize = 2 * WALLS_PER_PLAYER as usize;
const OFF_BOARD: u8 = CELLS as u8;
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;
const NEIGHBORS: [[u8; 4]; CELLS] = neighbors();

const fn neighbors() -> [[u8; 4]; CELLS] {
    let mut result = [[OFF_BOARD; 4]; CELLS];
    let mut i = 0;
    while i < CELLS {
        if i / SIZE > 0 {
            result[i][UP] = (i - SIZE) as u8;
        }
        if i % SIZE < SIZE - 1 {
            result[i][RIGHT] = (i + 1) as u8;
        }
        if i / SIZE < SIZE - 1 {
            result[i][DOWN] = (i + SIZE) as u8;
        }
        if i % SIZE > 0 {
            result[i][LEFT] = (i - 1) as u8;
        }
        i += 1;
    }
    result
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WallKind {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Wall {
    pub row: u8,
    pub col: u8,
    pub kind: WallKind,
}

impl Wall {
    fn all() -> impl Iterator<Item = Self> {
        [WallKind::Horizontal, WallKind::Vertical]
            .into_iter()
            .flat_map(|kind| {
                (0..ANCHORS)
                    .flat_map(move |row| (0..ANCHORS).map(move |col| Self { row, col, kind }))
            })
    }

    fn bit(self) -> u64 {
        1 << (self.row * ANCHORS + self.col)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Move { cell: u8 },
    Horizontal { row: u8, col: u8 },
    Vertical { row: u8, col: u8 },
}

impl From<Wall> for Action {
    fn from(Wall { row, col, kind }: Wall) -> Self {
        match kind {
            WallKind::Horizontal => Self::Horizontal { row, col },
            WallKind::Vertical => Self::Vertical { row, col },
        }
    }
}

impl Action {
    fn wall(self) -> Option<Wall> {
        let (row, col, kind) = match self {
            Self::Move { .. } => return None,
            Self::Horizontal { row, col } => (row, col, WallKind::Horizontal),
            Self::Vertical { row, col } => (row, col, WallKind::Vertical),
        };
        Some(Wall { row, col, kind })
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct State {
    pub pawns: [u8; 2],
    pub walls: Vec<Wall>,
    pub remaining: [u8; 2],
    pub turn: u8,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub state: State,
    pub winner: Option<u8>,
    pub actions: Vec<Action>,
}

#[derive(Clone, Copy)]
struct Board {
    anchors: [u64; 2],
    blocked: [u8; CELLS],
}

impl Board {
    const EMPTY: Self = Self {
        anchors: [0; 2],
        blocked: [0; CELLS],
    };

    fn with_wall(mut self, wall: Wall) -> Option<Self> {
        let Wall { row, col, kind } = wall;
        if row >= ANCHORS || col >= ANCHORS {
            return None;
        }
        let bit = wall.bit();
        let (index, overlaps) = match kind {
            WallKind::Horizontal => (
                0,
                (if col > 0 { bit >> 1 } else { 0 })
                    | (if col + 1 < ANCHORS { bit << 1 } else { 0 }),
            ),
            WallKind::Vertical => (
                1,
                (if row > 0 { bit >> ANCHORS } else { 0 })
                    | (if row + 1 < ANCHORS { bit << ANCHORS } else { 0 }),
            ),
        };
        // Both orientations share a center at the same anchor. Parallel walls
        // overlap if their anchors differ by one along the length of the wall.
        if (self.anchors[0] | self.anchors[1]) & bit != 0 || self.anchors[index] & overlaps != 0 {
            return None;
        }
        self.anchors[index] |= bit;
        let top_left = row as usize * SIZE + col as usize;
        match kind {
            WallKind::Horizontal => {
                self.block_edge(top_left, DOWN);
                self.block_edge(top_left + 1, DOWN);
            }
            WallKind::Vertical => {
                self.block_edge(top_left, RIGHT);
                self.block_edge(top_left + SIZE, RIGHT);
            }
        }
        Some(self)
    }

    fn block_edge(&mut self, from: usize, dir: usize) {
        let to = NEIGHBORS[from][dir] as usize;
        self.blocked[from] |= 1 << dir;
        self.blocked[to] |= 1 << ((dir + 2) % 4);
    }

    fn step(&self, from: u8, dir: usize) -> Option<u8> {
        let to = NEIGHBORS[from as usize][dir];
        (to != OFF_BOARD && self.blocked[from as usize] & (1 << dir) == 0).then_some(to)
    }

    fn pawn_moves(&self, from: u8, opponent: u8) -> impl Iterator<Item = u8> {
        let mut moves = [0; 5]; // At most three ordinary steps and two diagonals.
        let mut len = 0;
        let mut push = |cell| {
            moves[len] = cell;
            len += 1;
        };
        for dir in 0..4 {
            match self.step(from, dir) {
                Some(to) if to == opponent => {
                    if let Some(behind) = self.step(opponent, dir) {
                        push(behind);
                    } else {
                        // A wall or the board edge behind the opponent permits
                        // only the open perpendicular steps from that pawn.
                        for side in [(dir + 3) % 4, (dir + 1) % 4] {
                            if let Some(diagonal) = self.step(opponent, side) {
                                push(diagonal);
                            }
                        }
                    }
                }
                Some(to) => push(to),
                None => {}
            }
        }
        moves.into_iter().take(len)
    }

    fn route_distance(&self, start: u8, player: usize) -> Option<u8> {
        // Wall legality is independent of pawn occupancy. Check for any route
        // using four-directional BFS on the wall graph.
        let mut queue = [0; CELLS];
        let mut visited = [false; CELLS];
        let (mut read, mut write, mut distance) = (0, 1, 0);
        queue[0] = start;
        visited[start as usize] = true;
        while read < write {
            let level_end = write;
            while read < level_end {
                let cell = queue[read];
                read += 1;
                if at_goal(player, cell) {
                    return Some(distance);
                }
                for dir in 0..4 {
                    if let Some(next) = self.step(cell, dir) {
                        if !visited[next as usize] {
                            visited[next as usize] = true;
                            queue[write] = next;
                            write += 1;
                        }
                    }
                }
            }
            distance += 1;
        }
        None
    }
}

pub(crate) fn at_goal(player: usize, cell: u8) -> bool {
    cell as usize / SIZE == if player == 0 { 0 } else { SIZE - 1 }
}

/// Copyable, validated search state. Keep the wall list separately for the wire
/// format rather than cloning it when simulating moves and replies.
#[derive(Clone, Copy)]
pub(crate) struct Position {
    board: Board,
    pub(crate) pawns: [u8; 2],
    pub(crate) remaining: [u8; 2],
    pub(crate) turn: usize,
    pub(crate) distances: [u8; 2],
}

impl Position {
    pub(crate) fn winner(self) -> Option<u8> {
        (0..2)
            .find(|&player| at_goal(player, self.pawns[player]))
            .map(|player| player as u8)
    }

    pub(crate) fn moves(self) -> impl Iterator<Item = u8> {
        self.board
            .pawn_moves(self.pawns[self.turn], self.pawns[1 - self.turn])
    }

    pub(crate) fn after_move(mut self, cell: u8) -> Self {
        self.pawns[self.turn] = cell;
        self.distances[self.turn] = self
            .board
            .route_distance(cell, self.turn)
            .expect("a legal pawn move preserves the route");
        self.turn = 1 - self.turn;
        self
    }

    fn can_place_wall(self) -> bool {
        self.remaining[self.turn] > 0
    }

    fn after_wall(mut self, wall: Wall) -> Option<Self> {
        if !self.can_place_wall() {
            return None;
        }
        self.board = self.board.with_wall(wall)?;
        self.distances = [
            self.board.route_distance(self.pawns[0], 0)?,
            self.board.route_distance(self.pawns[1], 1)?,
        ];
        self.remaining[self.turn] -= 1;
        self.turn = 1 - self.turn;
        Some(self)
    }

    pub(crate) fn wall_actions(self) -> impl Iterator<Item = (Action, Self)> {
        self.can_place_wall()
            .then_some(())
            .into_iter()
            .flat_map(|()| Wall::all())
            .filter_map(move |wall| Some((wall.into(), self.after_wall(wall)?)))
    }
}

pub(crate) struct Game {
    state: State,
    pub(crate) position: Position,
}

impl TryFrom<State> for Game {
    type Error = &'static str;

    fn try_from(state: State) -> Result<Self, Self::Error> {
        let State {
            pawns,
            remaining,
            turn,
            ref walls,
        } = state;
        if turn > 1 || pawns.iter().any(|&cell| cell >= OFF_BOARD) || pawns[0] == pawns[1] {
            return Err("Invalid pawn positions or turn.");
        }
        if at_goal(0, pawns[0]) && at_goal(1, pawns[1]) {
            return Err("Both pawns cannot have reached their goal rows.");
        }
        if remaining.iter().any(|&n| n > WALLS_PER_PLAYER)
            || walls.len() != TOTAL_WALLS - remaining.into_iter().map(usize::from).sum::<usize>()
        {
            return Err("Invalid wall inventory.");
        }
        let mut board = Board::EMPTY;
        for &wall in walls {
            board = board
                .with_wall(wall)
                .ok_or("Board contains an out-of-bounds, overlapping, or crossing wall.")?;
        }
        let distances = [
            board
                .route_distance(pawns[0], 0)
                .ok_or("Player 0 has no route to their goal.")?,
            board
                .route_distance(pawns[1], 1)
                .ok_or("Player 1 has no route to their goal.")?,
        ];
        Ok(Self {
            state,
            position: Position {
                board,
                pawns,
                remaining,
                turn: turn as usize,
                distances,
            },
        })
    }
}

impl Game {
    pub(crate) fn initial() -> Self {
        Self::try_from(State {
            pawns: [76, 4],
            walls: Vec::new(),
            remaining: [WALLS_PER_PLAYER; 2],
            turn: 0,
        })
        .expect("the initial position is valid")
    }

    pub(crate) fn play(mut self, action: Action) -> Result<Self, &'static str> {
        if self.position.winner().is_some() {
            return Err("The game is already over.");
        }
        match action {
            Action::Move { cell } => {
                if !self.position.moves().any(|to| to == cell) {
                    return Err("Illegal pawn move.");
                }
                self.position = self.position.after_move(cell);
            }
            _ => {
                let wall = action.wall().expect("non-move actions are walls");
                self.position = self.position.after_wall(wall).ok_or("Illegal wall.")?;
                self.state.walls.push(wall);
            }
        }
        self.state.pawns = self.position.pawns;
        self.state.remaining = self.position.remaining;
        self.state.turn = self.position.turn as u8;
        Ok(self)
    }

    pub(crate) fn view(self) -> View {
        let winner = self.position.winner();
        let actions = if winner.is_some() {
            Vec::new()
        } else {
            self.position
                .moves()
                .map(|cell| Action::Move { cell })
                .chain(self.position.wall_actions().map(|(action, _)| action))
                .collect()
        };
        View {
            state: self.state,
            winner,
            actions,
        }
    }
}
