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

const STRAIGHT: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const DIAGONAL: [(i8, i8); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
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

    // Look out from the king as each kind of piece. If we see its enemy
    // counterpart, it attacks us. A queen can attack as a rook or a bishop.
    pub fn in_check(&self, side: Color) -> bool {
        let king = self.kings[side as usize];
        let sees = |piece| {
            self.targets(king, side, piece).any(|(_, enemy)| {
                enemy == Some(piece) || enemy == Some(Queen) && matches!(piece, Bishop | Rook)
            })
        };
        let enemy = self.kings[side.other() as usize];
        let adjacent = king.file.abs_diff(enemy.file) <= 1 && king.rank.abs_diff(enemy.rank) <= 1;
        adjacent || sees(Knight) || sees(Pawn) || sees(Bishop) || sees(Rook)
    }

    // A piece can reach empty squares and the first enemy along each direction.
    // For pawns these are the diagonals on which they can capture.
    pub(crate) fn targets(
        &self,
        from: Square,
        color: Color,
        piece: Piece,
    ) -> impl Iterator<Item = (Square, Option<Piece>)> {
        let directions: &[_] = match piece {
            Knight => &JUMPS,
            Bishop => &DIAGONAL,
            Rook => &STRAIGHT,
            Queen | King => [STRAIGHT, DIAGONAL].as_flattened(),
            Pawn if color == White => &[(-1, 1), (1, 1)],
            Pawn => &[(-1, -1), (1, -1)],
        };

        let sliding = matches!(piece, Bishop | Rook | Queen);
        directions.iter().flat_map(move |&direction| {
            let mut current = Some(from);
            std::iter::from_fn(move || {
                let to = current?.step(direction)?;
                let target = self.at(to);
                current = (sliding && target.is_none()).then_some(to);
                match target {
                    Some((owner, _)) if owner == color => None,
                    _ => Some((to, target.map(|(_, piece)| piece))),
                }
            })
        })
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
        for (to, enemy) in self.targets(from, self.turn, Pawn) {
            if enemy.is_some() || self.en_passant == Some(to) {
                push(to);
            }
        }
    }

    fn castles(&self, king: Square, moves: &mut Vec<Move>) {
        let home = &self.squares[king.rank as usize];
        let step = |file| Move::new(king, Square { file, ..king });
        // Only the king needs a safe path. The usual move test covers its destination.
        for (side, path, through, to) in [(0, 1..4, 3, 2), (1, 5..7, 5, 6)] {
            if self.castling[self.turn as usize][side]
                && home[path].iter().all(Option::is_none)
                && !self.in_check(self.turn)
                && self.after(step(through)).is_some()
            {
                moves.push(step(to));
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
                for (to, _) in self.targets(from, color, piece) {
                    moves.push(Move::new(from, to));
                }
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
    // all require the moving side's king to be safe afterwards.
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
            board.en_passant.filter(|&to| {
                board.legal_moves().any(|(next, _)| {
                    next.to == to && board.at(next.from) == Some((board.turn, Pawn))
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
