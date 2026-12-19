use crate::board::{Board, Color::*, Move, Piece::*, Square};
use std::fmt;

impl fmt::Display for Square {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = (b'a' + self.file as u8) as char;
        write!(out, "{file}{}", self.rank + 1)
    }
}

impl fmt::Display for Move {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}{}", self.from, self.to)?;
        if let Some(piece) = self.promotion {
            let suffix = ["p", "n", "b", "r", "q", "k"][piece as usize];
            out.write_str(suffix)?;
        }
        Ok(())
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }
}

impl Board {
    pub fn from_fen(fen: &str) -> Option<Self> {
        let fields: Vec<_> = fen.split_whitespace().collect();
        let [layout, side, rights, target, clock, number] = fields[..] else {
            return None;
        };
        let turn = match side {
            "w" => White,
            "b" => Black,
            _ => return None,
        };
        let mut squares = [[None; 8]; 8];
        let mut kings = [None; 2];
        if layout.split('/').count() != 8 || number.parse::<u32>().ok()? == 0 {
            return None;
        }
        for (rank, row) in layout.split('/').rev().enumerate() {
            let mut file = 0;
            for symbol in row.chars() {
                let piece = match symbol.to_ascii_lowercase() {
                    '1'..='8' => {
                        file += symbol.to_digit(10)? as usize;
                        continue;
                    }
                    'p' if rank != 0 && rank != 7 => Pawn,
                    'n' => Knight,
                    'b' => Bishop,
                    'r' => Rook,
                    'q' => Queen,
                    'k' => King,
                    _ => return None,
                };
                let color = if symbol.is_ascii_uppercase() {
                    White
                } else {
                    Black
                };
                *squares[rank].get_mut(file)? = Some((color, piece));
                if piece == King {
                    let king = &mut kings[color as usize];
                    if king.is_some() {
                        return None;
                    }
                    *king = Some(Square {
                        file: file as i8,
                        rank: rank as i8,
                    });
                }
                file += 1;
            }
            if file != 8 {
                return None;
            }
        }
        let mut castling = [[false; 2]; 2];
        if rights != "-" {
            for symbol in rights.chars() {
                let (color, side) = match symbol {
                    'Q' => (White, 0),
                    'K' => (White, 1),
                    'q' => (Black, 0),
                    'k' => (Black, 1),
                    _ => return None,
                };
                let home = squares[color.relative_rank(0) as usize];
                if home[4] != Some((color, King)) || home[7 * side] != Some((color, Rook)) {
                    return None;
                }
                castling[color as usize][side] = true;
            }
        }
        let en_passant = match target.as_bytes() {
            b"-" => None,
            &[file @ b'a'..=b'h', rank @ (b'3' | b'6')] => {
                let file = (file - b'a') as i8;
                let rank = (rank - b'1') as i8;
                if turn.relative_rank(rank) != 5
                    || squares[rank as usize][file as usize].is_some()
                    || squares[turn.relative_rank(4) as usize][file as usize]
                        != Some((turn.other(), Pawn))
                {
                    return None;
                }
                Some(Square { file, rank })
            }
            _ => return None,
        };
        let board = Board {
            squares,
            turn,
            kings: [kings[0]?, kings[1]?],
            castling,
            en_passant,
            halfmoves: clock.parse().ok()?,
        };
        (!board.in_check(turn.other())).then_some(board)
    }
}
