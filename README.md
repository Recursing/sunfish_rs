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
With five seconds or less on its clock, Sunfish budgets at most 100 ms per
move. An explicit `movetime` overrides the clock.

## How to read the engine

Start with [the board](src/board.rs). It's an 8×8 array indexed by rank and
then file. Each square is empty or holds a color and a piece. The board stays
the same way up for both players. `kings` stores the two king squares so
Sunfish can find either king without scanning the board.

To see how a bishop moves, follow `candidates` into `targets`. From d4, step
one square diagonally to e5, then f6, and so on. Stop at the edge or the first
piece. Include that last square only if it holds an opponent.

`in_check` uses the same walk in reverse. Imagine a bishop on the king's
square. If it can capture an enemy bishop or queen, the king is in check.
This works for pawns too. From a white king on e4, look at the two squares
a white pawn could attack, d5 and f5. A black pawn on either attacks e4.

To find legal moves, `after` plays each candidate on a copy of the board and
rejects it if our king is in check. This also handles pins. For example,
if a bishop stands between its king and an enemy rook on the same file, moving
the bishop exposes the king. To castle, the king must start out of check.
Sunfish tests the first step and the full castling move with `after`.

[Evaluation](src/eval.rs) adds up each side's material and positional bonuses.
Pawns earn more as they advance. Knights and queens like the center. Bishops
and rooks earn points for each square returned by `targets`.

A king earns 18 points for each file or rank closer to the center. Each
opposing knight, bishop, rook or queen earns 8 points for the same change.
Moving one file inward costs 14 points against four pieces and gains 10
against one. As pieces come off the board, the king can help its pawns.

A pawn is worth 100 points. The side to move gets 15 points for having the
first chance to act. The weights are rounded estimates fitted to Stockfish
scores for positions from the bot's games.

[Search](src/search.rs) uses [alpha-beta pruning](https://chessprogramming.org/Alpha-Beta)
with [iterative deepening](https://chessprogramming.org/Iterative_Deepening).
It starts one ply ahead (one move by one player), then adds a ply each pass.
If one reply already makes a move worse than an alternative, the engine can
skip the remaining replies.

[Move ordering](https://chessprogramming.org/Move_Ordering) helps find those
replies early. Sunfish keeps promising moves in a small hash table. If it
finds a hint for this position, it tries that move first, subject to the
usual legality check. Next come promotions and captures. The
[history heuristic](https://chessprogramming.org/History_Heuristic) gives
priority to quiet moves that cut other searches short.

If time runs out mid-pass, Sunfish keeps the best move it has finished
checking so far. The previous pass supplies a fallback.

Near the depth limit, [futility pruning](https://chessprogramming.org/Futility_Pruning)
skips quiet moves when even a gain of nearly a pawn per remaining ply would
leave the position worse than an alternative. The first legal move, checks
and escapes from check are exempt.

With three plies or fewer left, a [check extension](https://chessprogramming.org/Check_Extensions)
lets the engine search an escape without spending a ply. This gives it a
chance to see the next threat, such as a rook moving to deliver mate.

At the depth limit, [quiescence search](https://chessprogramming.org/Quiescence_Search)
follows captures and promotions to see how an exchange ends. With
[delta pruning](https://chessprogramming.org/Delta_Pruning), it skips captures
that look too small to matter. For example, a pawn capture rarely makes up
a rook-sized deficit. In check, it considers every legal escape.

[Late move reductions](https://chessprogramming.org/Late_Move_Reductions)
give quiet moves near the end of the list a shorter search. A move that looks
promising gets a second search at full depth. This saves time at the cost of
occasionally missing a quiet tactic.

[Notation](src/notation.rs) reads FEN positions and writes moves like `e2e4`.
[UCI](src/uci.rs) reconstructs the game, budgets time and prints the chosen move.
The UCI executable is the interface for chess clients. The former Rust mailbox
types and search API have been replaced.

## Credits

Thanks to [Thomas Ahle](https://github.com/thomasahle/sunfish) for the original
Sunfish and [yuri91](https://github.com/yuri91) for the early Rust port.
