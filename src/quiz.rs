//! Trạng thái ứng dụng và xử lý thao tác của người dùng.

use crate::bank::Question;
use crate::rng::Rng;
use crate::storage::{HistoryEntry, Mode, Saved};

pub const TEST_SIZE: usize = 50;
pub const EXAM_MINUTES: u64 = 60;

/// Kết quả của một thao tác, để lớp JS biết cần làm gì.
pub const NO_CHANGE: u32 = 0;
pub const RENDER: u32 = 1;
pub const RENDER_TOP: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestKind {
    Fixed(usize),
    Random,
    Wrong,
}

impl TestKind {
    pub fn key(&self) -> String {
        match self {
            TestKind::Fixed(k) => format!("f{}", k + 1),
            TestKind::Random => "r".into(),
            TestKind::Wrong => "w".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Quiz,
    Result,
    Review,
}

#[derive(Debug, Clone)]
pub struct Attempt {
    pub kind: TestKind,
    pub title: String,
    pub mode: Mode,
    /// Chỉ số câu trong ngân hàng.
    pub ids: Vec<usize>,
    pub answers: Vec<Option<usize>>,
    pub current: usize,
    pub started_ms: f64,
    pub deadline_ms: Option<f64>,
    pub finished_ms: Option<f64>,
    pub confirm_submit: bool,
    pub review_only_wrong: bool,
    pub timed_out: bool,
}

impl Attempt {
    pub fn len(&self) -> usize {
        self.ids.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
    pub fn finished(&self) -> bool {
        self.finished_ms.is_some()
    }
    pub fn answered(&self) -> usize {
        self.answers.iter().filter(|a| a.is_some()).count()
    }
    pub fn is_correct(&self, i: usize, bank: &[Question]) -> Option<bool> {
        self.answers[i].map(|a| a == bank[self.ids[i]].answer)
    }
    pub fn correct(&self, bank: &[Question]) -> usize {
        (0..self.len()).filter(|&i| self.is_correct(i, bank) == Some(true)).count()
    }
    pub fn wrong(&self, bank: &[Question]) -> usize {
        (0..self.len()).filter(|&i| self.is_correct(i, bank) == Some(false)).count()
    }
    pub fn elapsed_s(&self, now: f64) -> u64 {
        let end = self.finished_ms.unwrap_or(now);
        ((end - self.started_ms).max(0.0) / 1000.0) as u64
    }
    pub fn remaining_s(&self, now: f64) -> Option<u64> {
        self.deadline_ms.map(|d| ((d - now).max(0.0) / 1000.0).ceil() as u64)
    }
}

pub struct App {
    pub bank: Vec<Question>,
    pub screen: Screen,
    pub mode: Mode,
    pub attempt: Option<Attempt>,
    pub saved: Saved,
    pub now_ms: f64,
    /// Lệch múi giờ so với UTC, tính bằng phút (Việt Nam: +420).
    pub tz_offset_min: i64,
    pub confirm_clear: bool,
    saved_dirty: bool,
}

/// Khoảng câu (chỉ số trong ngân hàng) của đề cố định thứ `k` (0-based).
pub fn fixed_range(k: usize, n: usize) -> (usize, usize) {
    let start = (k * TEST_SIZE).min(n.saturating_sub(TEST_SIZE));
    (start, (start + TEST_SIZE).min(n))
}

pub fn fixed_count(n: usize) -> usize {
    n.div_ceil(TEST_SIZE)
}

impl App {
    pub fn new(bank: Vec<Question>, saved: Saved, now_ms: f64, tz_offset_min: i64) -> App {
        App {
            bank,
            screen: Screen::Home,
            mode: Mode::Practice,
            attempt: None,
            saved,
            now_ms,
            tz_offset_min,
            confirm_clear: false,
            saved_dirty: false,
        }
    }

    pub fn take_saved_dirty(&mut self) -> bool {
        std::mem::replace(&mut self.saved_dirty, false)
    }

    /// Bài đang làm dở (chưa nộp).
    pub fn in_progress(&self) -> Option<&Attempt> {
        self.attempt.as_ref().filter(|a| !a.finished())
    }

    fn wrong_ids(&self) -> Vec<usize> {
        self.bank
            .iter()
            .enumerate()
            .filter(|(_, q)| self.saved.wrong.contains(&q.num))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn wrong_count(&self) -> usize {
        self.wrong_ids().len()
    }

    fn start(&mut self, kind: TestKind, seed: u64) -> u32 {
        let n = self.bank.len();
        let (ids, title) = match &kind {
            TestKind::Fixed(k) => {
                if *k >= fixed_count(n) {
                    return NO_CHANGE;
                }
                let (a, b) = fixed_range(*k, n);
                let ids: Vec<usize> = (a..b).collect();
                let title = format!(
                    "Đề {} · Câu {}–{}",
                    k + 1,
                    self.bank[a].num,
                    self.bank[b - 1].num
                );
                (ids, title)
            }
            TestKind::Random => {
                let all: Vec<usize> = (0..n).collect();
                (Rng::new(seed).sample(&all, TEST_SIZE), "Đề ngẫu nhiên".to_string())
            }
            TestKind::Wrong => {
                let w = self.wrong_ids();
                if w.is_empty() {
                    return NO_CHANGE;
                }
                let ids = Rng::new(seed).sample(&w, TEST_SIZE);
                let title = "Ôn lại câu làm sai".to_string();
                (ids, title)
            }
        };
        self.begin(kind, title, ids);
        RENDER_TOP
    }

    fn begin(&mut self, kind: TestKind, title: String, ids: Vec<usize>) {
        let deadline = match self.mode {
            Mode::Exam => Some(self.now_ms + (EXAM_MINUTES * 60_000) as f64),
            Mode::Practice => None,
        };
        self.attempt = Some(Attempt {
            kind,
            title,
            mode: self.mode,
            answers: vec![None; ids.len()],
            ids,
            current: 0,
            started_ms: self.now_ms,
            deadline_ms: deadline,
            finished_ms: None,
            confirm_submit: false,
            review_only_wrong: false,
            timed_out: false,
        });
        self.screen = Screen::Quiz;
    }

    fn finalize(&mut self) {
        let now = self.now_ms;
        let Some(a) = self.attempt.as_mut() else { return };
        if a.finished() {
            return;
        }
        a.finished_ms = Some(now);
        a.confirm_submit = false;
        for (i, &id) in a.ids.iter().enumerate() {
            let q = &self.bank[id];
            match a.answers[i] {
                Some(x) if x == q.answer => {
                    self.saved.wrong.remove(&q.num);
                }
                Some(_) => {
                    self.saved.wrong.insert(q.num);
                }
                None => {}
            }
        }
        let entry = HistoryEntry {
            key: a.kind.key(),
            title: a.title.clone(),
            mode: a.mode,
            correct: a.correct(&self.bank),
            total: a.len(),
            date_ms: now,
            duration_s: a.elapsed_s(now),
        };
        self.saved.record(entry);
        self.saved_dirty = true;
        self.screen = Screen::Result;
    }

    fn active_mut(&mut self) -> Option<&mut Attempt> {
        if self.screen != Screen::Quiz {
            return None;
        }
        self.attempt.as_mut().filter(|a| !a.finished())
    }

    fn answer(&mut self, opt: usize) -> u32 {
        let bank_len_opts = |a: &Attempt, bank: &[Question]| bank[a.ids[a.current]].options.len();
        let n_opts = match self.attempt.as_ref() {
            Some(a) => bank_len_opts(a, &self.bank),
            None => return NO_CHANGE,
        };
        let Some(a) = self.active_mut() else { return NO_CHANGE };
        if opt >= n_opts || a.confirm_submit {
            return NO_CHANGE;
        }
        let cur = a.current;
        if a.mode == Mode::Practice && a.answers[cur].is_some() {
            return NO_CHANGE; // luyện tập: đã chọn thì khóa để xem đáp án
        }
        a.answers[cur] = Some(opt);
        RENDER
    }

    fn goto(&mut self, i: usize) -> u32 {
        let Some(a) = self.active_mut() else { return NO_CHANGE };
        if i >= a.len() || i == a.current || a.confirm_submit {
            return NO_CHANGE;
        }
        a.current = i;
        RENDER_TOP
    }

    fn step(&mut self, forward: bool) -> u32 {
        let Some(a) = self.attempt.as_ref() else { return NO_CHANGE };
        let cur = a.current;
        let target = if forward {
            if cur + 1 >= a.len() { return NO_CHANGE }
            cur + 1
        } else {
            if cur == 0 { return NO_CHANGE }
            cur - 1
        };
        self.goto(target)
    }

    fn submit(&mut self) -> u32 {
        let Some(a) = self.active_mut() else { return NO_CHANGE };
        if a.answered() < a.len() {
            a.confirm_submit = true;
            return RENDER;
        }
        self.finalize();
        RENDER_TOP
    }

    fn handle_key(&mut self, key: &str) -> u32 {
        if self.screen != Screen::Quiz {
            return NO_CHANGE;
        }
        let confirming = self.attempt.as_ref().map(|a| a.confirm_submit).unwrap_or(false);
        if confirming {
            return if key == "Escape" { self.dispatch_inner("cancel_submit", "") } else { NO_CHANGE };
        }
        match key {
            "ArrowRight" | "Enter" => self.step(true),
            "ArrowLeft" => self.step(false),
            k if k.chars().count() == 1 => {
                let c = k.chars().next().unwrap().to_ascii_lowercase();
                let idx = match c {
                    '1'..='9' => Some(c as usize - '1' as usize),
                    'a'..='f' => Some(c as usize - 'a' as usize),
                    _ => None,
                };
                idx.map(|i| self.answer(i)).unwrap_or(NO_CHANGE)
            }
            _ => NO_CHANGE,
        }
    }

    /// Kiểm tra đồng hồ: 0 = không có bài đang làm, 1 = cập nhật đồng hồ, 2 = hết giờ (đã nộp bài).
    pub fn tick(&mut self, now: f64) -> u32 {
        self.now_ms = now;
        if self.screen != Screen::Quiz {
            return 0;
        }
        let Some(a) = self.attempt.as_mut().filter(|a| !a.finished()) else { return 0 };
        if let Some(d) = a.deadline_ms {
            if now >= d {
                a.timed_out = true;
                self.finalize();
                return 2;
            }
        }
        1
    }

    pub fn timer_text(&self) -> String {
        let Some(a) = self.attempt.as_ref() else { return String::new() };
        let secs = match a.remaining_s(self.now_ms) {
            Some(r) if !a.finished() => r,
            _ => a.elapsed_s(self.now_ms),
        };
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    /// Thao tác dạng "lệnh:tham_số". `seed` dùng cho đề ngẫu nhiên.
    pub fn dispatch(&mut self, action: &str, now: f64) -> u32 {
        self.now_ms = now;
        let (verb, arg) = action.split_once(':').unwrap_or((action, ""));
        if verb == "key" {
            return self.handle_key(arg);
        }
        self.dispatch_inner(verb, arg)
    }

    fn dispatch_inner(&mut self, verb: &str, arg: &str) -> u32 {
        let seed = (self.now_ms as u64) ^ ((self.saved.history.len() as u64) << 48);
        match verb {
            "mode" => {
                let m = Mode::from_code(arg);
                if self.screen != Screen::Home || m == self.mode {
                    return NO_CHANGE;
                }
                self.mode = m;
                RENDER
            }
            "start" => {
                self.confirm_clear = false;
                match arg {
                    "random" => self.start(TestKind::Random, seed),
                    "wrong" => self.start(TestKind::Wrong, seed),
                    n => match n.parse::<usize>() {
                        Ok(k) if k >= 1 => self.start(TestKind::Fixed(k - 1), seed),
                        _ => NO_CHANGE,
                    },
                }
            }
            "resume" => {
                if self.in_progress().is_some() {
                    self.screen = Screen::Quiz;
                    RENDER_TOP
                } else {
                    NO_CHANGE
                }
            }
            "answer" => arg.parse().map(|i| self.answer(i)).unwrap_or(NO_CHANGE),
            "goto" => arg.parse().map(|i| self.goto(i)).unwrap_or(NO_CHANGE),
            "next" => self.step(true),
            "prev" => self.step(false),
            "submit" => self.submit(),
            "confirm_submit" => match self.active_mut() {
                Some(_) => {
                    self.finalize();
                    RENDER_TOP
                }
                None => NO_CHANGE,
            },
            "cancel_submit" => match self.active_mut() {
                Some(a) if a.confirm_submit => {
                    a.confirm_submit = false;
                    RENDER
                }
                _ => NO_CHANGE,
            },
            "review" => match self.attempt.as_mut().filter(|a| a.finished()) {
                Some(a) => {
                    a.review_only_wrong = arg == "wrong";
                    self.screen = Screen::Review;
                    RENDER_TOP
                }
                None => NO_CHANGE,
            },
            "result" => {
                if self.attempt.as_ref().map(|a| a.finished()).unwrap_or(false) {
                    self.screen = Screen::Result;
                    RENDER_TOP
                } else {
                    NO_CHANGE
                }
            }
            "retry" => {
                let Some(a) = self.attempt.as_ref().filter(|a| a.finished()) else {
                    return NO_CHANGE;
                };
                let (kind, title, ids, mode) = (a.kind.clone(), a.title.clone(), a.ids.clone(), a.mode);
                self.mode = mode;
                self.begin(kind, title, ids);
                RENDER_TOP
            }
            "home" => {
                self.screen = Screen::Home;
                if let Some(a) = self.attempt.as_mut() {
                    a.confirm_submit = false;
                }
                RENDER_TOP
            }
            "clear_history" => {
                self.confirm_clear = true;
                RENDER
            }
            "cancel_clear" => {
                self.confirm_clear = false;
                RENDER
            }
            "confirm_clear" => {
                self.saved = Saved::default();
                self.confirm_clear = false;
                self.saved_dirty = true;
                RENDER
            }
            _ => NO_CHANGE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::parse_bank;

    fn app() -> App {
        App::new(parse_bank(crate::BANK_SRC).unwrap(), Saved::default(), 1_000_000.0, 420)
    }

    #[test]
    fn fixed_tests_have_50_questions_and_cover_bank() {
        let n = 689;
        assert_eq!(fixed_count(n), 14);
        let mut seen = vec![false; n];
        for k in 0..fixed_count(n) {
            let (a, b) = fixed_range(k, n);
            assert_eq!(b - a, 50, "đề {}", k + 1);
            for s in seen.iter_mut().take(b).skip(a) {
                *s = true;
            }
        }
        assert!(seen.iter().all(|&s| s));
    }

    #[test]
    fn practice_flow_records_result_and_wrong_set() {
        let mut a = app();
        assert_eq!(a.dispatch("start:1", 1000.0), RENDER_TOP);
        assert_eq!(a.screen, Screen::Quiz);
        let correct0 = a.bank[0].answer;
        a.dispatch(&format!("answer:{correct0}"), 1001.0);
        // luyện tập: không đổi được đáp án đã chọn
        assert_eq!(a.dispatch("answer:0", 1002.0), NO_CHANGE);
        assert_eq!(a.dispatch("answer:1", 1002.0), NO_CHANGE);
        assert_eq!(a.attempt.as_ref().unwrap().answers[0], Some(correct0));
        a.dispatch("next", 1003.0);
        let wrong1 = (a.bank[1].answer + 1) % a.bank[1].options.len();
        a.dispatch(&format!("answer:{wrong1}"), 1004.0);
        // nộp khi còn câu bỏ trống -> hỏi xác nhận
        assert_eq!(a.dispatch("submit", 1005.0), RENDER);
        assert!(a.attempt.as_ref().unwrap().confirm_submit);
        a.dispatch("confirm_submit", 61_000.0);
        assert_eq!(a.screen, Screen::Result);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!(at.correct(&a.bank), 1);
        assert_eq!(at.wrong(&a.bank), 1);
        assert!(a.saved.wrong.contains(&2));
        assert!(!a.saved.wrong.contains(&1));
        assert_eq!(a.saved.history.len(), 1);
        assert_eq!(a.saved.best["f1"], (1, 50));
        assert!(a.take_saved_dirty());
        // ôn câu sai
        a.dispatch("home", 62_000.0);
        assert_eq!(a.wrong_count(), 1);
        a.dispatch("start:wrong", 63_000.0);
        assert_eq!(a.attempt.as_ref().unwrap().ids, vec![1]);
        let right = a.bank[1].answer;
        a.dispatch(&format!("answer:{right}"), 63_500.0);
        a.dispatch("submit", 64_000.0);
        assert_eq!(a.screen, Screen::Result);
        assert_eq!(a.wrong_count(), 0);
    }

    #[test]
    fn exam_allows_changing_answers_and_times_out() {
        let mut a = app();
        a.dispatch("mode:e", 0.0);
        a.dispatch("start:random", 5_000.0);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!(at.len(), 50);
        let mut ids = at.ids.clone();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 50);
        assert_eq!(a.dispatch("answer:0", 6_000.0), RENDER);
        assert_eq!(a.dispatch("answer:1", 6_100.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[0], Some(1));
        assert_eq!(a.tick(10_000.0), 1);
        assert_eq!(a.timer_text(), "59:55");
        let deadline = 5_000.0 + 3_600_000.0;
        assert_eq!(a.tick(deadline), 2);
        assert_eq!(a.screen, Screen::Result);
        assert!(a.attempt.as_ref().unwrap().timed_out);
        assert_eq!(a.tick(deadline + 1000.0), 0);
    }

    #[test]
    fn keyboard_shortcuts() {
        let mut a = app();
        a.dispatch("start:2", 0.0);
        assert_eq!(a.dispatch("key:b", 1.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[0], Some(1));
        assert_eq!(a.dispatch("key:ArrowRight", 2.0), RENDER_TOP);
        assert_eq!(a.dispatch("key:3", 3.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[1], Some(2));
        assert_eq!(a.dispatch("key:ArrowLeft", 4.0), RENDER_TOP);
        assert_eq!(a.dispatch("key:ArrowLeft", 5.0), NO_CHANGE);
        assert_eq!(a.dispatch("key:z", 6.0), NO_CHANGE);
        assert_eq!(a.dispatch("key:Shift", 6.0), NO_CHANGE);
    }

    #[test]
    fn retry_and_resume() {
        let mut a = app();
        a.dispatch("start:14", 0.0);
        assert_eq!(a.attempt.as_ref().unwrap().title, "Đề 14 · Câu 640–689");
        a.dispatch("home", 1.0);
        assert_eq!(a.dispatch("resume", 2.0), RENDER_TOP);
        a.dispatch("confirm_submit", 3.0);
        assert_eq!(a.dispatch("retry", 4.0), RENDER_TOP);
        assert_eq!(a.attempt.as_ref().unwrap().answered(), 0);
        assert_eq!(a.dispatch("start:15", 5.0), NO_CHANGE);
        // chưa có câu sai nào -> không mở được đề ôn câu sai
        assert_eq!(a.dispatch("start:wrong", 5.0), NO_CHANGE);
    }
}
