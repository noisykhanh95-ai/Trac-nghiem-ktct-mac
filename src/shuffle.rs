//! Xáo trộn phương án trả lời.
//!
//! Nhiều câu có phương án dạng "Cả a và c", "Cả a, b, c đều sai"... tham chiếu tới chữ cái
//! của phương án khác. Những phương án này ("phương án tổng hợp") được giữ nguyên vị trí;
//! các phương án nội dung còn lại được xáo trộn vào các vị trí khác, rồi chữ cái trong
//! phương án tổng hợp được đổi theo vị trí mới (và sắp lại theo thứ tự a, b, c).

use crate::rng::Rng;

fn is_letter_token(chars: &[char], i: usize) -> bool {
    let c = chars[i];
    if !('a'..='f').contains(&c) {
        return false;
    }
    let before_ok = i == 0 || !chars[i - 1].is_alphanumeric();
    let after_ok = i + 1 >= chars.len() || !chars[i + 1].is_alphanumeric();
    before_ok && after_ok
}

fn letter_positions(chars: &[char]) -> Vec<usize> {
    (0..chars.len()).filter(|&i| is_letter_token(chars, i)).collect()
}

/// Phương án có tham chiếu tới chữ cái của phương án khác hay không.
pub fn is_meta(option: &str) -> bool {
    let t = option.trim();
    let chars: Vec<char> = t.chars().collect();
    if chars.is_empty() {
        return false;
    }
    if t.contains('+') || t.contains('=') {
        return false; // công thức như "c + v + m"
    }
    let lower = t.to_lowercase();
    if lower.starts_with("cả ") || lower.starts_with("chỉ ") || lower.starts_with("tất cả") {
        return !letter_positions(&chars).is_empty();
    }
    // Dạng "a và b", "a, b, c"
    if is_letter_token(&chars, 0) {
        let rest: String = chars[1..].iter().collect();
        let rest = rest.trim_start();
        return rest.starts_with(',') || rest.starts_with("và");
    }
    false
}

/// Đổi chữ cái trong phương án tổng hợp theo bảng `map` (vị trí cũ -> vị trí mới) và
/// sắp lại theo thứ tự chữ cái.
pub fn remap_letters(option: &str, map: &[usize]) -> String {
    let mut chars: Vec<char> = option.chars().collect();
    let pos = letter_positions(&chars);
    let mut letters: Vec<char> = pos
        .iter()
        .map(|&i| {
            let old = chars[i] as usize - 'a' as usize;
            match map.get(old) {
                Some(&new) => (b'a' + new as u8) as char,
                None => chars[i],
            }
        })
        .collect();
    letters.sort_unstable();
    for (k, &i) in pos.iter().enumerate() {
        chars[i] = letters[k];
    }
    chars.into_iter().collect()
}

/// Xáo trộn phương án. Trả về (phương án theo thứ tự hiển thị, vị trí đáp án đúng).
pub fn shuffle_options(options: &[String], answer: usize, rng: &mut Rng) -> (Vec<String>, usize) {
    let n = options.len();
    let meta: Vec<bool> = options.iter().map(|o| is_meta(o)).collect();
    let content_slots: Vec<usize> = (0..n).filter(|&i| !meta[i]).collect();
    let mut targets = content_slots.clone();
    rng.shuffle(&mut targets);
    // map[vị trí cũ] = vị trí mới
    let mut map: Vec<usize> = (0..n).collect();
    for (k, &old) in content_slots.iter().enumerate() {
        map[old] = targets[k];
    }
    let mut out = vec![String::new(); n];
    for old in 0..n {
        let text = if meta[old] { remap_letters(&options[old], &map) } else { options[old].clone() };
        out[map[old]] = text;
    }
    (out, map[answer])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn detects_meta_options() {
        for m in ["Cả a và c", "Cả a, b, c", "Cả a, b và c đều sai", "Cả a, b đều đúng", "a và b", "Chỉ có a và b", "Cả b và c."] {
            assert!(is_meta(m), "{m}");
        }
        for c in [
            "A. Smith",
            "C.Mác",
            "Giá trị hàng hoá = c + v + m",
            "Cả hai hình thức tái sản xuất đều dựa trên năng suất",
            "Cả FDI và ODA",
            "Bộ phận c",
            "Chỉ có c + v",
            "Tất cả các nước xây dựng CNXH",
            "Lao động cụ thể bảo toàn và chuyển giá trị TLSX (c) sang sản phẩm",
        ] {
            assert!(!is_meta(c), "{c}");
        }
    }

    #[test]
    fn remaps_and_sorts_letters() {
        // a->c, b->a, c->b
        assert_eq!(remap_letters("Cả a và c", &[2, 0, 1, 3]), "Cả b và c");
        assert_eq!(remap_letters("Cả a, b và c đều sai", &[2, 0, 1, 3]), "Cả a, b và c đều sai");
        assert_eq!(remap_letters("Cả a và b", &[1, 2, 0, 3]), "Cả b và c");
    }

    #[test]
    fn shuffle_keeps_answer_and_meta() {
        let opts = s(&["Mang tính khách quan", "Mang tính chủ quan", "Phát huy tác dụng thông qua con người", "Cả a và c"]);
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let (out, ans) = shuffle_options(&opts, 3, &mut rng);
            assert!(out[3].starts_with("Cả"));
            assert_eq!(ans, 3);
            // "Cả x và y" phải trỏ tới đúng hai phương án gốc a và c
            let chars: Vec<char> = out[3].chars().collect();
            let refs: Vec<usize> = letter_positions(&chars).iter().map(|&i| chars[i] as usize - 'a' as usize).collect();
            let mut texts: Vec<&str> = refs.iter().map(|&r| out[r].as_str()).collect();
            texts.sort();
            let mut want = vec!["Mang tính khách quan", "Phát huy tác dụng thông qua con người"];
            want.sort();
            assert_eq!(texts, want, "seed {seed}: {out:?}");
        }
    }

    #[test]
    fn shuffle_moves_content_answer() {
        let opts = s(&["Đúng", "Sai 1", "Sai 2", "Sai 3"]);
        let mut seen = [false; 4];
        for seed in 0..100 {
            let (out, ans) = shuffle_options(&opts, 0, &mut Rng::new(seed));
            assert_eq!(out[ans], "Đúng");
            seen[ans] = true;
            let mut sorted = out.clone();
            sorted.sort();
            let mut orig = opts.clone();
            orig.sort();
            assert_eq!(sorted, orig);
        }
        assert!(seen.iter().all(|&x| x), "đáp án phải xuất hiện ở mọi vị trí");
    }

    #[test]
    fn every_bank_question_shuffles_consistently() {
        let bank = crate::bank::parse_bank(crate::BANK_SRC).unwrap();
        let mut rng = Rng::new(7);
        for q in &bank.questions {
            let (out, ans) = shuffle_options(&q.options, q.answer, &mut rng);
            assert_eq!(out.len(), q.options.len());
            if !is_meta(&q.options[q.answer]) {
                assert_eq!(out[ans], q.options[q.answer], "câu {}", q.num);
            }
            // Mọi phương án tổng hợp phải trỏ tới đúng các phương án nội dung như ban đầu.
            for (old_i, o) in q.options.iter().enumerate() {
                if !is_meta(o) {
                    continue;
                }
                let refs = |opts: &[String], text: &str| -> Vec<String> {
                    let ch: Vec<char> = text.chars().collect();
                    let mut v: Vec<String> = letter_positions(&ch)
                        .iter()
                        .filter_map(|&i| opts.get(ch[i] as usize - 'a' as usize).cloned())
                        .collect();
                    v.sort();
                    v
                };
                let new_text = &out[old_i]; // phương án tổng hợp giữ nguyên vị trí
                assert_eq!(refs(&q.options, o), refs(&out, new_text), "câu {}: {o} -> {new_text}", q.num);
            }
        }
    }
}
