use crate::{
    board::{Board, Color},
    search::search,
};
use std::{io, time::Duration};

pub(crate) fn position(words: &[&str]) -> Option<(Board, Vec<Board>)> {
    let (mut board, tail) = match words {
        ["startpos", rest @ ..] => (Board::default(), rest),
        ["fen", rest @ ..] if rest.len() >= 6 => {
            (Board::from_fen(&rest[..6].join(" "))?, &rest[6..])
        }
        _ => return None,
    };
    let mut history = Vec::new();
    if !tail.is_empty() {
        for text in tail.strip_prefix(&["moves"])? {
            let (_, child) = board
                .legal_moves()
                .find(|(next, _)| next.to_string() == *text)?;
            history.push(board);
            board = child;
        }
    }
    Some((board, history))
}

pub(crate) fn limits(words: &[&str], color: Color) -> (Duration, i32) {
    let value = |name| {
        words.windows(2).find(|pair| pair[0] == name)?[1]
            .parse::<u64>()
            .ok()
    };
    let depth = value("depth").unwrap_or(64).clamp(1, 64) as i32;
    let (clock, increment) = match color {
        Color::White => ("wtime", "winc"),
        Color::Black => ("btime", "binc"),
    };
    let milliseconds = if let Some(time) = value("movetime") {
        time
    } else if let Some(left) = value(clock) {
        // Keep 50 ms for delivery and never spend more than half of the rest.
        let mut target = left / 25 + value(increment).unwrap_or(0) / 2;
        if left <= 5_000 {
            target = target.min(100);
        }
        target.min(left.saturating_sub(50) / 2)
    } else if value("depth").is_some() {
        return (Duration::MAX, depth);
    } else {
        1000
    };
    (Duration::from_millis(milliseconds), depth)
}

pub fn uci_loop() {
    let mut game = Some((Board::default(), Vec::new()));
    for line in io::stdin().lines().map_while(Result::ok) {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            ["quit"] => break,
            ["uci"] => println!("id name Sunfish_rs\nuciok"),
            ["isready"] => println!("readyok"),
            ["ucinewgame"] => game = Some((Board::default(), Vec::new())),
            ["position", rest @ ..] => game = position(rest),
            ["go", rest @ ..] => {
                let best = game.as_ref().and_then(|(board, history)| {
                    let (time, depth) = limits(rest, board.turn);
                    let (next, _) = search(board, history, time, depth)?;
                    Some(next.to_string())
                });
                println!("bestmove {}", best.as_deref().unwrap_or("0000"));
            }
            _ => {}
        }
    }
}
