# Sunfish RS

A small Rust chess engine inspired by [Sunfish](https://github.com/thomasahle/sunfish).
The whole engine, including the chess rules, uses only the Rust standard library.

Challenge it at [lichess.org/@/sunfish_rs_v2](https://lichess.org/@/sunfish_rs_v2).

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
move down one rank. `kings` stores the two king squares so `in_check`
can look for attacks directly from the king's square.

To see how a bishop moves, follow `candidates` into `targets`. From d4, step
one square diagonally to e5, then f6, and so on. Stop at the edge or the first
piece. Include that last square only if it holds an opponent. Kings and
knights stop after one step.

These are candidate moves. To find the legal ones, `after` plays each move on a
copy and rejects it if our king is in check. This also handles pins. For example,
if a bishop stands between its king and an enemy rook on the same file, moving
the bishop exposes the king. To castle, the king must start out of check.
Sunfish tests the first step and the full castling move with `after`.

[Evaluation](src/eval.rs) adds up each side's material and positional bonuses.
A knight likes the center. Bishops and rooks earn points for each square
they can reach using the same walk as the move generator. A king likes
the center too, but an enemy queen can make it dangerous. The penalty
shrinks as pieces come off the board, so Sunfish tries to drive a lone
king to the edge. The weights are rounded estimates from fitting positions
in the bot's games to Stockfish scores.

[Search](src/search.rs) uses [alpha-beta pruning](https://chessprogramming.org/Alpha-Beta)
with [iterative deepening](https://chessprogramming.org/Iterative_Deepening).
It starts one ply ahead (one move by one player), then adds a ply each pass.
If one reply already makes a move worse than an alternative, the engine can
skip the remaining replies.

[Move ordering](https://chessprogramming.org/Move_Ordering) helps find those
replies early. Sunfish tries the last best move first, then promotions and
captures. The [history heuristic](https://chessprogramming.org/History_Heuristic)
gives priority to quiet moves that cut other searches short.

If time runs out mid-pass, Sunfish keeps the best move it has finished
checking so far. The previous pass supplies a fallback.

Near the depth limit, [futility pruning](https://chessprogramming.org/Futility_Pruning)
skips quiet moves when even a gain of nearly a pawn per remaining ply would
leave the position worse than an alternative. The first legal move, checks
and escapes from check are exempt.

At the depth limit, [quiescence search](https://chessprogramming.org/Quiescence_Search)
follows captures and promotions to see how an exchange ends. With
[delta pruning](https://chessprogramming.org/Delta_Pruning), it skips captures
that look too small to matter. For example, a pawn capture rarely makes up
a rook-sized deficit. In check, it considers every legal escape.

[Late move reductions](https://chessprogramming.org/Late_Move_Reductions)
give quiet moves near the end of the list a shorter search. A move that looks
promising gets a second search at full depth. This saves time at the risk of
missing a quiet tactic.

[Notation](src/notation.rs) reads FEN positions and writes moves like `e2e4`.
[UCI](src/uci.rs) reconstructs the game, budgets time and prints the chosen move.
The UCI executable is the interface for chess clients. The former Rust mailbox
types and search API have been replaced.

## Credits

Thanks to [Thomas Ahle](https://github.com/thomasahle/sunfish) for the original
Sunfish and [yuri91](https://github.com/yuri91) for the early Rust port.
