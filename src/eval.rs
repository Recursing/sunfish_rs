use crate::board::{Board, Piece::*};

// A pawn is worth 100. Positive scores favour the side about to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut scores = [0; 2];
    let mut danger = [0; 2];
    let mut bishops = [0; 2];
    for (square, color, piece) in board.pieces() {
        let side = color as usize;
        let mobility = || {
            let mut count = 0;
            board.targets(square, color, piece, |_| count += 1);
            count
        };
        scores[side] += match piece {
            Pawn => 100 + [0, 0, 0, 8, 20, 50, 125, 0][color.relative_rank(square.rank)],
            Knight => 300 + 15 * square.centrality(),
            Bishop => {
                bishops[side] += 1;
                300 + 9 * mobility() + if bishops[side] == 2 { 55 } else { 0 }
            }
            Rook => 510 + 7 * mobility(),
            Queen => {
                let enemy = color.other();
                let king = board.kings[enemy as usize];
                danger[enemy as usize] =
                    42 * king.centrality() + 17 * enemy.relative_rank(king.rank) as i32;
                950 + 6 * square.centrality()
            }
            King => 0,
        };
    }
    for side in 0..2 {
        // A bare king wants the center. Scale down the danger of facing a queen
        // as the king runs out of pieces to defend.
        let center = board.kings[side].centrality();
        scores[side] += 8 * center - danger[side].min(scores[side] / 2);
    }
    scores[board.turn as usize] - scores[board.turn.other() as usize]
}
