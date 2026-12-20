use crate::board::{Board, Piece::*};

// A pawn is worth 100. Positive scores favour the side about to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut scores = [0; 2];
    for (square, color, piece) in board.pieces() {
        let mobility = || board.targets(square, color, piece).count() as i32;
        // Each attacker makes the center less safe for the opposing king.
        let pressure = 8 * board.kings[color.other() as usize].centrality();
        scores[color as usize] += match piece {
            Pawn => [0, 100, 100, 105, 120, 160, 255, 0][color.relative_rank(square.rank)],
            Knight => 305 + 12 * square.centrality() + pressure,
            Bishop => 325 + 8 * mobility() + pressure,
            Rook => 500 + 7 * mobility() + pressure,
            Queen => 1050 + 4 * square.centrality() + pressure,
            King => 18 * square.centrality(),
        };
    }
    // A small bonus for having the move.
    scores[board.turn as usize] - scores[board.turn.other() as usize] + 15
}
