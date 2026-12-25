use std::collections::HashMap;
use std::io::{self, Write};
use std::time::Instant;

/* =========================================================
 * 1. TYPES, CONSTANTS & PIECE-SQUARE TABLES
 * ========================================================= */
const EMPTY: u8 = 0;
const WP: u8 = 1; const WN: u8 = 2; const WB: u8 = 3; const WR: u8 = 4; const WQ: u8 = 5; const WK: u8 = 6;
const BP: u8 = 7; const BN: u8 = 8; const BB: u8 = 9; const BR: u8 = 10; const BQ: u8 = 11; const BK: u8 = 12;

const PIECE_VALUES: [i32; 13] = [0, 100, 320, 330, 500, 900, 20000, 100, 320, 330, 500, 900, 20000];
const PHASE_WEIGHTS: [i32; 13] = [0, 0, 1, 1, 2, 4, 0, 0, 1, 1, 2, 4, 0];
const MAX_PHASE: i32 = 24;

const CENTER_4: [usize; 4] = [27, 28, 35, 36]; // d5, e5, d4, e4
const FILES: [char; 8] = ['a','b','c','d','e','f','g','h'];
const RANKS: [char; 8] = ['8','7','6','5','4','3','2','1'];

const PST_PAWN_MG: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 28, 28, 10,  5,  5,
     0,  0,  0, 24, 24,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];
const PST_KNIGHT_MG: [i32; 64] = [
   -50,-40,-30,-30,-30,-30,-40,-50,
   -40,-20,  0,  0,  0,  0,-20,-40,
   -30,  0, 10, 15, 15, 10,  0,-30,
   -30,  5, 15, 20, 20, 15,  5,-30,
   -30,  0, 15, 20, 20, 15,  0,-30,
   -30,  5, 10, 15, 15, 10,  5,-30,
   -40,-20,  0,  5,  5,  0,-20,-40,
   -50,-40,-30,-30,-30,-30,-40,-50,
];
const PST_BISHOP_MG: [i32; 64] = [
   -20,-10,-10,-10,-10,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5, 10, 10,  5,  0,-10,
   -10,  5,  5, 10, 10,  5,  5,-10,
   -10,  0, 10, 10, 10, 10,  0,-10,
   -10, 10, 10, 10, 10, 10, 10,-10,
   -10,  5,  0,  0,  0,  0,  5,-10,
   -20,-10,-10,-10,-10,-10,-10,-20,
];
const PST_ROOK_MG: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];
const PST_QUEEN_MG: [i32; 64] = [
   -20,-10,-10, -5, -5,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5,  5,  5,  5,  0,-10,
    -5,  0,  5,  5,  5,  5,  0, -5,
     0,  0,  5,  5,  5,  5,  0, -5,
   -10,  5,  5,  5,  5,  5,  0,-10,
   -10,  0,  5,  0,  0,  0,  0,-10,
   -20,-10,-10, -5, -5,-10,-10,-20,
];
const PST_KING_MG: [i32; 64] = [
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -20,-30,-30,-40,-40,-30,-30,-20,
   -10,-20,-20,-20,-20,-20,-20,-10,
    20, 20,  0,  0,  0,  0, 20, 20,
    20, 30, 10,  0,  0, 10, 30, 20,
];
const PST_KING_EG: [i32; 64] = [
   -50,-40,-30,-20,-20,-30,-40,-50,
   -30,-20,-10,  0,  0,-10,-20,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-30,  0,  0,  0,  0,-30,-30,
   -50,-30,-30,-30,-30,-30,-30,-50,
];

#[inline] fn is_white(p: u8) -> bool { p >= WP && p <= WK }
#[inline] fn is_black(p: u8) -> bool { p >= BP && p <= BK }
#[inline] fn is_color(p: u8, white: bool) -> bool { if white { is_white(p) } else { is_black(p) } }
#[inline] fn piece_type(p: u8) -> u8 { if p == EMPTY { 0 } else if p <= WK { p } else { p - 6 } }

fn piece_char(p: u8) -> char {
    match p {
        WP => 'P', WN => 'N', WB => 'B', WR => 'R', WQ => 'Q', WK => 'K',
        BP => 'p', BN => 'n', BB => 'b', BR => 'r', BQ => 'q', BK => 'k',
        _ => '.',
    }
}

/* =========================================================
 * 2. ZOBRIST HASHING
 * ========================================================= */
struct Zobrist {
    pieces: [[u64; 64]; 13],
    castling: [u64; 16],
    ep: [u64; 8],
    side: u64,
}

impl Zobrist {
    fn new() -> Self {
        let mut s: u64 = 0x9e3779b97f4a7c15;
        let mut next = || -> u64 {
            s ^= s >> 12;
            s ^= s << 25;
            s ^= s >> 27;
            s.wrapping_mul(0x2545f4914f6cdd1d)
        };
        let mut z = Zobrist { pieces: [[0; 64]; 13], castling: [0; 16], ep: [0; 8], side: 0 };
        for p in 1..13 { for sq in 0..64 { z.pieces[p][sq] = next(); } }
        for i in 0..16 { z.castling[i] = next(); }
        for i in 0..8 { z.ep[i] = next(); }
        z.side = next();
        z
    }
}

/* =========================================================
 * 3. MOVE, UNDO STATE, TT & EVAL BREAKDOWN
 * ========================================================= */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Move {
    from: u8,
    to: u8,
    promo: u8,
    capture: u8,
    is_ep: bool,
    is_castle: u8,
    is_double: bool,
}

impl Move {
    fn to_uci(&self) -> String {
        let mut s = format!(
            "{}{}{}{}",
            FILES[(self.from & 7) as usize], RANKS[(self.from >> 3) as usize],
            FILES[(self.to & 7) as usize],   RANKS[(self.to >> 3) as usize]
        );
        if self.promo != 0 {
            s.push(match self.promo { 2 => 'n', 3 => 'b', 4 => 'r', _ => 'q' });
        }
        s
    }
}

#[derive(Clone, Copy)]
struct UndoState {
    mv: Move,
    piece: u8,
    captured: u8,
    castling: u8,
    ep: i8,
    half_move: u16,
    full_move: u16,
    hash: u64,
    has_castled: u8,
}

#[derive(Clone, Copy)]
struct TTEntry {
    depth: i8,
    score: i32,
    flag: u8,
    best: Option<Move>,
}

struct EvalBreakdown {
    total: i32, mat: i32, open: i32, pawn: i32, pos: i32, king: i32, end: i32, tact: i32,
    phase_name: &'static str,
    motifs: Vec<String>,
}

/* =========================================================
 * 4. CHESS ENGINE
 * ========================================================= */
struct Engine {
    board: [u8; 64],
    white_to_move: bool,
    castling: u8,
    ep: i8,
    half_move: u16,
    full_move: u16,
    has_castled: u8,
    hash: u64,
    history: Vec<UndoState>,
    pos_counts: HashMap<u64, u8>,
    zobrist: Zobrist,
    tt: HashMap<u64, TTEntry>,
    killers: [[Option<Move>; 2]; 16],
    hist_heur: [i32; 4096],
    nodes: u64,
    stop: bool,
    end_time: Instant,
    time_ms: u64,
}

impl Engine {
    fn new() -> Self {
        let mut e = Engine {
            board: [EMPTY; 64],
            white_to_move: true,
            castling: 0b1111,
            ep: -1,
            half_move: 0,
            full_move: 1,
            has_castled: 0,
            hash: 0,
            history: Vec::with_capacity(256),
            pos_counts: HashMap::new(),
            zobrist: Zobrist::new(),
            tt: HashMap::new(),
            killers: [[None; 2]; 16],
            hist_heur: [0; 4096],
            nodes: 0,
            stop: false,
            end_time: Instant::now(),
            time_ms: 1000,
        };
        e.reset();
        e
    }

    fn reset(&mut self) {
        self.board = [EMPTY; 64];
        let back = [WR, WN, WB, WQ, WK, WB, WN, WR];
        for c in 0..8 {
            self.board[c] = back[c] + 6;
            self.board[8 + c] = BP;
            self.board[48 + c] = WP;
            self.board[56 + c] = back[c];
        }
        self.white_to_move = true;
        self.castling = 0b1111;
        self.ep = -1;
        self.half_move = 0;
        self.full_move = 1;
        self.has_castled = 0;
        self.history.clear();
        self.pos_counts.clear();
        self.tt.clear();
        self.hash = self.compute_hash();
        *self.pos_counts.entry(self.hash).or_insert(0) += 1;
    }

    fn load_fen(&mut self, fen: &str) {
        self.board = [EMPTY; 64];
        self.history.clear();
        self.pos_counts.clear();
        self.castling = 0;
        self.ep = -1;
        self.half_move = 0;
        self.full_move = 1;
        self.has_castled = 0;

        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.is_empty() { self.reset(); return; }

        let (mut r, mut c) = (0usize, 0usize);
        for ch in parts[0].chars() {
            match ch {
                '/' => { r += 1; c = 0; }
                '1'..='8' => c += (ch as u8 - b'0') as usize,
                _ => {
                    let p = match ch {
                        'P' => WP, 'N' => WN, 'B' => WB, 'R' => WR, 'Q' => WQ, 'K' => WK,
                        'p' => BP, 'n' => BN, 'b' => BB, 'r' => BR, 'q' => BQ, 'k' => BK,
                        _ => EMPTY,
                    };
                    if r < 8 && c < 8 { self.board[r * 8 + c] = p; c += 1; }
                }
            }
        }
        if parts.len() > 1 { self.white_to_move = parts[1] == "w"; }
        if parts.len() > 2 && parts[2] != "-" {
            for ch in parts[2].chars() {
                match ch {
                    'K' => self.castling |= 1,
                    'Q' => self.castling |= 2,
                    'k' => self.castling |= 4,
                    'q' => self.castling |= 8,
                    _ => {}
                }
            }
        }
        if parts.len() > 3 && parts[3] != "-" {
            let b = parts[3].as_bytes();
            if b.len() >= 2 {
                let f = (b[0] as i8) - (b'a' as i8);
                let rk = 8 - ((b[1] as i8) - (b'0' as i8));
                if (0..8).contains(&f) && (0..8).contains(&rk) {
                    self.ep = rk * 8 + f;
                }
            }
        }
        if parts.len() > 4 { self.half_move = parts[4].parse().unwrap_or(0); }
        if parts.len() > 5 { self.full_move = parts[5].parse().unwrap_or(1); }

        self.hash = self.compute_hash();
        *self.pos_counts.entry(self.hash).or_insert(0) += 1;
    }

    fn compute_hash(&self) -> u64 {
        let mut h = 0u64;
        for sq in 0..64 {
            let p = self.board[sq];
            if p != EMPTY { h ^= self.zobrist.pieces[p as usize][sq]; }
        }
        h ^= self.zobrist.castling[self.castling as usize];
        if self.ep >= 0 { h ^= self.zobrist.ep[(self.ep & 7) as usize]; }
        if !self.white_to_move { h ^= self.zobrist.side; }
        h
    }

    fn find_king(&self, white: bool) -> Option<usize> {
        let k = if white { WK } else { BK };
        self.board.iter().position(|&p| p == k)
    }

    fn is_attacked(&self, sq: usize, by_white: bool) -> bool {
        let r = (sq >> 3) as i32;
        let c = (sq & 7) as i32;
        let pawn = if by_white { WP } else { BP };
        let pr = if by_white { r + 1 } else { r - 1 };
        if (0..8).contains(&pr) {
            if c > 0 && self.board[(pr * 8 + c - 1) as usize] == pawn { return true; }
            if c < 7 && self.board[(pr * 8 + c + 1) as usize] == pawn { return true; }
        }
        let knight = if by_white { WN } else { BN };
        for (dr, dc) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
            let (nr, nc) = (r + dr, c + dc);
            if (0..8).contains(&nr) && (0..8).contains(&nc) && self.board[(nr * 8 + nc) as usize] == knight { return true; }
        }
        let king = if by_white { WK } else { BK };
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 { continue; }
                let (nr, nc) = (r + dr, c + dc);
                if (0..8).contains(&nr) && (0..8).contains(&nc) && self.board[(nr * 8 + nc) as usize] == king { return true; }
            }
        }
        let (bishop, rook, queen) = if by_white { (WB, WR, WQ) } else { (BB, BR, BQ) };
        for (dr, dc) in [(-1,-1),(-1,1),(1,-1),(1,1)] {
            let (mut nr, mut nc) = (r + dr, c + dc);
            while (0..8).contains(&nr) && (0..8).contains(&nc) {
                let p = self.board[(nr * 8 + nc) as usize];
                if p != EMPTY { if p == bishop || p == queen { return true; } break; }
                nr += dr; nc += dc;
            }
        }
        for (dr, dc) in [(-1,0),(1,0),(0,-1),(0,1)] {
            let (mut nr, mut nc) = (r + dr, c + dc);
            while (0..8).contains(&nr) && (0..8).contains(&nc) {
                let p = self.board[(nr * 8 + nc) as usize];
                if p != EMPTY { if p == rook || p == queen { return true; } break; }
                nr += dr; nc += dc;
            }
        }
        false
    }

    fn in_check(&self, white: bool) -> bool {
        self.find_king(white).map_or(false, |k| self.is_attacked(k, !white))
    }

    fn gen_pseudo(&self, white: bool, caps_only: bool) -> Vec<Move> {
        let mut moves = Vec::with_capacity(64);
        for i in 0..64 {
            let p = self.board[i];
            if p == EMPTY || !is_color(p, white) { continue; }
            let pt = piece_type(p);
            let r = (i >> 3) as i32;
            let c = (i & 7) as i32;

            match pt {
                1 => {
                    let dir = if white { -1 } else { 1 };
                    let start = if white { 6 } else { 1 };
                    let promo_r = if white { 0 } else { 7 };
                    let nr = r + dir;
                    if (0..8).contains(&nr) {
                        let fwd = (nr * 8 + c) as usize;
                        if self.board[fwd] == EMPTY {
                            if nr == promo_r {
                                for pr in [5,4,3,2] { moves.push(Move { from: i as u8, to: fwd as u8, promo: pr, capture: 0, is_ep: false, is_castle: 0, is_double: false }); }
                            } else if !caps_only {
                                moves.push(Move { from: i as u8, to: fwd as u8, promo: 0, capture: 0, is_ep: false, is_castle: 0, is_double: false });
                                if r == start {
                                    let fwd2 = ((r + 2 * dir) * 8 + c) as usize;
                                    if self.board[fwd2] == EMPTY {
                                        moves.push(Move { from: i as u8, to: fwd2 as u8, promo: 0, capture: 0, is_ep: false, is_castle: 0, is_double: true });
                                    }
                                }
                            }
                        }
                        for dc in [-1, 1] {
                            let nc = c + dc;
                            if (0..8).contains(&nc) {
                                let t = (nr * 8 + nc) as usize;
                                let tp = self.board[t];
                                if tp != EMPTY && !is_color(tp, white) {
                                    if nr == promo_r {
                                        for pr in [5,4,3,2] { moves.push(Move { from: i as u8, to: t as u8, promo: pr, capture: tp, is_ep: false, is_castle: 0, is_double: false }); }
                                    } else {
                                        moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: tp, is_ep: false, is_castle: 0, is_double: false });
                                    }
                                } else if t as i8 == self.ep {
                                    moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: if white { BP } else { WP }, is_ep: true, is_castle: 0, is_double: false });
                                }
                            }
                        }
                    }
                }
                2 => {
                    for (dr, dc) in [(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
                        let (nr, nc) = (r + dr, c + dc);
                        if (0..8).contains(&nr) && (0..8).contains(&nc) {
                            let t = (nr * 8 + nc) as usize;
                            let tp = self.board[t];
                            if if tp != EMPTY { !is_color(tp, white) } else { !caps_only } {
                                moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: tp, is_ep: false, is_castle: 0, is_double: false });
                            }
                        }
                    }
                }
                3 | 4 | 5 => {
                    let dirs: &[(i32, i32)] = match pt {
                        3 => &[(-1,-1),(-1,1),(1,-1),(1,1)],
                        4 => &[(-1,0),(1,0),(0,-1),(0,1)],
                        _ => &[(-1,-1),(-1,1),(1,-1),(1,1),(-1,0),(1,0),(0,-1),(0,1)],
                    };
                    for &(dr, dc) in dirs {
                        let (mut nr, mut nc) = (r + dr, c + dc);
                        while (0..8).contains(&nr) && (0..8).contains(&nc) {
                            let t = (nr * 8 + nc) as usize;
                            let tp = self.board[t];
                            if tp == EMPTY {
                                if !caps_only { moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: 0, is_ep: false, is_castle: 0, is_double: false }); }
                            } else {
                                if !is_color(tp, white) { moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: tp, is_ep: false, is_castle: 0, is_double: false }); }
                                break;
                            }
                            nr += dr; nc += dc;
                        }
                    }
                }
                6 => {
                    for dr in -1..=1 {
                        for dc in -1..=1 {
                            if dr == 0 && dc == 0 { continue; }
                            let (nr, nc) = (r + dr, c + dc);
                            if (0..8).contains(&nr) && (0..8).contains(&nc) {
                                let t = (nr * 8 + nc) as usize;
                                let tp = self.board[t];
                                if if tp != EMPTY { !is_color(tp, white) } else { !caps_only } {
                                    moves.push(Move { from: i as u8, to: t as u8, promo: 0, capture: tp, is_ep: false, is_castle: 0, is_double: false });
                                }
                            }
                        }
                    }
                    if !caps_only && !self.is_attacked(i, !white) {
                        if white && i == 60 {
                            if (self.castling & 1) != 0 && self.board[61] == EMPTY && self.board[62] == EMPTY && !self.is_attacked(61, false) && !self.is_attacked(62, false) {
                                moves.push(Move { from: 60, to: 62, promo: 0, capture: 0, is_ep: false, is_castle: 1, is_double: false });
                            }
                            if (self.castling & 2) != 0 && self.board[59] == EMPTY && self.board[58] == EMPTY && self.board[57] == EMPTY && !self.is_attacked(59, false) && !self.is_attacked(58, false) {
                                moves.push(Move { from: 60, to: 58, promo: 0, capture: 0, is_ep: false, is_castle: 2, is_double: false });
                            }
                        } else if !white && i == 4 {
                            if (self.castling & 4) != 0 && self.board[5] == EMPTY && self.board[6] == EMPTY && !self.is_attacked(5, true) && !self.is_attacked(6, true) {
                                moves.push(Move { from: 4, to: 6, promo: 0, capture: 0, is_ep: false, is_castle: 1, is_double: false });
                            }
                            if (self.castling & 8) != 0 && self.board[3] == EMPTY && self.board[2] == EMPTY && self.board[1] == EMPTY && !self.is_attacked(3, true) && !self.is_attacked(2, true) {
                                moves.push(Move { from: 4, to: 2, promo: 0, capture: 0, is_ep: false, is_castle: 2, is_double: false });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        moves
    }

    fn get_legal_moves(&mut self, caps_only: bool) -> Vec<Move> {
        let white = self.white_to_move;
        let pseudo = self.gen_pseudo(white, caps_only);
        let mut legal = Vec::with_capacity(pseudo.len());
        for m in pseudo {
            self.make_move(m);
            if !self.in_check(white) { legal.push(m); }
            self.unmake_move();
        }
        legal
    }

    fn make_move(&mut self, mv: Move) {
        let from = mv.from as usize;
        let to = mv.to as usize;
        let piece = self.board[from];
        let white = is_white(piece);
        let st = UndoState {
            mv, piece, captured: self.board[to],
            castling: self.castling, ep: self.ep,
            half_move: self.half_move, full_move: self.full_move,
            hash: self.hash, has_castled: self.has_castled,
        };
        self.history.push(st);

        self.hash ^= self.zobrist.pieces[piece as usize][from];
        if self.ep >= 0 { self.hash ^= self.zobrist.ep[(self.ep & 7) as usize]; }
        self.hash ^= self.zobrist.castling[self.castling as usize];

        if st.captured != EMPTY && !mv.is_ep {
            self.hash ^= self.zobrist.pieces[st.captured as usize][to];
        }
        let placed = if mv.promo != 0 { mv.promo + if white { 0 } else { 6 } } else { piece };
        self.board[to] = placed;
        self.board[from] = EMPTY;
        self.hash ^= self.zobrist.pieces[placed as usize][to];

        if mv.is_ep {
            let cap_sq = if white { to + 8 } else { to - 8 };
            let cp = self.board[cap_sq];
            self.hash ^= self.zobrist.pieces[cp as usize][cap_sq];
            self.board[cap_sq] = EMPTY;
        }
        if mv.is_castle == 1 {
            let (rf, rt) = if white { (63, 61) } else { (7, 5) };
            let rk = self.board[rf];
            self.hash ^= self.zobrist.pieces[rk as usize][rf] ^ self.zobrist.pieces[rk as usize][rt];
            self.board[rt] = rk; self.board[rf] = EMPTY;
            self.has_castled |= if white { 1 } else { 2 };
        } else if mv.is_castle == 2 {
            let (rf, rt) = if white { (56, 59) } else { (0, 3) };
            let rk = self.board[rf];
            self.hash ^= self.zobrist.pieces[rk as usize][rf] ^ self.zobrist.pieces[rk as usize][rt];
            self.board[rt] = rk; self.board[rf] = EMPTY;
            self.has_castled |= if white { 1 } else { 2 };
        }

        if piece == WK { self.castling &= !0b0011; }
        if piece == BK { self.castling &= !0b1100; }
        if from == 63 || to == 63 { self.castling &= !1; }
        if from == 56 || to == 56 { self.castling &= !2; }
        if from == 7  || to == 7  { self.castling &= !4; }
        if from == 0  || to == 0  { self.castling &= !8; }
        self.hash ^= self.zobrist.castling[self.castling as usize];

        self.ep = if mv.is_double { ((from + to) / 2) as i8 } else { -1 };
        if self.ep >= 0 { self.hash ^= self.zobrist.ep[(self.ep & 7) as usize]; }

        if piece_type(piece) == 1 || mv.capture != 0 { self.half_move = 0; } else { self.half_move += 1; }
        if !self.white_to_move { self.full_move += 1; }
        self.white_to_move = !self.white_to_move;
        self.hash ^= self.zobrist.side;
    }

    fn unmake_move(&mut self) {
        let Some(st) = self.history.pop() else { return };
        let from = st.mv.from as usize;
        let to = st.mv.to as usize;
        let white = is_white(st.piece);

        self.white_to_move = !self.white_to_move;
        self.castling = st.castling;
        self.ep = st.ep;
        self.half_move = st.half_move;
        self.full_move = st.full_move;
        self.hash = st.hash;
        self.has_castled = st.has_castled;

        self.board[from] = st.piece;
        self.board[to] = if st.mv.is_ep { EMPTY } else { st.captured };
        if st.mv.is_ep {
            let cap_sq = if white { to + 8 } else { to - 8 };
            self.board[cap_sq] = st.mv.capture;
        }
        if st.mv.is_castle == 1 {
            let (rf, rt) = if white { (63, 61) } else { (7, 5) };
            self.board[rf] = self.board[rt]; self.board[rt] = EMPTY;
        } else if st.mv.is_castle == 2 {
            let (rf, rt) = if white { (56, 59) } else { (0, 3) };
            self.board[rf] = self.board[rt]; self.board[rt] = EMPTY;
        }
    }

    fn evaluate_detailed(&self) -> EvalBreakdown {
        let (mut mat, mut open, mut pawn, mut pos, mut king, mut end, mut tact) = (0,0,0,0,0,0,0);
        let mut motifs = Vec::new();
        let mut phase = 0;
        let (mut pw_f, mut pb_f) = ([0i32; 8], [0i32; 8]);
        let (mut pw_sq, mut pb_sq) = (Vec::new(), Vec::new());
        let (mut bw, mut bb) = (0, 0);
        let (mut rw, mut rb) = (Vec::new(), Vec::new());
        let (mut wk, mut bk) = (None, None);

        for i in 0..64 {
            let p = self.board[i];
            if p == EMPTY { continue; }
            let white = is_white(p);
            let sign = if white { 1 } else { -1 };
            let pt = piece_type(p);
            let r = i >> 3;
            let f = i & 7;
            phase += PHASE_WEIGHTS[p as usize];
            mat += sign * PIECE_VALUES[p as usize];

            let idx = if white { i } else { (7 - r) * 8 + f };
            pos += sign * match pt {
                1 => PST_PAWN_MG[idx],
                2 => PST_KNIGHT_MG[idx],
                3 => PST_BISHOP_MG[idx],
                4 => PST_ROOK_MG[idx],
                5 => PST_QUEEN_MG[idx],
                _ => PST_KING_MG[idx],
            };

            match p {
                WP => { pw_f[f] += 1; pw_sq.push(i); }
                BP => { pb_f[f] += 1; pb_sq.push(i); }
                WB => bw += 1,
                BB => bb += 1,
                WR => rw.push(i),
                BR => rb.push(i),
                WK => wk = Some(i),
                BK => bk = Some(i),
                _ => {}
            }
        }
        let mg_w = (phase.min(MAX_PHASE) as f32) / (MAX_PHASE as f32);
        let eg_w = 1.0 - mg_w;

        if self.full_move <= 12 {
            for &csq in &CENTER_4 {
                let p = self.board[csq];
                if p != EMPTY {
                    let b = if piece_type(p) == 1 { 18 } else { 12 };
                    open += if is_white(p) { b } else { -b };
                }
            }
            for &sq in &[57, 58, 61, 62] { if self.board[sq] == WN || self.board[sq] == WB { open -= 20; } }
            for &sq in &[1, 2, 5, 6]     { if self.board[sq] == BN || self.board[sq] == BB { open += 20; } }
            if (self.has_castled & 1) != 0 { open += 45; }
            if (self.has_castled & 2) != 0 { open -= 45; }
            open = ((open as f32) * (0.4 + 0.6 * mg_w)) as i32;
        }

        let eval_pawns = |my: &[usize], my_f: &[i32; 8], opp_f: &[i32; 8], opp: &[usize], rooks: &[usize], white: bool, end_acc: &mut i32| -> i32 {
            let mut s = 0;
            let sign = if white { 1 } else { -1 };
            let my_p = if white { WP } else { BP };
            for &sq in my {
                let (r, f) = (sq >> 3, sq & 7);
                let adv = if white { 7 - r } else { r };
                if my_f[f] > 1 { s -= 15; }
                let left = if f > 0 { my_f[f - 1] } else { 0 };
                let right = if f < 7 { my_f[f + 1] } else { 0 };
                if left == 0 && right == 0 { s -= 18; }
                let mut passed = true;
                for of in f.saturating_sub(1)..=(f + 1).min(7) {
                    if opp_f[of] > 0 {
                        for &osq in opp {
                            if (osq & 7) == of {
                                let or = osq >> 3;
                                if if white { or < r } else { or > r } { passed = false; break; }
                            }
                        }
                    }
                    if !passed { break; }
                }
                if passed {
                    s += [0, 10, 20, 35, 60, 95, 160, 0][adv];
                    for &rq in rooks {
                        if (rq & 7) == f && if white { (rq >> 3) > r } else { (rq >> 3) < r } {
                            *end_acc += sign * 28;
                        }
                    }
                }
                let def_r = if white { r as i32 + 1 } else { r as i32 - 1 };
                if (0..8).contains(&def_r) {
                    if (f > 0 && self.board[(def_r * 8 + f as i32 - 1) as usize] == my_p) ||
                       (f < 7 && self.board[(def_r * 8 + f as i32 + 1) as usize] == my_p) { s += 8; }
                }
            }
            s
        };
        pawn += eval_pawns(&pw_sq, &pw_f, &pb_f, &pb_sq, &rw, true, &mut end);
        pawn -= eval_pawns(&pb_sq, &pb_f, &pw_f, &pw_sq, &rb, false, &mut end);

        if bw >= 2 { pos += 35; }
        if bb >= 2 { pos -= 35; }
        for &rq in &rw {
            let (r, f) = (rq >> 3, rq & 7);
            if pw_f[f] == 0 && pb_f[f] == 0 { pos += 24; } else if pw_f[f] == 0 { pos += 12; }
            if r == 1 { pos += 26; }
        }
        for &rq in &rb {
            let (r, f) = (rq >> 3, rq & 7);
            if pb_f[f] == 0 && pw_f[f] == 0 { pos -= 24; } else if pb_f[f] == 0 { pos -= 12; }
            if r == 6 { pos -= 26; }
        }
        if rw.len() == 2 && ((rw[0] >> 3) == (rw[1] >> 3) || (rw[0] & 7) == (rw[1] & 7)) { pos += 15; }
        if rb.len() == 2 && ((rb[0] >> 3) == (rb[1] >> 3) || (rb[0] & 7) == (rb[1] & 7)) { pos -= 15; }

        let eval_king = |k_opt: Option<usize>, white: bool, motifs: &mut Vec<String>| -> i32 {
            let Some(ksq) = k_opt else { return 0 };
            let (r, f) = ((ksq >> 3) as i32, (ksq & 7) as i32);
            let shield_r = if white { r - 1 } else { r + 1 };
            let my_p = if white { WP } else { BP };
            let mut s = 0;
            if (0..8).contains(&shield_r) {
                for df in -1..=1 {
                    let nf = f + df;
                    if (0..8).contains(&nf) && self.board[(shield_r * 8 + nf) as usize] == my_p { s += 14; }
                }
            }
            if (white && r == 7) || (!white && r == 0) {
                let mut escape = false;
                if (0..8).contains(&shield_r) {
                    for df in -1..=1 {
                        let nf = f + df;
                        if (0..8).contains(&nf) && self.board[(shield_r * 8 + nf) as usize] == EMPTY { escape = true; }
                    }
                }
                if !escape {
                    s -= 16;
                    if white == self.white_to_move { motifs.push("Back-rank weakness".to_string()); }
                }
            }
            ((s as f32) * mg_w) as i32
        };
        king += eval_king(wk, true, &mut motifs) - eval_king(bk, false, &mut motifs);

        if let Some(ksq) = wk { end += ((PST_KING_EG[ksq] as f32) * eg_w) as i32; }
        if let Some(ksq) = bk {
            let idx = (7 - (ksq >> 3)) * 8 + (ksq & 7);
            end -= ((PST_KING_EG[idx] as f32) * eg_w) as i32;
        }

        for sq in 0..64 {
            let p = self.board[sq];
            if p == EMPTY || piece_type(p) == 6 { continue; }
            let white = is_white(p);
            if self.is_attacked(sq, !white) && !self.is_attacked(sq, white) {
                let pen = (PIECE_VALUES[p as usize] as f32 * 0.25) as i32;
                tact += if white { -pen } else { pen };
                if PIECE_VALUES[p as usize] >= 320 && motifs.len() < 4 {
                    motifs.push(format!("Hanging {} {} on {}{}", if white { "W" } else { "B" }, piece_char(p), FILES[sq & 7], RANKS[sq >> 3]));
                }
            }
            let pt = piece_type(p);
            if pt == 2 || pt == 1 {
                let (r, f) = ((sq >> 3) as i32, (sq & 7) as i32);
                let offs: &[(i32, i32)] = if pt == 2 {
                    &[(-2,-1),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)]
                } else if white {
                    &[(-1,-1),(-1,1)]
                } else {
                    &[(1,-1),(1,1)]
                };
                let mut high = 0;
                for &(dr, dc) in offs {
                    let (nr, nc) = (r + dr, f + dc);
                    if (0..8).contains(&nr) && (0..8).contains(&nc) {
                        let tp = self.board[(nr * 8 + nc) as usize];
                        if tp != EMPTY && !is_color(tp, white) && PIECE_VALUES[tp as usize] > PIECE_VALUES[p as usize] { high += 1; }
                    }
                }
                if high >= 2 {
                    tact += if white { 40 } else { -40 };
                    if motifs.len() < 4 { motifs.push(format!("Fork by {} {}", if white { "W" } else { "B" }, piece_char(p))); }
                }
            }
        }
        if self.in_check(true)  { tact -= 35; motifs.push("White in check".to_string()); }
        if self.in_check(false) { tact += 35; motifs.push("Black in check".to_string()); }

        let total = mat + open + pawn + pos + king + end + tact;
        let phase_name = if phase >= 18 { "Opening" } else if phase >= 8 { "Middlegame" } else { "Endgame" };
        EvalBreakdown { total, mat, open, pawn, pos, king, end, tact, phase_name, motifs }
    }

    #[inline] fn evaluate(&self) -> i32 { self.evaluate_detailed().total }

    fn score_move(&self, m: &Move, ply: usize, tt_move: Option<Move>) -> i32 {
        if let Some(tm) = tt_move { if m.from == tm.from && m.to == tm.to { return 100_000; } }
        if m.capture != 0 {
            let victim = PIECE_VALUES[m.capture as usize];
            let attacker = PIECE_VALUES[self.board[m.from as usize] as usize];
            return 50_000 + victim * 10 - attacker;
        }
        if m.promo != 0 { return 40_000 + PIECE_VALUES[m.promo as usize]; }
        if ply < 16 {
            if let Some(k0) = self.killers[ply][0] { if m.from == k0.from && m.to == k0.to { return 30_000; } }
            if let Some(k1) = self.killers[ply][1] { if m.from == k1.from && m.to == k1.to { return 29_000; } }
        }
        self.hist_heur[(m.from as usize) * 64 + (m.to as usize)]
    }

    fn quiescence(&mut self, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        if (self.nodes & 2047) == 0 && Instant::now() >= self.end_time { self.stop = true; return 0; }
        let stand_pat = if self.white_to_move { 1 } else { -1 } * self.evaluate();
        if stand_pat >= beta { return beta; }
        if stand_pat > alpha { alpha = stand_pat; }

        let mut caps = self.get_legal_moves(true);
        caps.sort_by_key(|m| -self.score_move(m, 0, None));
        for m in caps {
            self.make_move(m);
            let score = -self.quiescence(-beta, -alpha);
            self.unmake_move();
            if self.stop { return 0; }
            if score >= beta { return beta; }
            if score > alpha { alpha = score; }
        }
        alpha
    }

    fn negamax(&mut self, mut depth: i8, mut alpha: i32, mut beta: i32, ply: usize, allow_null: bool) -> i32 {
        if self.stop { return 0; }
        if (self.nodes & 2047) == 0 && Instant::now() >= self.end_time { self.stop = true; return 0; }
        if ply > 0 && (self.half_move >= 100 || self.pos_counts.get(&self.hash).copied().unwrap_or(0) >= 3) { return 0; }

        let in_chk = self.in_check(self.white_to_move);
        if in_chk && ply < 24 { depth += 1; }

        let alpha_orig = alpha;
        let mut tt_move = None;
        if let Some(entry) = self.tt.get(&self.hash).copied() {
            tt_move = entry.best;
            if entry.depth >= depth {
                match entry.flag {
                    0 => return entry.score,
                    1 if entry.score > alpha => alpha = entry.score,
                    2 if entry.score < beta => beta = entry.score,
                    _ => {}
                }
                if alpha >= beta { return entry.score; }
            }
        }
        if depth <= 0 { return self.quiescence(alpha, beta); }

        self.nodes += 1;

        if allow_null && !in_chk && depth >= 3 && ply > 0 {
            let old_ep = self.ep;
            let old_hash = self.hash;
            if self.ep >= 0 { self.hash ^= self.zobrist.ep[(self.ep & 7) as usize]; }
            self.ep = -1;
            self.white_to_move = !self.white_to_move;
            self.hash ^= self.zobrist.side;

            let r = if depth >= 6 { 3 } else { 2 };
            let null_score = -self.negamax(depth - 1 - r, -beta, -beta + 1, ply + 1, false);

            self.white_to_move = !self.white_to_move;
            self.ep = old_ep;
            self.hash = old_hash;
            if self.stop { return 0; }
            if null_score >= beta { return beta; }
        }

        let mut legal = self.get_legal_moves(false);
        if legal.is_empty() {
            return if in_chk { -99_999 + ply as i32 } else { 0 };
        }
        legal.sort_by_key(|m| -self.score_move(m, ply, tt_move));

        let mut best_score = -1_000_000;
        let mut best_move = Some(legal[0]);
        for (i, m) in legal.into_iter().enumerate() {
            self.make_move(m);
            let gives_check = self.in_check(self.white_to_move);
            let score = if i == 0 {
                -self.negamax(depth - 1, -beta, -alpha, ply + 1, true)
            } else {
                let mut reduction = 0;
                if depth >= 3 && i >= 4 && m.capture == 0 && m.promo == 0 && !in_chk && !gives_check {
                    reduction = if i >= 10 && depth >= 5 { 2 } else { 1 };
                }
                let mut s = -self.negamax(depth - 1 - reduction, -alpha - 1, -alpha, ply + 1, true);
                if s > alpha && reduction > 0 {
                    s = -self.negamax(depth - 1, -alpha - 1, -alpha, ply + 1, true);
                }
                if s > alpha && s < beta {
                    s = -self.negamax(depth - 1, -beta, -alpha, ply + 1, true);
                }
                s
            };
            self.unmake_move();
            if self.stop { return 0; }
            if score > best_score { best_score = score; best_move = Some(m); }
            if score > alpha { alpha = score; }
            if alpha >= beta {
                if m.capture == 0 && ply < 16 {
                    self.killers[ply][1] = self.killers[ply][0];
                    self.killers[ply][0] = Some(m);
                    let hk = (m.from as usize) * 64 + (m.to as usize);
                    self.hist_heur[hk] += (depth as i32) * (depth as i32);
                }
                break;
            }
        }
        let flag = if best_score <= alpha_orig { 2 } else if best_score >= beta { 1 } else { 0 };
        if self.tt.len() < 400_000 {
            self.tt.insert(self.hash, TTEntry { depth, score: best_score, flag, best: best_move });
        }
        best_score
    }

    fn search(&mut self, max_depth: i8, time_ms: u64) -> (Option<Move>, i8, i32, u64) {
        self.nodes = 0;
        self.stop = false;
        self.time_ms = time_ms;
        self.end_time = Instant::now() + std::time::Duration::from_millis(time_ms);
        let (mut best_mv, mut reached, mut best_score) = (None, 0, 0);
        for d in 1..=max_depth {
            let sc = self.negamax(d, -1_000_000, 1_000_000, 0, true);
            if self.stop && d > 1 { break; }
            if let Some(entry) = self.tt.get(&self.hash) {
                best_mv = entry.best;
                best_score = sc;
                reached = d;
            }
            if Instant::now() >= self.end_time { break; }
        }
        (best_mv, reached, best_score, self.nodes)
    }

    fn uci_loop(&mut self) {
        let stdin = io::stdin();
        loop {
            let mut line = String::new();
            if stdin.read_line(&mut line).is_err() || line.is_empty() { break; }
            let cmd = line.trim();
            if cmd.is_empty() { continue; }
            let tokens: Vec<&str> = cmd.split_whitespace().collect();

            match tokens[0] {
                "uci" => {
                    println!("id name ClassicalChessRust");
                    println!("id author You");
                    println!("uciok");
                    let _ = io::stdout().flush();
                }
                "isready" => {
                    println!("readyok");
                    let _ = io::stdout().flush();
                }
                "ucinewgame" => self.reset(),
                "position" => {
                    let mut idx = 1;
                    if idx < tokens.len() && tokens[idx] == "startpos" {
                        self.reset();
                        idx += 1;
                    } else if idx < tokens.len() && tokens[idx] == "fen" {
                        idx += 1;
                        let mut fen_parts = Vec::new();
                        while idx < tokens.len() && tokens[idx] != "moves" {
                            fen_parts.push(tokens[idx]);
                            idx += 1;
                        }
                        self.load_fen(&fen_parts.join(" "));
                    }
                    if idx < tokens.len() && tokens[idx] == "moves" {
                        idx += 1;
                        while idx < tokens.len() {
                            let mv_str = tokens[idx];
                            let legal = self.get_legal_moves(false);
                            if let Some(m) = legal.into_iter().find(|m| m.to_uci() == mv_str) {
                                self.make_move(m);
                                *self.pos_counts.entry(self.hash).or_insert(0) += 1;
                            }
                            idx += 1;
                        }
                    }
                }
                "go" => {
                    let mut max_depth: i8 = 10;
                    let mut time_ms: u64 = 2000;
                    let mut i = 1;
                    while i < tokens.len() {
                        match tokens[i] {
                            "depth" if i + 1 < tokens.len() => {
                                max_depth = tokens[i + 1].parse().unwrap_or(10);
                                time_ms = 60_000;
                                i += 1;
                            }
                            "movetime" if i + 1 < tokens.len() => {
                                time_ms = tokens[i + 1].parse().unwrap_or(2000);
                                i += 1;
                            }
                            "wtime" if i + 1 < tokens.len() && self.white_to_move => {
                                let t: u64 = tokens[i + 1].parse().unwrap_or(20_000);
                                time_ms = (t / 25).max(100);
                                i += 1;
                            }
                            "btime" if i + 1 < tokens.len() && !self.white_to_move => {
                                let t: u64 = tokens[i + 1].parse().unwrap_or(20_000);
                                time_ms = (t / 25).max(100);
                                i += 1;
                            }
                            _ => {}
                        }
                        i += 1;
                    }
                    let (mv, d, sc, nodes) = self.search(max_depth, time_ms);
                    if let Some(m) = mv {
                        println!("info depth {} score cp {} nodes {} pv {}", d, sc, nodes, m.to_uci());
                        println!("bestmove {}", m.to_uci());
                    } else {
                        println!("bestmove 0000");
                    }
                    let _ = io::stdout().flush();
                }
                "quit" => break,
                _ => {}
            }
        }
    }

    fn print_board(&self) {
        println!("\n  +---+---+---+---+---+---+---+---+");
        for r in 0..8 {
            print!("{} |", RANKS[r]);
            for c in 0..8 { print!(" {} |", piece_char(self.board[r * 8 + c])); }
            println!("\n  +---+---+---+---+---+---+---+---+");
        }
        println!("    a   b   c   d   e   f   g   h");
        let ev = self.evaluate_detailed();
        println!("Phase: {} | Eval: {:+}cp (Mat:{:+} Open:{:+} Pawn:{:+} Pos:{:+} King:{:+} End:{:+} Tact:{:+})",
            ev.phase_name, ev.total, ev.mat, ev.open, ev.pawn, ev.pos, ev.king, ev.end, ev.tact);
        if !ev.motifs.is_empty() { println!("Motifs: {}", ev.motifs.join(", ")); }
    }
}

/* =========================================================
 * 5. MAIN LOOP (CLI + UCI)
 * ========================================================= */
fn main() {
    let mut engine = Engine::new();
    let stdin = io::stdin();
    let mut first = true;

    loop {
        if !first {
            let side = if engine.white_to_move { "White" } else { "Black" };
            print!("\n[{}]> ", side);
            let _ = io::stdout().flush();
        }
        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() || line.is_empty() { break; }
        let cmd = line.trim();

        if first && cmd == "uci" {
            println!("id name ClassicalChessRust");
            println!("id author You");
            println!("uciok");
            let _ = io::stdout().flush();
            engine.uci_loop();
            break;
        }
        if first {
            println!("Classical Chess Engine (Rust)");
            println!("Commands: <uci move e.g. e2e4> | go | eval | undo | new | uci | quit");
            engine.print_board();
            first = false;
        }

        match cmd {
            "uci" => {
                println!("id name ClassicalChessRust");
                println!("id author You");
                println!("uciok");
                let _ = io::stdout().flush();
                engine.uci_loop();
                break;
            }
            "quit" | "exit" => break,
            "new" => { engine.reset(); engine.print_board(); }
            "eval" => engine.print_board(),
            "undo" => {
                if !engine.history.is_empty() {
                    let k = engine.hash;
                    if let Some(cnt) = engine.pos_counts.get_mut(&k) { *cnt = cnt.saturating_sub(1); }
                    engine.unmake_move();
                }
                engine.print_board();
            }
            "go" => {
                let (mv, d, sc, nodes) = engine.search(10, 2500);
                if let Some(m) = mv {
                    println!("Engine plays: {} (depth {}, score {:+}cp, nodes {})", m.to_uci(), d, sc, nodes);
                    engine.make_move(m);
                    *engine.pos_counts.entry(engine.hash).or_insert(0) += 1;
                    engine.print_board();
                } else {
                    println!("No legal moves (game over).");
                }
            }
            "" => {}
            _ => {
                let legal = engine.get_legal_moves(false);
                if let Some(m) = legal.into_iter().find(|m| m.to_uci() == cmd) {
                    engine.make_move(m);
                    *engine.pos_counts.entry(engine.hash).or_insert(0) += 1;
                    engine.print_board();
                } else {
                    println!("Illegal move or unknown command: '{}'. Use UCI (e.g. e2e4) or 'go'.", cmd);
                }
            }
        }
    }
}
