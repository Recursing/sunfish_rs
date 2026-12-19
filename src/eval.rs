use cozy_chess::{
    Board, Color,
    Piece::{self, *},
    get_bishop_moves, get_rook_moves,
};

// Positive scores favour the player about to move. A pawn is worth 100.
pub fn evaluate(board: &Board) -> i32 {
    let us = board.side_to_move();
    // A king belongs in the center once the queens are gone. It also
    // needs to come out of hiding to mate a lone king with its own queen.
    let endgame = board.pieces(Queen).is_empty()
        || board.colors(us).len() == 1
        || board.colors(!us).len() == 1;
    side(board, us, endgame) - side(board, !us, endgame)
}

fn side(board: &Board, color: Color, endgame: bool) -> i32 {
    let occupied = board.occupied();
    let targets = !board.colors(color);
    let mut score = 0;
    for piece in Piece::ALL {
        let squares = board.colored_pieces(color, piece);
        if piece == Bishop && squares.len() >= 2 {
            score += 30;
        }
        for square in squares {
            let rank = square.rank().relative_to(color) as i32;
            let file = square.file() as i32;
            // Zero in a corner, six on any of the four central squares.
            let center = file.min(7 - file) + rank.min(7 - rank);
            score += match piece {
                Pawn => 100 + [0, 0, 5, 15, 25, 45, 80, 0][rank as usize] + 3 * center,
                Knight => 270 + 12 * center,
                Bishop => 280 + 8 * (get_bishop_moves(square, occupied) & targets).len() as i32,
                Rook => 490 + 4 * (get_rook_moves(square, occupied) & targets).len() as i32,
                Queen => 940 + 2 * center,
                King if endgame => 12 * center,
                King => -15 * center - 10 * rank,
            };
        }
    }
    score
}
