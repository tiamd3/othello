use std::fmt;
use std::ops::Add;

#[derive(Eq, PartialEq, Copy, Clone)]
pub struct Pos {
    pub r: isize,
    pub c: isize,
}

impl Pos {
    pub fn add_pair(&self, pair: &(isize, isize)) -> Pos {
        Pos { r: self.r + pair.0, c: self.c + pair.1 }
    }
    
    pub fn add_pair_mut(&mut self, pair: &(isize, isize)) {
        self.r += pair.0;
        self.c += pair.1;
    }
}

impl Default for Pos {
    fn default() -> Pos {
        Pos { r: 0, c: 0 }
    }
}
impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.r, self.c)
    }
}

impl fmt::Debug for Pos {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.r, self.c)
    }
}

pub fn position(r: usize, c: usize) -> Pos { Pos { r: r as isize, c: c as isize } }

impl Add for Pos {
    type Output = Pos;
    fn add(self, other: Pos) -> Pos {
        Pos { r: self.r + other.r, c: self.c + other.c }
    }
}
