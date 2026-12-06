pub const DATA: &str = include_str!("../academy/cours.txt");


#[derive(Clone, Copy)]
pub struct Block {
    pub kind: &'static str,
    pub head: &'static str,
    pub body: &'static str,
}


pub struct Blocks {
    rest: &'static str,
}


pub fn blocks() -> Blocks {
    Blocks { rest: DATA }
}


impl Iterator for Blocks {
    type Item = Block;

    fn next(&mut self) -> Option<Block> {
        let mut s = self.rest;
        while !s.starts_with('@') {
            match s.find('\n') {
                Some(i) => s = &s[i + 1..],
                None => {
                    self.rest = "";
                    return None;
                }
            }
        }
        let (header, after) = match s.find('\n') {
            Some(i) => (&s[..i], &s[i + 1..]),
            None => (s, ""),
        };
        let end = if after.starts_with('@') {
            0
        } else {
            match after.find("\n@") {
                Some(i) => i + 1,
                None => after.len(),
            }
        };
        let header = header[1..].trim_end();
        let (kind, head) = match header.find(' ') {
            Some(i) => (&header[..i], header[i + 1..].trim()),
            None => (header, ""),
        };
        self.rest = &after[end..];
        Some(Block { kind, head, body: &after[..end] })
    }
}


pub fn level_count() -> usize {
    blocks().filter(|b| b.kind == "level").count()
}


pub fn level_title(l: usize) -> &'static str {
    blocks().filter(|b| b.kind == "level").nth(l).map(|b| b.head).unwrap_or("")
}


fn level_blocks(l: usize) -> impl Iterator<Item = Block> {
    let mut seen = 0usize;
    blocks()
        .skip_while(move |b| {
            if b.kind == "level" {
                seen += 1;
            }
            !(b.kind == "level" && seen == l + 1)
        })
        .skip(1)
        .take_while(|b| b.kind != "level")
}


pub fn lesson_count(l: usize) -> usize {
    level_blocks(l).filter(|b| b.kind == "lesson").count()
}


pub fn lesson_title(l: usize, i: usize) -> &'static str {
    level_blocks(l).filter(|b| b.kind == "lesson").nth(i).map(|b| b.head).unwrap_or("")
}


fn lesson_blocks(l: usize, i: usize) -> impl Iterator<Item = Block> {
    let mut seen = 0usize;
    level_blocks(l)
        .skip_while(move |b| {
            if b.kind == "lesson" {
                seen += 1;
            }
            !(b.kind == "lesson" && seen == i + 1)
        })
        .skip(1)
        .take_while(|b| b.kind != "lesson")
}


pub fn step_count(l: usize, i: usize) -> usize {
    lesson_blocks(l, i).count()
}


pub fn step(l: usize, i: usize, s: usize) -> Option<Block> {
    lesson_blocks(l, i).nth(s)
}


pub fn is_exam(title: &str) -> bool {
    title.starts_with("Examen")
}


pub fn lesson_flat(l: usize, i: usize) -> usize {
    (0..l).map(lesson_count).sum::<usize>() + i
}


pub fn lesson_total() -> usize {
    (0..level_count()).map(lesson_count).sum()
}


pub fn line_moves(body: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    body.split('\n').filter_map(|l| {
        let l = l.trim();
        if l.is_empty() {
            return None;
        }
        match l.find('|') {
            Some(i) => Some((l[..i].trim(), l[i + 1..].trim())),
            None => Some((l, "")),
        }
    })
}


pub fn quiz_parts(body: &'static str) -> (&'static str, &'static str) {
    let mut pos = 0usize;
    for raw in body.split_inclusive('\n') {
        if raw.trim() == "--" {
            return (&body[..pos], &body[pos + raw.len()..]);
        }
        pos += raw.len();
    }
    (body, "")
}


pub fn wrap<F: FnMut(&[u8])>(text: &str, width: usize, mut out: F) {
    let w = width.clamp(8, 63);
    let mut line = [0u8; 64];
    let mut n = 0usize;
    let mut started = false;
    let mut blank = false;
    for raw in text.split('\n') {
        let l = raw.trim();
        if l.is_empty() {
            if n > 0 {
                out(&line[..n]);
                n = 0;
            }
            blank = started;
            continue;
        }
        if blank {
            out(&[]);
            blank = false;
        }
        started = true;
        for word in l.split(' ').filter(|x| !x.is_empty()) {
            let mut bytes = word.as_bytes();
            while bytes.len() > w {
                if n > 0 {
                    out(&line[..n]);
                    n = 0;
                }
                out(&bytes[..w]);
                bytes = &bytes[w..];
            }
            if n > 0 && n + 1 + bytes.len() > w {
                out(&line[..n]);
                n = 0;
            }
            if n > 0 {
                line[n] = b' ';
                n += 1;
            }
            line[n..n + bytes.len()].copy_from_slice(bytes);
            n += bytes.len();
        }
    }
    if n > 0 {
        out(&line[..n]);
    }
}


pub fn count_lines(text: &str, width: usize) -> usize {
    let mut c = 0;
    wrap(text, width, |_| c += 1);
    c
}

pub fn quiz_count() -> usize {
    blocks().filter(|b| b.kind == "quiz").count()
}


pub fn nth_quiz(n: usize) -> Option<Block> {
    blocks().filter(|b| b.kind == "quiz").nth(n)
}
