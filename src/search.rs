use crate::eval::evaluate;
use cozy_chess::{BitBoard, Board, GameStatus, Move, Piece};
use std::cmp::Reverse;
use std::time::{Duration, Instant};

const MATE: i32 = 30_000;
pub(crate) const MATE_THRESHOLD: i32 = MATE - 256;

struct Search {
    hints: Vec<Option<Move>>,
    history: Vec<Board>,
    start: Instant,
    time: Duration,
    nodes: u64,
}

/// Try successively deeper searches. If time runs out, keep the last complete
/// answer, or a legal fallback if even one ply was too expensive.
/// History contains the positions before this one, oldest first.
pub fn search(
    board: &Board,
    history: &[Board],
    time: Duration,
    max_depth: i32,
) -> Option<(Move, i32)> {
    let start = Instant::now();
    if board.status() != GameStatus::Ongoing || drawn(board, history) {
        return None;
    }
    let (fallback, _) = ordered_moves(board, None, false).next()?;
    let mut best = (fallback, evaluate(board));
    let mut search = Search {
        hints: vec![None; 1 << 18],
        history: history.to_vec(),
        start,
        time,
        nodes: 0,
    };
    let root = search.slot(board);
    for depth in 1..=max_depth {
        let Some(score) = search.negamax(board, depth, 0, -MATE, MATE) else {
            break;
        };
        // The root searches the full window, so a completed pass always sets its hint.
        best = (search.hints[root]?, score);
        if score.abs() > MATE_THRESHOLD {
            break;
        }
    }
    Some(best)
}

fn drawn(board: &Board, history: &[Board]) -> bool {
    use Piece::*;
    let pawns_or_major_pieces = board.pieces(Pawn) | board.pieces(Rook) | board.pieces(Queen);
    if pawns_or_major_pieces.is_empty() {
        let bishops = board.pieces(Bishop);
        let same_color = (bishops & BitBoard::DARK_SQUARES).is_empty()
            || (bishops & BitBoard::LIGHT_SQUARES).is_empty();
        if board.occupied().len() <= 3 || (board.pieces(Knight).is_empty() && same_color) {
            return true;
        }
    }
    // A pawn move or capture makes every earlier position unreachable.
    let recent = history.iter().rev().take(board.halfmove_clock() as usize);
    let repeats = recent.filter(|previous| board.same_position(previous));
    repeats.count() >= 2
}

impl Search {
    // A collision only changes move ordering. We never reuse a score or
    // play a hint without first finding it among the legal moves.
    fn slot(&self, board: &Board) -> usize {
        board.hash() as usize % self.hints.len()
    }

    // Alpha is our best alternative. Beta is the score at which the opponent
    // would choose a different line. Negating the window swaps their roles.
    fn negamax(
        &mut self,
        board: &Board,
        depth: i32,
        ply: i32,
        mut alpha: i32,
        beta: i32,
    ) -> Option<i32> {
        self.nodes += 1;
        if self.nodes % 512 == 1 && self.start.elapsed() >= self.time {
            return None;
        }
        match board.status() {
            GameStatus::Won => return Some(-MATE + ply),
            GameStatus::Drawn => return Some(0),
            GameStatus::Ongoing if drawn(board, &self.history) => return Some(0),
            _ => {}
        }

        // At the horizon, settle exchanges and promotions. In check we must
        // consider every escape, even a quiet one.
        let in_check = !board.checkers().is_empty();
        let tactical_only = depth <= 0 && !in_check;
        if tactical_only {
            alpha = alpha.max(evaluate(board));
            if alpha >= beta {
                return Some(alpha);
            }
        }

        let slot = self.slot(board);
        let moves = ordered_moves(board, self.hints[slot], tactical_only);
        let mut best_move = None;
        self.history.push(board.clone());
        for (index, (next, quiet)) in moves.enumerate() {
            let mut child = board.clone();
            child.play_unchecked(next);
            // Give late quiet moves a quick trial. If one might improve our
            // result, search it again at full depth before accepting it.
            let late_quiet = index >= 4 && quiet && !in_check && child.checkers().is_empty();
            if depth >= 3 && late_quiet {
                let trial = -self.negamax(&child, depth - 2, ply + 1, -alpha - 1, -alpha)?;
                if trial <= alpha {
                    continue;
                }
            }
            let score = -self.negamax(&child, depth - 1, ply + 1, -beta, -alpha)?;
            if score > alpha {
                alpha = score;
                best_move = Some(next);
                if alpha >= beta {
                    break;
                }
            }
        }
        self.history.pop();
        if best_move.is_some() {
            self.hints[slot] = best_move;
        }
        Some(alpha)
    }
}

fn ordered_moves(
    board: &Board,
    preferred: Option<Move>,
    tactical_only: bool,
) -> impl Iterator<Item = (Move, bool)> {
    let opponents = board.colors(!board.side_to_move());
    let mut moves = Vec::new();
    board.generate_moves(|group| {
        for next in group {
            // A diagonal pawn move may capture on an empty square (en passant).
            let pawn_capture = group.piece == Piece::Pawn && next.from.file() != next.to.file();
            let capture = opponents.has(next.to) || pawn_capture;
            let quiet = !capture && next.promotion.is_none();
            if tactical_only && quiet {
                continue;
            }
            // Prefer the last iteration's move, promotions, then valuable
            // victims taken by inexpensive attackers.
            let exchange = capture.then(|| {
                let victim = board.piece_on(next.to).unwrap_or(Piece::Pawn);
                (victim, Reverse(group.piece))
            });
            let priority = (Some(next) == preferred, next.promotion, exchange);
            moves.push((Reverse(priority), next, quiet));
        }
        false
    });
    moves.sort_unstable_by_key(|&(priority, _, _)| priority);
    moves.into_iter().map(|(_, next, quiet)| (next, quiet))
}
