//! Dữ liệu lưu trên trình duyệt (localStorage): câu làm sai, lịch sử, điểm cao nhất.
//! Định dạng văn bản theo dòng, tự viết để không phụ thuộc crate ngoài.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Practice,
    Exam,
}

impl Mode {
    pub fn code(self) -> char {
        match self {
            Mode::Practice => 'p',
            Mode::Exam => 'e',
        }
    }
    pub fn from_code(c: &str) -> Mode {
        if c == "e" { Mode::Exam } else { Mode::Practice }
    }
    pub fn label(self) -> &'static str {
        match self {
            Mode::Practice => "Luyện tập",
            Mode::Exam => "Thi thử",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub key: String,
    pub title: String,
    pub mode: Mode,
    pub correct: usize,
    pub total: usize,
    pub date_ms: f64,
    pub duration_s: u64,
}

pub const MAX_HISTORY: usize = 50;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saved {
    /// Số thứ tự (trong bộ đề gốc) các câu đang làm sai.
    pub wrong: BTreeSet<u32>,
    /// Lịch sử, cũ trước mới sau.
    pub history: Vec<HistoryEntry>,
    /// Kết quả tốt nhất theo mã đề: (số câu đúng, tổng số câu).
    pub best: BTreeMap<String, (usize, usize)>,
}

fn clean(s: &str) -> String {
    s.replace(['|', '\n', '\r'], " ")
}

impl Saved {
    pub fn serialize(&self) -> String {
        let mut s = String::from("ktct-v1\n");
        let wrong: Vec<String> = self.wrong.iter().map(|n| n.to_string()).collect();
        s.push_str(&format!("wrong:{}\n", wrong.join(",")));
        for (k, (c, t)) in &self.best {
            s.push_str(&format!("best:{}|{}|{}\n", clean(k), c, t));
        }
        for h in &self.history {
            s.push_str(&format!(
                "h:{}|{}|{}|{}|{}|{}|{}\n",
                h.date_ms as i64,
                h.mode.code(),
                h.correct,
                h.total,
                h.duration_s,
                clean(&h.key),
                clean(&h.title)
            ));
        }
        s
    }

    /// Đọc dữ liệu đã lưu; dòng hỏng được bỏ qua thay vì làm hỏng cả ứng dụng.
    pub fn parse(src: &str) -> Saved {
        let mut saved = Saved::default();
        let mut lines = src.lines();
        if lines.next() != Some("ktct-v1") {
            return saved;
        }
        for line in lines {
            if let Some(rest) = line.strip_prefix("wrong:") {
                saved.wrong = rest.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            } else if let Some(rest) = line.strip_prefix("best:") {
                let p: Vec<&str> = rest.split('|').collect();
                if p.len() == 3 {
                    if let (Ok(c), Ok(t)) = (p[1].parse(), p[2].parse()) {
                        saved.best.insert(p[0].to_string(), (c, t));
                    }
                }
            } else if let Some(rest) = line.strip_prefix("h:") {
                let p: Vec<&str> = rest.splitn(7, '|').collect();
                if p.len() == 7 {
                    let parsed = (|| {
                        Some(HistoryEntry {
                            date_ms: p[0].parse::<i64>().ok()? as f64,
                            mode: Mode::from_code(p[1]),
                            correct: p[2].parse().ok()?,
                            total: p[3].parse().ok()?,
                            duration_s: p[4].parse().ok()?,
                            key: p[5].to_string(),
                            title: p[6].to_string(),
                        })
                    })();
                    if let Some(h) = parsed {
                        saved.history.push(h);
                    }
                }
            }
        }
        if saved.history.len() > MAX_HISTORY {
            let cut = saved.history.len() - MAX_HISTORY;
            saved.history.drain(..cut);
        }
        saved
    }

    pub fn record(&mut self, entry: HistoryEntry) {
        let better = match self.best.get(&entry.key) {
            Some(&(c, t)) => entry.correct * t > c * entry.total,
            None => true,
        };
        if better && entry.key.starts_with('f') {
            self.best.insert(entry.key.clone(), (entry.correct, entry.total));
        }
        self.history.push(entry);
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut s = Saved::default();
        s.wrong.extend([3, 17, 600]);
        s.record(HistoryEntry {
            key: "f2".into(),
            title: "Đề 2 | câu 51–100".into(),
            mode: Mode::Exam,
            correct: 41,
            total: 50,
            date_ms: 1_765_000_000_000.0,
            duration_s: 1234,
        });
        let text = s.serialize();
        let back = Saved::parse(&text);
        assert_eq!(back.wrong, s.wrong);
        assert_eq!(back.best.get("f2"), Some(&(41, 50)));
        assert_eq!(back.history.len(), 1);
        assert_eq!(back.history[0].title, "Đề 2   câu 51–100");
        assert_eq!(back.history[0].mode, Mode::Exam);
    }

    #[test]
    fn garbage_is_ignored() {
        assert_eq!(Saved::parse("rác"), Saved::default());
        let s = Saved::parse("ktct-v1\nwrong:1,x,3\nh:bad\nbest:f1|a|b\n");
        assert_eq!(s.wrong.len(), 2);
        assert!(s.history.is_empty() && s.best.is_empty());
    }

    #[test]
    fn best_keeps_highest() {
        let mut s = Saved::default();
        let mk = |c| HistoryEntry {
            key: "f1".into(),
            title: "Đề 1".into(),
            mode: Mode::Practice,
            correct: c,
            total: 50,
            date_ms: 0.0,
            duration_s: 0,
        };
        s.record(mk(30));
        s.record(mk(45));
        s.record(mk(20));
        assert_eq!(s.best["f1"], (45, 50));
        assert_eq!(s.history.len(), 3);
    }
}
