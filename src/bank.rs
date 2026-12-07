//! Đọc ngân hàng câu hỏi từ tệp văn bản `data/questions.txt`.
//!
//! Định dạng:
//! ```text
//! Câu 12. Nội dung câu hỏi
//! a. Phương án A
//! *b. Phương án đúng (dấu * đứng trước)
//! c. Phương án C
//! d. Phương án D
//! ```
//! Dòng bắt đầu bằng `#` là chú thích; các câu cách nhau bởi dòng trống.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Số thứ tự của câu trong bộ đề gốc.
    pub num: u32,
    pub stem: String,
    pub options: Vec<String>,
    /// Chỉ số (0-based) của phương án đúng.
    pub answer: usize,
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

pub fn parse_bank(src: &str) -> Result<Vec<Question>, String> {
    let mut out: Vec<Question> = Vec::new();
    let mut cur: Option<(u32, String, Vec<String>, Vec<usize>)> = None;

    fn finish(
        out: &mut Vec<Question>,
        cur: Option<(u32, String, Vec<String>, Vec<usize>)>,
    ) -> Result<(), String> {
        if let Some((num, stem, options, correct)) = cur {
            if options.len() < 2 {
                return Err(format!("Câu {num}: cần ít nhất 2 phương án"));
            }
            if correct.len() != 1 {
                return Err(format!(
                    "Câu {num}: cần đúng 1 đáp án được đánh dấu *, đang có {}",
                    correct.len()
                ));
            }
            out.push(Question { num, stem, options, answer: correct[0] });
        }
        Ok(())
    }

    for (lineno, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((num, stem)) = parse_header(line) {
            finish(&mut out, cur.take())?;
            cur = Some((num, stem, Vec::new(), Vec::new()));
            continue;
        }
        let Some(q) = cur.as_mut() else {
            return Err(format!("Dòng {}: phương án nằm ngoài câu hỏi", lineno + 1));
        };
        match parse_option(line) {
            Some((correct, letter, text)) => {
                let expected = (b'a' + q.2.len() as u8) as char;
                if letter != expected {
                    return Err(format!(
                        "Câu {}: phương án '{letter}' sai thứ tự (mong đợi '{expected}')",
                        q.0
                    ));
                }
                if correct {
                    q.3.push(q.2.len());
                }
                q.2.push(text);
            }
            None => {
                return Err(format!("Dòng {}: không đọc được \"{line}\"", lineno + 1));
            }
        }
    }
    finish(&mut out, cur)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_small_bank() {
        let src = "# chú thích\nCâu 1. Hỏi?\na. Một\n*b. Hai\nc. Ba\n\nCâu 2. Hỏi 2\n*a. X\nb. Y\n";
        let b = parse_bank(src).unwrap();
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].answer, 1);
        assert_eq!(b[0].options, vec!["Một", "Hai", "Ba"]);
        assert_eq!(b[1].num, 2);
    }

    #[test]
    fn rejects_missing_answer() {
        assert!(parse_bank("Câu 1. Hỏi\na. x\nb. y\n").is_err());
        assert!(parse_bank("Câu 1. Hỏi\n*a. x\n*b. y\n").is_err());
    }

    #[test]
    fn real_bank_is_valid() {
        let b = parse_bank(crate::BANK_SRC).expect("ngân hàng hợp lệ");
        assert!(b.len() >= 689);
        for (i, q) in b.iter().enumerate() {
            assert_eq!(q.num as usize, i + 1, "đánh số liên tục");
            assert!(!q.stem.is_empty());
            assert!((2..=6).contains(&q.options.len()), "câu {}", q.num);
            assert!(q.answer < q.options.len());
        }
    }
}
