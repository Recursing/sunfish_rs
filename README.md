# Sunfish RS

A small Rust chess engine inspired by [Sunfish](https://github.com/thomasahle/sunfish).
[cozy-chess](https://docs.rs/cozy-chess/) handles the rules. Sunfish decides what to play.

## Run it

```fish
cargo test --locked
cargo run --release --locked --bin uci_client
```

Try this in the engine, or point a chess GUI at `target/release/uci_client`.

```text
uci
isready
position startpos moves e2e4 c7c5
go movetime 500
quit
```

The engine accepts standard UCI moves, including castling and all four promotions.
Use `position startpos` or `position fen` with all six FEN fields, then optionally
`moves` and a list of moves. Include the history to detect repetitions.
Search is synchronous. Use a fixed depth, a move time in milliseconds or the
players' clocks and increments. Pondering and asynchronous stop are unsupported.

## How to read the engine

1. [Evaluation](src/eval.rs) adds up each side's material and positional bonuses.
   A positive score favours the side about to move. The same position always
   gets the same static score, regardless of how the pieces got there.
2. [Search](src/search.rs) asks what the opponent could achieve after each
   legal move and negates the answer. It stops exploring a line once the
   opponent has a better alternative. At the depth limit it still follows
   captures, promotions and all replies to check.
3. [UCI](src/uci.rs) reconstructs the game, budgets time and prints the chosen move.

The evaluation weights are rounded estimates from fitting positions in the
bot's games to Stockfish scores. Sunfish needs no other engine to play.

Search starts at one ply and keeps the answer from each completed depth.
The previous best move gets tried first next time. The table stores only
move suggestions, so every move still has to appear in the legal list.
Late quiet moves get a shorter search first. A promising move gets another
look at full depth. This saves time but can overlook a quiet tactic.

The UCI executable is the interface for chess clients. The former Rust mailbox
types and search API have been replaced.

## Credits

Thanks to [Thomas Ahle](https://github.com/thomasahle/sunfish) for the original
Sunfish and [yuri91](https://github.com/yuri91) for the early Rust port.
The [Lichess bot](https://lichess.org/@/sunfish_rs_v2) may run a different revision.
