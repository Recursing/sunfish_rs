use crate::board::{Board, Move, Piece};
use crate::eval::evaluate;
use std::cmp::Reverse;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

const MATE: i32 = 30_000;
pub(crate) const MATE_THRESHOLD: i32 = MATE - 256;

struct Search {
    hints: Vec<Option<Move>>,
    cutoffs: [[u32; 64]; 64],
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
    if drawn(board, history) {
        return None;
    }
    let (fallback, _) = board.legal_moves().next()?;
    let mut best = (fallback, evaluate(board));
    let mut search = Search {
        hints: vec![None; 1 << 16],
        cutoffs: [[0; 64]; 64],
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
    if board.halfmoves >= 100 || insufficient_material(board) {
        return true;
    }
    // A pawn move or capture makes every earlier position unreachable.
    let recent = history.iter().rev().take(board.halfmoves as usize);
    recent
        .filter(|previous| board.same_position(previous))
        .nth(1)
        .is_some()
}

fn insufficient_material(board: &Board) -> bool {
    use Piece::*;
    let mut knights = 0;
    let mut bishops = [false; 2];
    for (square, _, piece) in board.pieces() {
        match piece {
            King => {}
            Bishop => bishops[((square.file + square.rank) % 2) as usize] = true,
            Knight => knights += 1,
            _ => return false,
        }
    }
    knights + bishops.iter().filter(|&&present| present).count() <= 1
}

impl Search {
    // A collision only changes move ordering. We never reuse a score or
    // play a hint without first finding it among the legal moves.
    fn slot(&self, board: &Board) -> usize {
        let mut key = DefaultHasher::new();
        board.squares.hash(&mut key);
        board.turn.hash(&mut key);
        key.finish() as usize % self.hints.len()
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
        let in_check = board.in_check(board.turn);
        let candidates = board.candidates();
        if !candidates.iter().any(|&next| board.after(next).is_some()) {
            return Some(if in_check { -MATE + ply } else { 0 });
        }
        if drawn(board, &self.history) {
            return Some(0);
        }

        // At the horizon, settle exchanges and promotions. In check we must
        // consider every escape, even a quiet one.
        let tactical_only = depth <= 0 && !in_check;
        if tactical_only {
            alpha = alpha.max(evaluate(board));
            if alpha >= beta {
                return Some(alpha);
            }
        }

        // The short tactical search rarely revisits a position.
        let slot = (depth > 0).then(|| self.slot(board));
        let preferred = slot.and_then(|index| self.hints[index]);
        let moves = self.order(board, candidates, preferred, tactical_only);
        let legal = moves
            .into_iter()
            .filter_map(|(next, quiet)| Some((next, board.after(next)?, quiet)));
        let mut best_move = None;
        self.history.push(*board);
        for (index, (next, child, quiet)) in legal.enumerate() {
            // Give late quiet moves a quick trial. If one might improve our
            // result, search it again at full depth before accepting it.
            let late_quiet = index >= 4 && quiet && !in_check;
            if depth >= 3 && late_quiet && !child.in_check(child.turn) {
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
                    if quiet && depth > 0 {
                        // Give more credit to moves that saved deeper searches.
                        self.cutoffs[next.from.index()][next.to.index()] += (depth * depth) as u32;
                    }
                    break;
                }
            }
        }
        self.history.pop();
        if let (Some(slot), Some(best)) = (slot, best_move) {
            self.hints[slot] = Some(best);
        }
        Some(alpha)
    }

    fn order(
        &self,
        board: &Board,
        candidates: Vec<Move>,
        preferred: Option<Move>,
        tactical_only: bool,
    ) -> Vec<(Move, bool)> {
        let mut moves = Vec::with_capacity(candidates.len());
        for next in candidates {
            let (_, attacker) = board.at(next.from).unwrap();
            let mut victim = board.at(next.to).map(|(_, piece)| piece);
            if attacker == Piece::Pawn && Some(next.to) == board.en_passant {
                victim = Some(Piece::Pawn);
            }
            let quiet = victim.is_none() && next.promotion.is_none();
            if tactical_only && quiet {
                continue;
            }
            // Prefer the last iteration's move, promotions, then valuable
            // victims taken by inexpensive attackers.
            let exchange = victim.map(|piece| (piece, Reverse(attacker)));
            // Quiet moves that refuted other lines tend to work here too.
            let history = self.cutoffs[next.from.index()][next.to.index()];
            let priority = (Some(next) == preferred, next.promotion, exchange, history);
            moves.push((Reverse(priority), next, quiet));
        }
        moves.sort_unstable_by_key(|&(priority, _, _)| priority);
        moves
            .into_iter()
            .map(|(_, next, quiet)| (next, quiet))
            .collect()
    }
}
