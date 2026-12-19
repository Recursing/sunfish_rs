# Sunfish RS

A small Rust chess engine inspired by [Sunfish](https://github.com/thomasahle/sunfish).
The whole engine, including the chess rules, uses only the Rust standard library.

## Run it

```fish
cargo test --locked
cargo run --release --locked --bin uci_client
```

Try this in the engine, or point a chess GUI at the UCI executable.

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

Start with [the board](src/board.rs). It's an 8×8 array indexed by rank and
then file. Each square is empty or holds a color and a piece. The board stays
the same way up for both players. White pawns move up one rank, black pawns
move down one rank.

To see how a bishop moves, follow `candidates` into `targets`. From d4, step
one square diagonally to e5, then f6, and so on. Stop at the edge or the first
piece. Include that last square only if it holds an opponent. Rooks and queens
walk different directions. Kings and knights stop after one step.

These are candidate moves. To find the legal ones, `after` plays each move on a
copy and rejects it if our king is in check. This also handles pins. For example,
if a bishop stands between its king and an enemy rook on the same file, moving
the bishop exposes the king. Castling needs an extra check because
the king must also be safe before and during the move.

[Evaluation](src/eval.rs) adds up each side's material and positional bonuses.
A knight likes the center. A bishop earns points for each square it can reach
using the same walk as the move generator. The weights are rounded estimates
from fitting positions in the bot's games to Stockfish scores. Sunfish needs
no other engine to play.

[Search](src/search.rs) scores each move by asking what the opponent could
achieve in reply and negating the answer. It stops exploring a line once the
opponent has a better alternative. At the depth limit it still follows captures,
promotions and all replies to check.

Search starts at one ply and keeps the answer from each completed depth.
It tries the previous best move first and remembers other moves that let it
stop searching early. Late quiet moves get a shorter search first. A promising
move gets another look at full depth. This saves time but can overlook a quiet
tactic.

[Notation](src/notation.rs) reads FEN positions and writes moves like `e2e4`.
[UCI](src/uci.rs) reconstructs the game, budgets time and prints the chosen move.
The UCI executable is the interface for chess clients. The former Rust mailbox
types and search API have been replaced.

## Credits

Thanks to [Thomas Ahle](https://github.com/thomasahle/sunfish) for the original
Sunfish and [yuri91](https://github.com/yuri91) for the early Rust port.
The [Lichess bot](https://lichess.org/@/sunfish_rs_v2) may run a different revision.
