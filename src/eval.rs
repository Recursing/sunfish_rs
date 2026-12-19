use crate::board::{Board, Piece::*};

// A pawn is worth 100. Positive scores favour the side about to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut scores = [0; 2];
    let mut bishops = [0; 2];
    let mut bare_king = [true; 2];
    let mut queens = false;
    for (square, color, piece) in board.pieces() {
        let side = color as usize;
        if piece != King {
            bare_king[side] = false;
        }
        let mobility = || {
            let mut count = 0;
            board.targets(square, color, piece, |_| count += 1);
            count
        };
        scores[side] += match piece {
            Pawn => 100 + [0, 0, 0, 10, 20, 45, 125, 0][color.relative_rank(square.rank) as usize],
            Knight => 295 + 15 * square.centrality(),
            Bishop => {
                bishops[side] += 1;
                295 + 9 * mobility()
            }
            Rook => 510 + 7 * mobility(),
            Queen => {
                queens = true;
                980 + 7 * square.centrality()
            }
            King => 0,
        };
    }
    // A king can come out once the queens are gone. It also needs to
    // help its own queen deliver mate against a lone king.
    for color in [board.turn, board.turn.other()] {
        let side = color as usize;
        let king = board.kings[side];
        let rank = color.relative_rank(king.rank) as i32;
        let center = king.centrality();
        if bishops[side] >= 2 {
            scores[side] += 55;
        }
        scores[side] += if !queens || bare_king.contains(&true) {
            8 * center
        } else {
            -30 * center - 12 * rank
        };
    }
    scores[board.turn as usize] - scores[board.turn.other() as usize]
}
