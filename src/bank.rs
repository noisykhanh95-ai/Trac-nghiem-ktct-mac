//! Đọc ngân hàng câu hỏi từ tệp văn bản `data/questions.txt`.
//!
//! Định dạng:
//! ```text
//! @chuong 3 Giá trị thặng dư trong nền kinh tế thị trường
//! @nguon goc            (hoặc: @nguon bo-sung)
//! Câu 12. Nội dung câu hỏi
//! a. Phương án a
//! *b. Phương án đúng (dấu * đứng trước)
//! c. Phương án c
//! d. Cả a và c
//! ```
//! Dòng bắt đầu bằng `#` là chú thích; các câu cách nhau bởi dòng trống.

pub const CHAPTERS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Số thứ tự của câu trong ngân hàng.
    pub num: u32,
    /// Chương (1..=6) theo giáo trình.
    pub chapter: u8,
    /// `true` nếu là câu soạn bổ sung từ tài liệu tóm tắt.
    pub added: bool,
    pub stem: String,
    pub options: Vec<String>,
    /// Chỉ số (0-based) của phương án đúng.
    pub answer: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Bank {
    pub questions: Vec<Question>,
    /// Tên các chương, chỉ số 0 = chương 1.
    pub chapter_titles: Vec<String>,
}

impl Bank {
    pub fn len(&self) -> usize {
        self.questions.len()
    }
    pub fn is_empty(&self) -> bool {
        self.questions.is_empty()
    }
    /// Chỉ số các câu thuộc chương `ch` (1-based).
    pub fn chapter_ids(&self, ch: u8) -> Vec<usize> {
        self.questions
            .iter()
            .enumerate()
            .filter(|(_, q)| q.chapter == ch)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn chapter_title(&self, ch: u8) -> &str {
        self.chapter_titles.get(ch as usize - 1).map(|s| s.as_str()).unwrap_or("")
    }
}

fn parse_header(line: &str) -> Option<(u32, String)> {
    let rest = line.strip_prefix("Câu ")?;
    let dot = rest.find('.')?;
    let num: u32 = rest[..dot].trim().parse().ok()?;
    Some((num, rest[dot + 1..].trim().to_string()))
}

fn parse_option(line: &str) -> Option<(bool, char, String)> {
    let (correct, rest) = match line.strip_prefix('*') {
        Some(r) => (true, r),
        None => (false, line),
    };
    let mut chars = rest.chars();
    let letter = chars.next()?;
    if !letter.is_ascii_lowercase() {
        return None;
    }
    let after = chars.as_str().strip_prefix('.')?;
    Some((correct, letter, after.trim().to_string()))
}

struct Pending {
    num: u32,
    stem: String,
    options: Vec<String>,
    correct: Vec<usize>,
}

fn finish(bank: &mut Bank, cur: Option<Pending>, chapter: u8, added: bool) -> Result<(), String> {
    if let Some(p) = cur {
        if chapter == 0 {
            return Err(format!("Câu {}: chưa khai báo @chuong", p.num));
        }
        if p.options.len() < 2 {
            return Err(format!("Câu {}: cần ít nhất 2 phương án", p.num));
        }
        if p.correct.len() != 1 {
            return Err(format!("Câu {}: cần đúng 1 đáp án đánh dấu *, đang có {}", p.num, p.correct.len()));
        }
        bank.questions.push(Question {
            num: p.num,
            chapter,
            added,
            stem: p.stem,
            options: p.options,
            answer: p.correct[0],
        });
    }
    Ok(())
}

pub fn parse_bank(src: &str) -> Result<Bank, String> {
    let mut bank = Bank { questions: Vec::new(), chapter_titles: vec![String::new(); CHAPTERS] };
    let mut chapter: u8 = 0;
    let mut added = false;
    let mut cur: Option<Pending> = None;

    for (lineno, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("@chuong ") {
            finish(&mut bank, cur.take(), chapter, added)?;
            let (n, title) = rest.split_once(' ').unwrap_or((rest, ""));
            let n: usize = n.parse().map_err(|_| format!("Dòng {}: số chương không hợp lệ", lineno + 1))?;
            if n == 0 || n > CHAPTERS {
                return Err(format!("Dòng {}: chương phải từ 1 đến {CHAPTERS}", lineno + 1));
            }
            chapter = n as u8;
            bank.chapter_titles[n - 1] = title.trim().to_string();
            continue;
        }
        if let Some(rest) = line.strip_prefix("@nguon ") {
            finish(&mut bank, cur.take(), chapter, added)?;
            added = rest.trim() == "bo-sung";
            continue;
        }
        if let Some((num, stem)) = parse_header(line) {
            finish(&mut bank, cur.take(), chapter, added)?;
            cur = Some(Pending { num, stem, options: Vec::new(), correct: Vec::new() });
            continue;
        }
        let Some(p) = cur.as_mut() else {
            return Err(format!("Dòng {}: phương án nằm ngoài câu hỏi", lineno + 1));
        };
        match parse_option(line) {
            Some((correct, letter, text)) => {
                let expected = (b'a' + p.options.len() as u8) as char;
                if letter != expected {
                    return Err(format!("Câu {}: phương án '{letter}' sai thứ tự (mong đợi '{expected}')", p.num));
                }
                if correct {
                    p.correct.push(p.options.len());
                }
                p.options.push(text);
            }
            None => return Err(format!("Dòng {}: không đọc được \"{line}\"", lineno + 1)),
        }
    }
    finish(&mut bank, cur, chapter, added)?;
    Ok(bank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_small_bank() {
        let src = "# chú thích\n@chuong 2 Hàng hóa\n@nguon goc\nCâu 1. Hỏi?\na. Một\n*b. Hai\nc. Ba\n\n\
                   @nguon bo-sung\nCâu 2. Hỏi 2\n*a. X\nb. Y\n";
        let b = parse_bank(src).unwrap();
        assert_eq!(b.len(), 2);
        assert_eq!(b.questions[0].answer, 1);
        assert_eq!(b.questions[0].chapter, 2);
        assert!(!b.questions[0].added && b.questions[1].added);
        assert_eq!(b.chapter_title(2), "Hàng hóa");
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse_bank("@chuong 1 X\nCâu 1. Hỏi\na. x\nb. y\n").is_err());
        assert!(parse_bank("@chuong 1 X\nCâu 1. Hỏi\n*a. x\n*b. y\n").is_err());
        assert!(parse_bank("Câu 1. Hỏi\n*a. x\nb. y\n").is_err());
        assert!(parse_bank("@chuong 9 X\n").is_err());
    }

    #[test]
    fn real_bank_is_valid() {
        let b = parse_bank(crate::BANK_SRC).expect("ngân hàng hợp lệ");
        assert!(b.len() >= 999);
        for (i, q) in b.questions.iter().enumerate() {
            assert_eq!(q.num as usize, i + 1, "đánh số liên tục");
            assert!(!q.stem.is_empty());
            assert!((2..=6).contains(&q.options.len()), "câu {}", q.num);
            assert!(q.answer < q.options.len());
        }
        for ch in 1..=CHAPTERS as u8 {
            assert!(b.chapter_ids(ch).len() >= 100, "chương {ch} cần đủ câu cho đề 50 câu");
            assert!(!b.chapter_title(ch).is_empty());
        }
        assert!(b.questions.iter().filter(|q| q.added).count() >= 310);
    }
}
