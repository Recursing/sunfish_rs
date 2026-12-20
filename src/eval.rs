use crate::board::{Board, Piece::*};

// A pawn is worth 100. Positive scores favour the side about to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut danger = [None; 2];
    let mut scores = [0; 2];
    for (square, color, piece) in board.pieces() {
        let side = color as usize;
        let mobility = || board.targets(square, color, piece).count() as i32;
        scores[side] += match piece {
            Pawn => 100 + [0, 0, 0, 7, 20, 60, 150, 0][color.relative_rank(square.rank)],
            Knight => 310 + 15 * square.centrality(),
            Bishop => 330 + 9 * mobility(),
            Rook => 515 + 7 * mobility(),
            Queen => {
                let king = board.kings[side];
                danger[side] =
                    Some(37 * king.centrality() + 10 * color.relative_rank(king.rank) as i32);
                1020 + 5 * square.centrality()
            }
            King => 7 * square.centrality(),
        };
    }
    // Keep the kings sheltered while both queens are on the board.
    if let [Some(white), Some(black)] = danger {
        scores[0] -= white;
        scores[1] -= black;
    }
    // A small bonus for having the move.
    scores[board.turn as usize] - scores[board.turn.other() as usize] + 15
}
