use crate::board::{Board, Color, Piece, Square};
use crate::{
    search::{MATE_THRESHOLD, search},
    uci::{limits, position},
};
use std::time::Duration;

#[test]
fn legal_moves() {
    // Original positions, in standard UCI coordinates. Pinned moves and moves
    // into check are intentionally absent from the legal sets.
    let cases = [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "a2a3 a2a4 b1a3 b1c3 b2b3 b2b4 c2c3 c2c4 d2d3 d2d4 e2e3 e2e4 f2f3 f2f4 g1f3 g1h3 g2g3 g2g4 h2h3 h2h4",
        ),
        (
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            "a7a5 a7a6 b7b5 b7b6 b8a6 b8c6 c7c5 c7c6 d7d5 d7d6 e7e5 e7e6 f7f5 f7f6 g7g5 g7g6 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2",
            "a2a3 a2a4 b1a3 b1c3 b2b3 b2b4 c2c3 c2c4 d1e2 d1f3 d1g4 d1h5 d2d3 d2d4 e1e2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f2f3 f2f4 g1e2 g1f3 g1h3 g2g3 g2g4 h2h3 h2h4",
        ),
        (
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
            "a7a5 a7a6 b7b5 b7b6 b8a6 b8c6 c5c4 d7d5 d7d6 d8a5 d8b6 d8c7 e7e5 e7e6 f7f5 f7f6 g7g5 g7g6 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "r1bqkbnr/pp1ppppp/2n5/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
            "a2a3 a2a4 b1a3 b1c3 b2b3 b2b4 c2c3 c2c4 d1e2 d2d3 d2d4 e1e2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f3d4 f3e5 f3g1 f3g5 f3h4 g2g3 g2g4 h1g1 h2h3 h2h4",
        ),
        (
            "r1bqkbnr/pp1ppppp/2n5/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq d3 0 3",
            "a7a5 a7a6 a8b8 b7b5 b7b6 c5c4 c5d4 c6a5 c6b4 c6b8 c6d4 c6e5 d7d5 d7d6 d8a5 d8b6 d8c7 e7e5 e7e6 f7f5 f7f6 g7g5 g7g6 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "r1bqkbnr/pp1ppppp/2n5/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq - 0 4",
            "a2a3 a2a4 b1a3 b1c3 b1d2 b2b3 b2b4 c1d2 c1e3 c1f4 c1g5 c1h6 c2c3 c2c4 d1d2 d1d3 d1d4 d1e2 e1d2 e1e2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f3d2 f3d4 f3e5 f3g1 f3g5 f3h4 g2g3 g2g4 h1g1 h2h3 h2h4",
        ),
        (
            "r1bqkbnr/pp1ppppp/2n5/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq - 0 4",
            "a7a5 a7a6 a8b8 b7b5 b7b6 c6a5 c6b4 c6b8 c6d4 c6e5 d7d5 d7d6 d8a5 d8b6 d8c7 e7e5 e7e6 f7f5 f7f6 g7g5 g7g6 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "r1bqkbnr/pp1ppppp/8/8/3nP3/8/PPP2PPP/RNBQKB1R w KQkq - 0 5",
            "a2a3 a2a4 b1a3 b1c3 b1d2 b2b3 b2b4 c1d2 c1e3 c1f4 c1g5 c1h6 c2c3 c2c4 d1d2 d1d3 d1d4 d1e2 d1f3 d1g4 d1h5 e1d2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f2f3 f2f4 g2g3 g2g4 h1g1 h2h3 h2h4",
        ),
        (
            "r1bqkbnr/pp1ppppp/8/8/3QP3/8/PPP2PPP/RNB1KB1R b KQkq - 0 5",
            "a7a5 a7a6 a8b8 b7b5 b7b6 d7d5 d7d6 d8a5 d8b6 d8c7 e7e5 e7e6 f7f5 f7f6 g7g5 g7g6 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "r1bqkbnr/pp1p1ppp/4p3/8/3QP3/8/PPP2PPP/RNB1KB1R w KQkq - 0 6",
            "a2a3 a2a4 b1a3 b1c3 b1d2 b2b3 b2b4 c1d2 c1e3 c1f4 c1g5 c1h6 c2c3 c2c4 d4a4 d4a7 d4b4 d4b6 d4c3 d4c4 d4c5 d4d1 d4d2 d4d3 d4d5 d4d6 d4d7 d4e3 d4e5 d4f6 d4g7 e1d1 e1d2 e1e2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f2f3 f2f4 g2g3 g2g4 h1g1 h2h3 h2h4",
        ),
        (
            "r1bqkbnr/pp1p1ppp/4p3/8/3QP3/2N5/PPP2PPP/R1B1KB1R b KQkq - 1 6",
            "a7a5 a7a6 a8b8 b7b5 b7b6 d7d5 d7d6 d8a5 d8b6 d8c7 d8e7 d8f6 d8g5 d8h4 e6e5 e8e7 f7f5 f7f6 f8a3 f8b4 f8c5 f8d6 f8e7 g7g5 g7g6 g8e7 g8f6 g8h6 h7h5 h7h6",
        ),
        (
            "r1bqkbnr/1p1p1ppp/p3p3/8/3QP3/2N5/PPP2PPP/R1B1KB1R w KQkq - 0 7",
            "a1b1 a2a3 a2a4 b2b3 b2b4 c1d2 c1e3 c1f4 c1g5 c1h6 c3a4 c3b1 c3b5 c3d1 c3d5 c3e2 d4a4 d4a7 d4b4 d4b6 d4c4 d4c5 d4d1 d4d2 d4d3 d4d5 d4d6 d4d7 d4e3 d4e5 d4f6 d4g7 e1d1 e1d2 e1e2 e4e5 f1a6 f1b5 f1c4 f1d3 f1e2 f2f3 f2f4 g2g3 g2g4 h1g1 h2h3 h2h4",
        ),
        (
            "r1b1k2r/3n1p1p/p2PpnpR/qpp1p3/5P2/2N5/PPPQB1P1/1K1R2N1 w kq - 0 16",
            "a2a3 a2a4 b1a1 b1c1 b2b3 b2b4 c3a4 c3b5 c3d5 c3e4 d1c1 d1e1 d1f1 d2c1 d2d3 d2d4 d2d5 d2e1 d2e3 e2b5 e2c4 e2d3 e2f1 e2f3 e2g4 e2h5 f4e5 f4f5 g1f3 g1h3 g2g3 g2g4 h6g6 h6h1 h6h2 h6h3 h6h4 h6h5 h6h7",
        ),
        (
            "7k/7p/8/1p5R/1P6/2Pb4/1r4PK/8 w - - 1 42",
            "c3c4 h2g1 h2g3 h2h1 h2h3 h5b5 h5c5 h5d5 h5e5 h5f5 h5g5 h5h3 h5h4 h5h6 h5h7",
        ),
        (
            "8/5p1p/2p1p1pk/4Q3/7P/5qP1/r4P2/2R3K1 b - - 0 34",
            "a2a1 a2a3 a2a4 a2a5 a2a6 a2a7 a2a8 a2b2 a2c2 a2d2 a2e2 a2f2 c6c5 f3a3 f3b3 f3c3 f3d1 f3d3 f3d5 f3e2 f3e3 f3e4 f3f2 f3f4 f3f5 f3f6 f3g2 f3g3 f3g4 f3h1 f3h5 f7f5 f7f6 g6g5",
        ),
        (
            "rnbqkb1r/1p2pppp/p4n2/3pP3/2B5/2N2N2/PP3PPP/R1BQK2R w KQkq - 0 8",
            "a1b1 a2a3 a2a4 b2b3 b2b4 c1d2 c1e3 c1f4 c1g5 c1h6 c3a4 c3b1 c3b5 c3d5 c3e2 c3e4 c4a6 c4b3 c4b5 c4d3 c4d5 c4e2 c4f1 d1a4 d1b3 d1c2 d1d2 d1d3 d1d4 d1d5 d1e2 e1d2 e1e2 e1f1 e1g1 e5e6 e5f6 f3d2 f3d4 f3g1 f3g5 f3h4 g2g3 g2g4 h1f1 h1g1 h2h3 h2h4",
        ),
        (
            "rnbqk2r/1p1n1ppp/p3p3/2b1P3/8/1BN2N2/PP3PPP/R1BQK2R w KQkq - 2 11",
            "a1b1 a2a3 a2a4 b3a4 b3c2 b3c4 b3d5 b3e6 c1d2 c1e3 c1f4 c1g5 c1h6 c3a4 c3b1 c3b5 c3d5 c3e2 c3e4 d1c2 d1d2 d1d3 d1d4 d1d5 d1d6 d1d7 d1e2 e1d2 e1e2 e1f1 e1g1 f3d2 f3d4 f3g1 f3g5 f3h4 g2g3 g2g4 h1f1 h1g1 h2h3 h2h4",
        ),
        (
            "rnbqk2r/1p1n1ppp/p3p3/2b1P3/8/1BN2N2/PP3PPP/R1BQ1RK1 b kq - 3 11",
            "a6a5 a8a7 b7b5 b7b6 b8c6 c5a3 c5a7 c5b4 c5b6 c5d4 c5d6 c5e3 c5e7 c5f2 c5f8 d7b6 d7e5 d7f6 d7f8 d8a5 d8b6 d8c7 d8e7 d8f6 d8g5 d8h4 e8e7 e8f8 e8g8 f7f5 f7f6 g7g5 g7g6 h7h5 h7h6 h8f8 h8g8",
        ),
        (
            "4rrk1/pp2b1pp/3p4/2pP3n/3N4/2NP1P2/PP1K1P1P/R6R w - c6 0 19",
            "a1b1 a1c1 a1d1 a1e1 a1f1 a1g1 a2a3 a2a4 b2b3 b2b4 c3a4 c3b1 c3b5 c3d1 c3e2 c3e4 d2c1 d2c2 d2d1 d2e1 d2e2 d2e3 d4b3 d4b5 d4c2 d4c6 d4e2 d4e6 d4f5 d5c6 f3f4 h1b1 h1c1 h1d1 h1e1 h1f1 h1g1 h2h3 h2h4",
        ),
    ];
    for (fen, expected) in cases {
        let board: Board = Board::from_fen(fen).unwrap();
        let mut moves: Vec<_> = board
            .legal_moves()
            .map(|(next, _)| next.to_string())
            .collect();
        moves.sort();
        assert_eq!(moves.join(" "), expected, "{fen}");
    }
}

#[test]
fn sicilian() {
    let moves = "startpos moves e2e4 c7c5 g1f3 b8c6 d2d4 c5d4 f3d4 c6d4 d1d4 e7e6 b1c3 a7a6 c1e3";
    let (board, history) = load(moves);
    assert_eq!(
        board,
        Board::from_fen("r1bqkbnr/1p1p1ppp/p3p3/8/3QP3/2N1B3/PPP2PPP/R3KB1R b KQkq - 1 7").unwrap()
    );
    assert_eq!(history.len(), 13);
    assert_eq!(history[0], Board::default());
}

fn solve(fen: &str, expected: &str) -> i32 {
    let board: Board = Board::from_fen(fen).unwrap();
    let (best, score) = search(&board, &[], Duration::MAX, 8).unwrap();
    assert_eq!(best.to_string(), expected, "{fen}");
    score
}

#[test]
fn mates() {
    let cases = [
        (
            "1r1r1n1k/4qpnP/p1b1p1pQ/P2pP1N1/2pP2P1/1pP5/1P3PK1/RB5R w - - 7 31",
            "h6g7",
        ),
        (
            "r5qr/p1R1B1p1/Q3p3/4Pp2/4n1k1/1P2P1Pp/P4P1P/5RK1 w - - 3 22",
            "a6e2",
        ),
        (
            "r5qr/p1R1B3/4p1k1/4P1p1/4pR2/1P2P1Pp/P3Q2P/6K1 w - - 2 26",
            "f4f6",
        ),
        (
            "2b1r1k1/5p2/1pp4Q/4p3/6p1/r2B1P2/2P3PP/q1B1K1NR w K - 0 22",
            "d3h7",
        ),
        (
            "r1bq1b1r/ppp4p/2n3p1/4p3/3Pp3/4B1P1/PPP1QP1P/R3K2k w Q - 0 15",
            "e2f1",
        ),
        (
            "2kr1b1r/R3qp1p/bQ5p/2Pp4/3P4/5N2/5PPP/5K1R w - - 0 20",
            "b6a6",
        ),
        (
            "r2qkb1r/ppp2ppp/2n2n2/8/2BP1P2/1Q3b2/PP4PP/RNB1K2R w KQkq - 0 9",
            "c4f7",
        ),
        ("3N4/p6k/b3N1pp/3pp3/R4p2/7P/P1r3PB/6K1 b - - 1 34", "c2c1"),
        ("2rR4/p4k2/1p2p2Q/5p2/5P2/8/PPP3q1/1KB4R b - - 0 27", "g2c2"),
        (
            "3r1r1k/1p2Nppp/p4n2/P1p1p3/4P3/6Pq/2P1NP2/R1B1QRK1 b - - 2 18",
            "f6g4",
        ),
        ("7k/pp5p/4p3/4P3/4b3/2KBqN2/6r1/3R1R2 b - - 2 37", "e3c5"),
    ];
    for (fen, expected) in cases {
        assert!(solve(fen, expected) > MATE_THRESHOLD, "{fen}");
    }
}

#[test]
fn puzzles() {
    let cases = [
        (
            "r5k1/1q3ppp/4p3/2p1P3/N7/2P5/P1R1QPPP/6K1 b - - 0 27",
            "b7b1",
        ),
        (
            "r3r1k1/pp1n2p1/2pq2p1/3p1p2/3P4/1NP2PnP/PP4P1/R1Q1RNK1 b - - 2 22",
            "g3e2",
        ),
        (
            "r3k2r/1p3ppp/1qnbpn2/pP1p4/3P1P2/2PB1Q2/P2N2PP/R1B2RK1 b kq - 0 12",
            "c6d4",
        ),
        (
            "r1bq1rk1/1p3pp1/p2p1n1p/2b1p3/2PnP3/P1NB4/1P1QNPPP/R1B2RK1 b - - 0 12",
            "d4b3",
        ),
        (
            "1r4k1/pp1r1p1p/2pp1P1Q/6P1/8/3q4/P5BP/4R1K1 b - - 1 27",
            "d3g6",
        ),
        (
            "r2q1rk1/1p3ppp/p2bb3/3pn3/8/P1N1Q3/1PP1BPPP/R1B2RK1 b - - 9 16",
            "d5d4",
        ),
        (
            "r2q1rk1/1b2b1pp/p1p1p3/2npPp2/3N1P2/2N1B3/PPP3PP/2RQ1RK1 w - - 0 1",
            "b2b4",
        ),
        (
            "r2qkb1r/5ppp/2np1n2/1N2p1B1/2b1P3/2N2P2/PPP3PP/R2QR1K1 b kq - 0 1",
            "c4b5",
        ),
        (
            "3r1rk1/1p4pp/2p2p2/p1b1BQ2/1qP5/1B1P3P/PP4P1/R6K w - - 0 22",
            "e5c3",
        ),
        ("8/6pk/3r1qpp/4N2P/3PQ3/8/5PP1/6K1 w - - 1 41", "h5g6"),
        (
            "2kr3r/pp2nppp/4p3/2p1Nq2/P7/2P5/1PnB1PPP/R2QR1K1 w - - 1 19",
            "g2g4",
        ),
        // Block the bishop's route to e4. https://lichess.org/Bt3y0wMs#66
        (
            "7k/pbNp1R1p/1p1P4/5p1p/P1P5/7P/1r4r1/K2R4 w - - 0 34",
            "c7d5",
        ),
        // Stay in front of the passed pawn. https://lichess.org/r3HDmHAu#90
        ("8/4R3/4p2p/8/4k1P1/4p2P/5rP1/5K2 w - - 5 46", "f1e1"),
    ];
    for (fen, expected) in cases {
        solve(fen, expected);
    }
}

#[test]
fn forced_mate_still_returns_a_legal_move() {
    let board = Board::from_fen("8/8/8/8/2k1b3/6KP/6r1/R4q2 w - - 1 54").unwrap();
    let (best, _) = search(&board, &[], Duration::MAX, 4).unwrap();
    assert_eq!(best.to_string(), "g3h4");
}

fn load(text: &str) -> (Board, Vec<Board>) {
    position(&text.split_whitespace().collect::<Vec<_>>()).unwrap()
}

#[test]
fn castling_and_moving_a_shield_pawn_commute() {
    let (first, _) = load("startpos moves g1f3 g8f6 g2g3 g7g6 f1g2 f8g7 h2h3 e8g8 e1g1 d7d6");
    let (second, _) = load("startpos moves g1f3 g8f6 g2g3 g7g6 f1g2 f8g7 e1g1 e8g8 h2h3 d7d6");
    assert_eq!(first, second);
    assert_eq!(
        crate::eval::evaluate(&first),
        crate::eval::evaluate(&second)
    );
}

#[test]
fn knight_promotion_checks_the_king() {
    // https://lichess.org/KrP6ggyg#110
    let (board, _) = load("fen 8/p3R3/7p/5p2/P2k4/2n3PP/2K1p1P1/1r6 b - - 1 55 moves e2e1n");
    assert!(board.in_check(board.turn));
    assert_eq!(
        board.at(Square { file: 4, rank: 0 }),
        Some((Color::Black, Piece::Knight))
    );
    let (best, _) = search(&board, &[], Duration::MAX, 3).unwrap();
    assert!(matches!(best.to_string().as_str(), "c2d2" | "e7e1"));
}

#[test]
fn repetition_needs_three_occurrences() {
    let cycle = "g1f3 g8f6 f3g1 f6g8";
    let (twice, prior) = load(&format!("startpos moves {cycle}"));
    assert!(search(&twice, &prior, Duration::ZERO, 3).is_some());
    let (thrice, prior) = load(&format!("startpos moves {cycle} {cycle}"));
    assert!(search(&thrice, &prior, Duration::MAX, 3).is_none());
}

#[test]
fn avoid_stalemate_when_winning() {
    // https://lichess.org/9jfVqjNo#124. Both Rg3 and f8=R win. An immediate f8=Q draws.
    let board = Board::from_fen("8/5P1k/8/8/p5R1/P6P/8/4K3 w - - 1 63").unwrap();
    let (best, score) = search(&board, &[], Duration::MAX, 5).unwrap();
    assert_ne!(best.to_string(), "f7f8q");
    assert!(score > MATE_THRESHOLD);

    // In a match against the original engine, treating this rook as a queen
    // hid Black's only legal reply.
    let (board, history) = load("fen 5r2/4P2k/8/6K1/8/8/8/6R1 w - - 0 112 moves e7f8r");
    let (reply, _) = search(&board, &history, Duration::MAX, 2).unwrap();
    assert_eq!(reply.to_string(), "h7g7");
}

#[test]
fn a_lone_king_prefers_the_center_even_against_a_queen() {
    // https://lichess.org/4cjfZNOM#157. In a replay White let Black stay
    // in the center until Black could claim a fifty-move draw.
    let edge = Board::from_fen("5Q2/8/8/8/8/8/4K3/2k5 b - - 0 79").unwrap();
    let center = Board::from_fen("5Q2/8/8/8/3k4/8/4K3/8 b - - 0 79").unwrap();
    assert!(crate::eval::evaluate(&center) > crate::eval::evaluate(&edge));
}

#[test]
fn a_check_evasion_must_survive_the_reply() {
    // After 25...Qg3+ both king moves allow mate, including 26.Kxh5 Rh2#.
    let board = Board::from_fen("6k1/pQp2pp1/2N5/2P3Kp/5P2/P2P2q1/1P2r3/R4R2 w - - 2 26").unwrap();
    let (_, score) = search(&board, &[], Duration::MAX, 1).unwrap();
    assert!(score < -MATE_THRESHOLD);
}

#[test]
fn defend_the_second_rank_instead_of_grabbing_the_bishop() {
    // https://lichess.org/4ol5tVAL#40. 21.Qxb7 allows 21...Re2+ and forced mate.
    let board = Board::from_fen("6k1/pbp2ppp/2N5/1QP5/5P1q/P2Pr3/1P4KP/R4R2 w - - 0 21").unwrap();
    let (best, _) = search(&board, &[], Duration::MAX, 9).unwrap();
    assert_eq!(best.to_string(), "f1f2");
}

#[test]
fn checkmate_precedes_a_fifty_move_draw() {
    let board = Board::from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 99 50").unwrap();
    let (best, score) = search(&board, &[], Duration::MAX, 1).unwrap();
    assert_eq!(best.to_string(), "g6g7");
    assert!(score > MATE_THRESHOLD);
}

#[test]
fn terminal_positions_have_no_move() {
    for fen in [
        "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1",
        "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",
        "7k/8/6K1/8/8/8/8/R7 w - - 100 51",
        "7k/8/6K1/8/8/8/8/N7 w - - 0 1",
        "7k/8/6K1/8/8/8/8/2B3b1 w - - 0 1",
    ] {
        let board = Board::from_fen(fen).unwrap();
        assert_eq!(search(&board, &[], Duration::MAX, 3), None, "{fen}");
    }
}

#[test]
fn clocks_use_the_side_to_move_and_respect_short_deadlines() {
    let blitz = [
        "wtime", "5000", "btime", "5001", "winc", "1000", "binc", "1000",
    ];
    assert_eq!(limits(&blitz, Color::White).0, Duration::from_millis(100));
    assert_eq!(limits(&blitz, Color::Black).0, Duration::from_millis(700));
    let scramble = ["wtime", "5000", "btime", "4999", "binc", "3000"];
    assert_eq!(
        limits(&scramble, Color::Black).0,
        Duration::from_millis(100)
    );
    assert_eq!(
        limits(&["wtime", "1000"], Color::White).0,
        Duration::from_millis(40)
    );
    let clocks = ["wtime", "200", "btime", "20", "winc", "100", "binc", "1000"];
    assert_eq!(limits(&clocks, Color::White).0, Duration::from_millis(58));
    assert_eq!(limits(&clocks, Color::Black).0, Duration::ZERO);
    let explicit = ["movetime", "7", "depth", "2"];
    assert_eq!(
        limits(&explicit, Color::White),
        (Duration::from_millis(7), 2)
    );
    assert!(position(&["startpos", "moves", "e2e5"]).is_none());
    assert!(position(&["fen", "bad"]).is_none());
}

#[test]
fn count_legal_move_sequences() {
    fn perft(board: &Board, depth: u8) -> u64 {
        if depth == 0 {
            return 1;
        }
        board
            .legal_moves()
            .map(|(_, child)| perft(&child, depth - 1))
            .sum()
    }

    // Standard perft positions. Counts checked independently with Stockfish 19.
    assert_eq!(perft(&Board::default(), 5), 4_865_609);
    for (fen, depth, expected) in [
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            4,
            4_085_603,
        ),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 5, 674_624),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            4,
            422_333,
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            4,
            2_103_487,
        ),
        (
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            4,
            3_894_594,
        ),
    ] {
        assert_eq!(
            perft(&Board::from_fen(fen).unwrap(), depth),
            expected,
            "{fen}"
        );
    }
}

#[test]
fn en_passant_must_leave_the_king_safe() {
    // Removing both pawns would expose the king on h5 to the rook on a5.
    let pinned = "7k/8/8/r4pPK/8/8/8/8 w - f6 0 2";
    let safe = "7k/8/8/5pPK/8/8/r7/8 w - f6 0 2";
    for (fen, legal) in [(pinned, false), (safe, true)] {
        let board = Board::from_fen(fen).unwrap();
        let without_target = Board::from_fen(&fen.replace("f6", "-")).unwrap();
        let can_capture = board
            .legal_moves()
            .any(|(next, _)| next.to_string() == "g5f6");
        assert_eq!(can_capture, legal);
        assert_eq!(board.same_position(&without_target), !legal);
    }
}

#[test]
fn castling_needs_a_safe_path_and_original_rook() {
    let through_check = "fen k4r2/8/8/8/8/8/8/4K2R w K - 0 1 moves e1g1";
    assert!(position(&through_check.split_whitespace().collect::<Vec<_>>()).is_none());

    let (board, _) = load("fen r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1 moves a1a8");
    assert_eq!(
        board,
        Board::from_fen("R3k2r/8/8/8/8/8/8/4K2R b Kk - 0 1").unwrap()
    );
}

#[test]
fn reject_invalid_positions() {
    for fen in [
        "8/8/8/8/8/8/8/8 w - - 0 1",
        "k7/8/8/8/8/8/8/4K2K w - - 0 1",
        "k7/8/8/8/8/8/8/4K3 w K - 0 1",
        "k7/8/8/8/8/8/8/4K3 w - f6 0 1",
        "k7/8/8/8/8/8/8/4K2P w - - 0 1",
        "k7/8/8/8/8/8/8/4K4 w - - 0 1",
        "k7/8/8/8/8/8/8/4K3 w - - 0 1 extra",
    ] {
        assert!(Board::from_fen(fen).is_none(), "{fen}");
    }
}
