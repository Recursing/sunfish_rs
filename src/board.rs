use Color::*;
use Piece::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn other(self) -> Self {
        if self == White { Black } else { White }
    }

    fn forward(self) -> i8 {
        if self == White { 1 } else { -1 }
    }

    pub(crate) fn relative_rank(self, rank: i8) -> usize {
        (if self == White { rank } else { 7 - rank }) as usize
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

// Files and ranks both run from 0 to 7. White starts at rank 0.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Square {
    pub(crate) file: i8,
    pub(crate) rank: i8,
}

impl Square {
    pub(crate) fn index(self) -> usize {
        (8 * self.rank + self.file) as usize
    }

    // Zero in a corner, six on any of the four central squares.
    pub(crate) fn centrality(self) -> i32 {
        let file = self.file.min(7 - self.file);
        let rank = self.rank.min(7 - self.rank);
        (file + rank) as i32
    }

    fn step(self, (across, up): (i8, i8)) -> Option<Self> {
        let file = self.file + across;
        let rank = self.rank + up;
        ((0..8).contains(&file) && (0..8).contains(&rank)).then_some(Self { file, rank })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Piece>,
}

impl Move {
    fn new(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            promotion: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Board {
    pub(crate) squares: [[Option<(Color, Piece)>; 8]; 8],
    pub(crate) turn: Color,
    pub(crate) kings: [Square; 2], // White's square, then Black's.
    pub(crate) castling: [[bool; 2]; 2], // Each color, then queenside and kingside.
    pub(crate) en_passant: Option<Square>,
    pub(crate) halfmoves: u16,
}

// The four straight directions followed by the four diagonals.
const RAYS: [(i8, i8); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, 1),
    (1, -1),
    (-1, -1),
];
const JUMPS: [(i8, i8); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

impl Board {
    pub fn at(&self, square: Square) -> Option<(Color, Piece)> {
        self.squares[square.rank as usize][square.file as usize]
    }

    fn put(&mut self, square: Square, piece: Option<(Color, Piece)>) {
        self.squares[square.rank as usize][square.file as usize] = piece;
    }

    pub(crate) fn pieces(&self) -> impl Iterator<Item = (Square, Color, Piece)> {
        self.squares.iter().zip(0..).flat_map(|(row, rank)| {
            row.iter().zip(0..).filter_map(move |(&entry, file)| {
                let (color, piece) = entry?;
                Some((Square { file, rank }, color, piece))
            })
        })
    }

    // Look outwards from the king. Only the first piece on each ray can attack.
    pub fn in_check(&self, defender: Color) -> bool {
        let square = self.kings[defender as usize];
        let enemy = defender.other();
        for jump in JUMPS {
            if square.step(jump).and_then(|to| self.at(to)) == Some((enemy, Knight)) {
                return true;
            }
        }
        for direction in RAYS {
            let (across, up) = direction;
            let diagonal = across != 0 && up != 0;
            let mut from = square;
            while let Some(to) = from.step(direction) {
                if let Some((color, piece)) = self.at(to) {
                    let adjacent = from == square;
                    let attacks = match piece {
                        Pawn => adjacent && diagonal && up == defender.forward(),
                        Knight => false,
                        Bishop => diagonal,
                        Rook => !diagonal,
                        Queen => true,
                        King => adjacent,
                    };
                    if color == enemy && attacks {
                        return true;
                    }
                    break;
                }
                from = to;
            }
        }
        false
    }

    // Shared by move generation and the mobility bonus in evaluation.
    pub(crate) fn targets(
        &self,
        from: Square,
        color: Color,
        piece: Piece,
        mut visit: impl FnMut(Square),
    ) {
        let directions: &[_] = match piece {
            Knight => &JUMPS,
            Bishop => &RAYS[4..],
            Rook => &RAYS[..4],
            Queen | King => &RAYS,
            Pawn => unreachable!("pawns move and capture differently"),
        };
        for &direction in directions {
            let mut current = from;
            while let Some(to) = current.step(direction) {
                let target = self.at(to);
                if target.is_some_and(|(owner, _)| owner == color) {
                    break;
                }
                visit(to);
                if target.is_some() || matches!(piece, Knight | King) {
                    break;
                }
                current = to;
            }
        }
    }

    fn pawn_moves(&self, from: Square, moves: &mut Vec<Move>) {
        let mut push = |to: Square| {
            let mut next = Move::new(from, to);
            if self.turn.relative_rank(to.rank) == 7 {
                for piece in [Queen, Rook, Bishop, Knight] {
                    next.promotion = Some(piece);
                    moves.push(next);
                }
            } else {
                moves.push(next);
            }
        };
        let forward = self.turn.forward();
        if let Some(one) = from.step((0, forward))
            && self.at(one).is_none()
        {
            push(one);
            if self.turn.relative_rank(from.rank) == 1
                && let Some(two) = one.step((0, forward))
                && self.at(two).is_none()
            {
                push(two);
            }
        }
        for across in [-1, 1] {
            if let Some(to) = from.step((across, forward))
                && (self.at(to).is_some_and(|(side, _)| side != self.turn)
                    || Some(to) == self.en_passant)
            {
                push(to);
            }
        }
    }

    fn castles(&self, king: Square, moves: &mut Vec<Move>) {
        // Check the start and the first step here. The usual move test covers the destination.
        for (side, direction) in [(0, -1), (1, 1)] {
            if !self.castling[self.turn as usize][side] {
                continue;
            }
            let rank = king.rank;
            let through = king.step((direction, 0)).unwrap();
            let to = through.step((direction, 0)).unwrap();
            if self.at(through).is_none()
                && self.at(to).is_none()
                && (side == 1 || self.at(Square { file: 1, rank }).is_none())
                && !self.in_check(self.turn)
                && self.after(Move::new(king, through)).is_some()
            {
                moves.push(Move::new(king, to));
            }
        }
    }

    pub(crate) fn candidates(&self, stop_after_legal: bool) -> Vec<Move> {
        let mut moves = Vec::with_capacity(40);
        for (from, color, piece) in self.pieces() {
            if color != self.turn {
                continue;
            }
            if piece == Pawn {
                self.pawn_moves(from, &mut moves);
            } else {
                self.targets(from, color, piece, |to| moves.push(Move::new(from, to)));
                if piece == King {
                    self.castles(from, &mut moves);
                }
            }
            // To rule out stalemate, one legal move is enough.
            if stop_after_legal && moves.iter().any(|&next| self.after(next).is_some()) {
                break;
            }
        }
        moves
    }

    // Apply a candidate on a copy. Pins, discovered checks and en passant
    // all obey the same rule: the moving side's king must be safe afterwards.
    pub(crate) fn after(&self, next: Move) -> Option<Self> {
        let (from, to) = (next.from, next.to);
        let (color, piece) = self.at(from)?;
        let mut child = *self;
        child.turn = color.other();
        child.halfmoves = if piece == Pawn || self.at(to).is_some() {
            0
        } else {
            self.halfmoves.saturating_add(1)
        };
        child.en_passant = None;
        child.put(from, None);
        child.put(to, Some((color, next.promotion.unwrap_or(piece))));
        if piece == Pawn {
            if Some(to) == self.en_passant {
                child.squares[from.rank as usize][to.file as usize] = None;
            } else if from.rank.abs_diff(to.rank) == 2 {
                child.en_passant = from.step((0, color.forward()));
            }
        }
        if piece == King {
            child.kings[color as usize] = to;
            child.castling[color as usize] = [false; 2];
            if from.file.abs_diff(to.file) == 2 {
                let (corner, beside) = if to.file == 6 { (7, 5) } else { (0, 3) };
                let row = &mut child.squares[from.rank as usize];
                row[beside] = row[corner].take();
            }
        }
        // Moving a rook or capturing it on its home square loses that right.
        for square in [from, to] {
            match (square.file, square.rank) {
                (0, 0) => child.castling[White as usize][0] = false,
                (7, 0) => child.castling[White as usize][1] = false,
                (0, 7) => child.castling[Black as usize][0] = false,
                (7, 7) => child.castling[Black as usize][1] = false,
                _ => {}
            }
        }
        (!child.in_check(color)).then_some(child)
    }

    // En passant only distinguishes positions when a legal capture exists.
    pub(crate) fn same_position(&self, other: &Self) -> bool {
        let effective_target = |board: &Board| {
            board.en_passant.filter(|&target| {
                board.legal_moves().any(|(next, _)| {
                    next.to == target && board.at(next.from) == Some((board.turn, Pawn))
                })
            })
        };
        self.turn == other.turn
            && self.squares == other.squares
            && self.castling == other.castling
            && (self.en_passant == other.en_passant
                || effective_target(self) == effective_target(other))
    }

    pub fn legal_moves(&self) -> impl Iterator<Item = (Move, Self)> {
        self.candidates(false)
            .into_iter()
            .filter_map(|next| Some((next, self.after(next)?)))
    }
}
