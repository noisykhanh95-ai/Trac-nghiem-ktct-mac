//! Trạng thái ứng dụng: tạo đề (theo chương, đề tự luyện nhiều chương, đề giữa kỳ),
//! xáo trộn câu hỏi và phương án, làm bài, chấm điểm, hẹn giờ.

use crate::bank::{Bank, CHAPTERS, SET88_PART1};
use crate::rng::Rng;
use crate::shuffle::shuffle_options;
use crate::storage::{HistoryEntry, Mode, Saved};

/// Số câu của đề tự luyện, luyện theo chương và kiểm tra giữa kỳ.
pub const TEST_SIZE: usize = 20;
/// Thời gian thi thử cho đề 20 câu (1 phút/câu).
pub const EXAM_MINUTES: u64 = 20;
/// Số câu tối đa mỗi lượt ôn câu làm sai.
pub const WRONG_SIZE: usize = 50;
/// Đề nhanh ôn giữa kỳ: 10 câu, 10 phút.
pub const QUICK_SIZE: usize = 10;
pub const QUICK_MINUTES: u64 = 10;

/// Đề tự luyện: mỗi đề gồm ít nhất 2 chương.
pub const PRACTICE_SETS: [&[u8]; 7] = [&[1, 2], &[2, 3], &[3, 4], &[4, 5], &[5, 6], &[4, 5, 6], &[1, 2, 3, 4, 5, 6]];
/// Đề kiểm tra giữa kỳ: chương 1–3.
pub const MIDTERM: &[u8] = &[1, 2, 3];

/// Kết quả của một thao tác, để lớp JS biết cần làm gì.
pub const NO_CHANGE: u32 = 0;
pub const RENDER: u32 = 1;
pub const RENDER_TOP: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestKind {
    /// Chỉ số trong `PRACTICE_SETS`.
    Practice(usize),
    /// Chương 1..=6.
    Chapter(u8),
    Midterm,
    Wrong,
    /// Bộ 88 câu: 0 = toàn bộ, 1 = phần Ch.1 (20 câu), 2 = phần Ch.2–3 (68 câu).
    Set88(u8),
    /// Đề nhanh 10 câu / 10 phút: 0 = trộn Ch.1–3 (ngân hàng + bộ 88 câu), 1 = chỉ từ bộ 88 câu.
    Quick(u8),
    /// Đề thi cuối kỳ (35 câu trắc nghiệm): 0 = thi thật 40 phút, 1 = luyện tập (xem đáp án ngay).
    Final(u8),
    /// Đề cuối kỳ ngẫu nhiên: 35 câu bốc từ ngân hàng 999 câu theo ma trận; 0 = thi thật, 1 = luyện tập.
    FinalRandom(u8),
}

impl TestKind {
    pub fn key(&self) -> String {
        match self {
            TestKind::Practice(k) => format!("t{}", k + 1),
            TestKind::Chapter(c) => format!("c{c}"),
            TestKind::Midterm => "gk".into(),
            TestKind::Wrong => "w".into(),
            TestKind::Set88(0) => "b88".into(),
            TestKind::Set88(p) => format!("b88-{p}"),
            TestKind::Quick(0) => "q".into(),
            TestKind::Quick(_) => "q88".into(),
            TestKind::Final(0) => "ck".into(),
            TestKind::Final(_) => "ck-lt".into(),
            TestKind::FinalRandom(0) => "ckr".into(),
            TestKind::FinalRandom(_) => "ckr-lt".into(),
        }
    }
    pub fn chapters(&self) -> Vec<u8> {
        match self {
            TestKind::Practice(k) => PRACTICE_SETS[*k].to_vec(),
            TestKind::Chapter(c) => vec![*c],
            TestKind::Midterm | TestKind::Quick(_) => MIDTERM.to_vec(),
            TestKind::Set88(1) => vec![1],
            TestKind::Set88(_) => vec![1, 2, 3],
            TestKind::Wrong | TestKind::Final(_) | TestKind::FinalRandom(_) => (1..=CHAPTERS as u8).collect(),
        }
    }
}

/// Mô tả nhóm chương, ví dụ "Ch.1 + Ch.2", "Ch.1–3", "Tổng hợp Ch.1–6".
pub fn chapters_label(chs: &[u8]) -> String {
    if chs.len() == CHAPTERS {
        return format!("Tổng hợp Ch.1–{CHAPTERS}");
    }
    let contiguous = chs.windows(2).all(|w| w[1] == w[0] + 1);
    if chs.len() >= 3 && contiguous {
        return format!("Ch.{}–{}", chs[0], chs[chs.len() - 1]);
    }
    chs.iter().map(|c| format!("Ch.{c}")).collect::<Vec<_>>().join(" + ")
}

pub fn practice_title(k: usize) -> String {
    format!("Đề tự luyện {} · {}", k + 1, chapters_label(PRACTICE_SETS[k]))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Quiz,
    Result,
    Review,
}

/// Một câu trong đề, với phương án đã xáo trộn.
#[derive(Debug, Clone)]
pub struct Item {
    /// Chỉ số câu trong ngân hàng.
    pub qid: usize,
    pub options: Vec<String>,
    /// Vị trí (theo thứ tự hiển thị) của đáp án đúng.
    pub answer: usize,
}

#[derive(Debug, Clone)]
pub struct Attempt {
    pub kind: TestKind,
    pub title: String,
    pub mode: Mode,
    pub items: Vec<Item>,
    /// Phương án người làm chọn (theo thứ tự hiển thị).
    pub answers: Vec<Option<usize>>,
    pub current: usize,
    pub started_ms: f64,
    pub deadline_ms: Option<f64>,
    pub finished_ms: Option<f64>,
    pub confirm_submit: bool,
    pub review_only_wrong: bool,
    pub timed_out: bool,
    /// Câu tự luận kèm theo (chỉ số trong `final_exam::ESSAYS`), với đề cuối kỳ.
    pub essay: Option<usize>,
}

impl Attempt {
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn finished(&self) -> bool {
        self.finished_ms.is_some()
    }
    pub fn answered(&self) -> usize {
        self.answers.iter().filter(|a| a.is_some()).count()
    }
    pub fn is_correct(&self, i: usize) -> Option<bool> {
        self.answers[i].map(|a| a == self.items[i].answer)
    }
    pub fn correct(&self) -> usize {
        (0..self.len()).filter(|&i| self.is_correct(i) == Some(true)).count()
    }
    pub fn wrong(&self) -> usize {
        (0..self.len()).filter(|&i| self.is_correct(i) == Some(false)).count()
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
    pub bank: Bank,
    pub screen: Screen,
    pub mode: Mode,
    pub attempt: Option<Attempt>,
    pub saved: Saved,
    pub now_ms: f64,
    /// Lệch múi giờ so với UTC, tính bằng phút (Việt Nam: +420).
    pub tz_offset_min: i64,
    pub confirm_clear: bool,
    saved_dirty: bool,
    starts: u64,
}

/// Chia đều `total` câu cho `k` chương (phần dư dồn cho các chương đầu).
pub fn split_even(total: usize, k: usize) -> Vec<usize> {
    (0..k).map(|i| total / k + usize::from(i < total % k)).collect()
}

impl App {
    pub fn new(bank: Bank, saved: Saved, now_ms: f64, tz_offset_min: i64) -> App {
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
            starts: 0,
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
            .questions
            .iter()
            .enumerate()
            .filter(|(_, q)| self.saved.wrong.contains(&q.num))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn wrong_count(&self) -> usize {
        self.wrong_ids().len()
    }

    fn next_rng(&mut self) -> Rng {
        self.starts += 1;
        let seed = (self.now_ms as u64)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.starts.wrapping_mul(1442695040888963407))
            ^ ((self.saved.history.len() as u64) << 40);
        Rng::new(seed)
    }

    /// Chọn câu hỏi cho một nhóm chương: chia đều số câu cho từng chương, rồi trộn lẫn.
    pub fn pick_questions(&self, chapters: &[u8], rng: &mut Rng) -> Vec<usize> {
        let mut ids = Vec::with_capacity(TEST_SIZE);
        for (ch, n) in chapters.iter().zip(split_even(TEST_SIZE, chapters.len())) {
            ids.extend(rng.sample(&self.bank.chapter_ids(*ch), n));
        }
        rng.shuffle(&mut ids);
        ids
    }

    fn make_items(&self, qids: &[usize], rng: &mut Rng) -> Vec<Item> {
        qids.iter()
            .map(|&qid| {
                let q = &self.bank.questions[qid];
                let (options, answer) = shuffle_options(&q.options, q.answer, rng);
                Item { qid, options, answer }
            })
            .collect()
    }

    /// Câu của bộ 88 câu theo phần (0 = toàn bộ).
    pub fn set88_part(&self, part: u8) -> Vec<usize> {
        let all = self.bank.set88_ids();
        match part {
            1 => all[..SET88_PART1.min(all.len())].to_vec(),
            2 => all[SET88_PART1.min(all.len())..].to_vec(),
            _ => all,
        }
    }

    /// Đề nhanh: 10 câu chia đều cho Ch.1–3 (lấy cả ngân hàng chính lẫn bộ 88 câu), hoặc 10 câu từ bộ 88 câu.
    pub fn pick_quick(&self, src: u8, rng: &mut Rng) -> Vec<usize> {
        let mut ids = Vec::with_capacity(QUICK_SIZE);
        if src == 1 {
            ids = rng.sample(&self.bank.set88_ids(), QUICK_SIZE);
        } else {
            for (ch, n) in MIDTERM.iter().zip(split_even(QUICK_SIZE, MIDTERM.len())) {
                let pool: Vec<usize> = self
                    .bank
                    .questions
                    .iter()
                    .enumerate()
                    .filter(|(_, q)| q.chapter == *ch && !q.final_exam)
                    .map(|(i, _)| i)
                    .collect();
                ids.extend(rng.sample(&pool, n));
            }
        }
        rng.shuffle(&mut ids);
        ids
    }

    /// Đề cuối kỳ ngẫu nhiên: số câu từng chương theo ma trận; Chương 3 luôn có đúng 1 bài toán (mục 2.6).
    pub fn pick_final_random(&self, rng: &mut Rng) -> Vec<usize> {
        let mut ids = Vec::new();
        for (ch, n) in crate::final_exam::MATRIX {
            let pool = self.bank.chapter_ids(ch);
            if ch == 3 {
                let (calc, other): (Vec<usize>, Vec<usize>) = pool.into_iter().partition(|&i| self.bank.questions[i].is_calc());
                ids.extend(rng.sample(&calc, 1));
                ids.extend(rng.sample(&other, n - 1));
            } else {
                ids.extend(rng.sample(&pool, n));
            }
        }
        rng.shuffle(&mut ids);
        ids
    }

    /// Thời gian làm bài (phút) ở chế độ thi thử.
    pub fn minutes_for(kind: &TestKind, len: usize) -> u64 {
        match kind {
            TestKind::Quick(_) => QUICK_MINUTES,
            TestKind::Final(_) | TestKind::FinalRandom(_) => crate::final_exam::FINAL_MINUTES,
            TestKind::Set88(_) => len as u64, // 1 phút/câu
            _ => EXAM_MINUTES,
        }
    }

    fn start(&mut self, kind: TestKind) -> u32 {
        let mut rng = self.next_rng();
        let (qids, title) = match &kind {
            TestKind::Practice(k) => {
                if *k >= PRACTICE_SETS.len() {
                    return NO_CHANGE;
                }
                (self.pick_questions(PRACTICE_SETS[*k], &mut rng), practice_title(*k))
            }
            TestKind::Chapter(c) => {
                if *c == 0 || *c as usize > CHAPTERS {
                    return NO_CHANGE;
                }
                (self.pick_questions(&[*c], &mut rng), format!("Luyện Chương {c}"))
            }
            TestKind::Midterm => (self.pick_questions(MIDTERM, &mut rng), "Đề kiểm tra giữa kỳ · Ch.1–3".to_string()),
            TestKind::Set88(p) => {
                if *p > 2 {
                    return NO_CHANGE;
                }
                let mut ids = self.set88_part(*p);
                rng.shuffle(&mut ids);
                let title = match p {
                    1 => "Bộ 88 câu · Phần Ch.1 (20 câu)",
                    2 => "Bộ 88 câu · Phần Ch.2–3 (68 câu)",
                    _ => "Bộ 88 câu ôn giữa kỳ · toàn bộ",
                };
                (ids, title.to_string())
            }
            TestKind::Quick(src) => {
                if *src > 1 {
                    return NO_CHANGE;
                }
                let title = if *src == 1 { "Đề nhanh 10 câu · từ bộ 88 câu" } else { "Đề nhanh 10 câu · Ch.1–3" };
                (self.pick_quick(*src, &mut rng), title.to_string())
            }
            TestKind::Final(v) => {
                if *v > 1 {
                    return NO_CHANGE;
                }
                let mut ids = self.bank.final_ids();
                rng.shuffle(&mut ids);
                let title = if *v == 0 { "Đề thi cuối kỳ · thi thật" } else { "Đề thi cuối kỳ · luyện tập" };
                (ids, title.to_string())
            }
            TestKind::FinalRandom(v) => {
                if *v > 1 {
                    return NO_CHANGE;
                }
                let title = if *v == 0 { "Đề cuối kỳ ngẫu nhiên · thi thật" } else { "Đề cuối kỳ ngẫu nhiên · luyện tập" };
                (self.pick_final_random(&mut rng), title.to_string())
            }
            TestKind::Wrong => {
                let w = self.wrong_ids();
                if w.is_empty() {
                    return NO_CHANGE;
                }
                (rng.sample(&w, WRONG_SIZE), "Ôn lại câu làm sai".to_string())
            }
        };
        // Đề giữa kỳ luôn làm như thi thật; bộ 88 câu và đề nhanh 10 câu luôn là luyện tập
        // (chọn xong thấy ngay đáp án đúng) — riêng đề nhanh vẫn đếm ngược 10 phút.
        let mode = match kind {
            TestKind::Midterm | TestKind::Final(0) | TestKind::FinalRandom(0) => Mode::Exam,
            TestKind::Set88(_) | TestKind::Quick(_) | TestKind::Final(_) | TestKind::FinalRandom(_) => Mode::Practice,
            _ => self.mode,
        };
        let essay = match kind {
            TestKind::Final(_) => Some(0),
            TestKind::FinalRandom(_) => Some(rng.below(crate::final_exam::ESSAYS.len())),
            _ => None,
        };
        let items = self.make_items(&qids, &mut rng);
        self.begin(kind, title, items, mode);
        if let Some(a) = self.attempt.as_mut() {
            a.essay = essay;
        }
        RENDER_TOP
    }

    fn begin(&mut self, kind: TestKind, title: String, items: Vec<Item>, mode: Mode) {
        let minutes = Self::minutes_for(&kind, items.len());
        let timed = mode == Mode::Exam || matches!(kind, TestKind::Quick(_));
        let deadline = timed.then(|| self.now_ms + (minutes * 60_000) as f64);
        self.attempt = Some(Attempt {
            kind,
            title,
            mode,
            answers: vec![None; items.len()],
            items,
            current: 0,
            started_ms: self.now_ms,
            deadline_ms: deadline,
            finished_ms: None,
            confirm_submit: false,
            review_only_wrong: false,
            timed_out: false,
            essay: None,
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
        for (i, item) in a.items.iter().enumerate() {
            let num = self.bank.questions[item.qid].num;
            match a.answers[i] {
                Some(x) if x == item.answer => {
                    self.saved.wrong.remove(&num);
                }
                Some(_) => {
                    self.saved.wrong.insert(num);
                }
                None => {}
            }
        }
        let entry = HistoryEntry {
            key: a.kind.key(),
            title: a.title.clone(),
            mode: a.mode,
            correct: a.correct(),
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
        let Some(a) = self.active_mut() else { return NO_CHANGE };
        let cur = a.current;
        if opt >= a.items[cur].options.len() || a.confirm_submit {
            return NO_CHANGE;
        }
        if a.mode == Mode::Practice && a.answers[cur].is_some() {
            return NO_CHANGE; // luyện tập: đã chọn thì khóa để xem đáp án
        }
        if a.answers[cur] == Some(opt) {
            return NO_CHANGE;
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
            if cur + 1 >= a.len() {
                return NO_CHANGE;
            }
            cur + 1
        } else {
            if cur == 0 {
                return NO_CHANGE;
            }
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

    /// Thao tác dạng "lệnh:tham_số".
    pub fn dispatch(&mut self, action: &str, now: f64) -> u32 {
        self.now_ms = now;
        let (verb, arg) = action.split_once(':').unwrap_or((action, ""));
        if verb == "key" {
            return self.handle_key(arg);
        }
        self.dispatch_inner(verb, arg)
    }

    fn dispatch_inner(&mut self, verb: &str, arg: &str) -> u32 {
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
                let kind = match arg {
                    "gk" => Some(TestKind::Midterm),
                    "wrong" => Some(TestKind::Wrong),
                    "b88" => Some(TestKind::Set88(0)),
                    "b88-1" => Some(TestKind::Set88(1)),
                    "b88-2" => Some(TestKind::Set88(2)),
                    "q" => Some(TestKind::Quick(0)),
                    "q88" => Some(TestKind::Quick(1)),
                    "ck" => Some(TestKind::Final(0)),
                    "ck-lt" => Some(TestKind::Final(1)),
                    "ckr" => Some(TestKind::FinalRandom(0)),
                    "ckr-lt" => Some(TestKind::FinalRandom(1)),
                    a if a.starts_with('t') => a[1..].parse::<usize>().ok().filter(|&k| k >= 1).map(|k| TestKind::Practice(k - 1)),
                    a if a.starts_with('c') => a[1..].parse::<u8>().ok().map(TestKind::Chapter),
                    _ => None,
                };
                kind.map(|k| self.start(k)).unwrap_or(NO_CHANGE)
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
                // Làm lại cùng bộ câu hỏi, nhưng xáo lại thứ tự câu và phương án.
                let Some(a) = self.attempt.as_ref().filter(|a| a.finished()) else {
                    return NO_CHANGE;
                };
                let (kind, title, mode, essay) = (a.kind.clone(), a.title.clone(), a.mode, a.essay);
                let mut qids: Vec<usize> = a.items.iter().map(|it| it.qid).collect();
                let mut rng = self.next_rng();
                rng.shuffle(&mut qids);
                let items = self.make_items(&qids, &mut rng);
                self.begin(kind, title, items, mode);
                if let Some(a) = self.attempt.as_mut() {
                    a.essay = essay;
                }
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
    use std::collections::BTreeSet;

    fn app() -> App {
        App::new(parse_bank(crate::BANK_SRC).unwrap(), Saved::default(), 1_000_000.0, 420)
    }

    fn chapters_of(a: &App) -> Vec<u8> {
        a.attempt.as_ref().unwrap().items.iter().map(|it| a.bank.questions[it.qid].chapter).collect()
    }

    #[test]
    fn practice_sets_cover_two_or_more_chapters() {
        for set in PRACTICE_SETS {
            assert!(set.len() >= 2);
        }
        assert_eq!(split_even(50, 2), vec![25, 25]);
        assert_eq!(split_even(50, 3), vec![17, 17, 16]);
        assert_eq!(split_even(50, 6), vec![9, 9, 8, 8, 8, 8]);
        assert_eq!(split_even(TEST_SIZE, 3), vec![7, 7, 6]);
        assert_eq!(split_even(TEST_SIZE, 6), vec![4, 4, 3, 3, 3, 3]);
        assert_eq!(chapters_label(&[1, 2]), "Ch.1 + Ch.2");
        assert_eq!(chapters_label(&[4, 5, 6]), "Ch.4–6");
        assert_eq!(chapters_label(&[1, 2, 3, 4, 5, 6]), "Tổng hợp Ch.1–6");
    }

    #[test]
    fn every_test_has_20_distinct_questions_from_right_chapters() {
        let mut a = app();
        let mut tests: Vec<(String, Vec<u8>)> = vec![("gk".into(), MIDTERM.to_vec())];
        for k in 0..PRACTICE_SETS.len() {
            tests.push((format!("t{}", k + 1), PRACTICE_SETS[k].to_vec()));
        }
        for c in 1..=6u8 {
            tests.push((format!("c{c}"), vec![c]));
        }
        for (i, (code, chs)) in tests.iter().enumerate() {
            assert_eq!(a.dispatch(&format!("start:{code}"), 1000.0 + i as f64), RENDER_TOP, "{code}");
            let at = a.attempt.as_ref().unwrap();
            assert_eq!(at.len(), TEST_SIZE, "{code}");
            let ids: BTreeSet<usize> = at.items.iter().map(|it| it.qid).collect();
            assert_eq!(ids.len(), TEST_SIZE, "{code}: câu trùng");
            let got: BTreeSet<u8> = chapters_of(&a).into_iter().collect();
            let want: BTreeSet<u8> = chs.iter().copied().collect();
            assert_eq!(got, want, "{code}: phải có câu của mọi chương trong đề");
            for it in &at.items {
                let q = &a.bank.questions[it.qid];
                assert_eq!(it.options.len(), q.options.len());
                assert!(it.answer < it.options.len());
            }
            a.dispatch("home", 0.0);
        }
    }

    #[test]
    fn set88_and_quick_tests() {
        let mut a = app();
        // Bộ 88 câu: đủ câu, chỉ lấy từ bộ 88, thứ tự bị xáo trộn
        for (code, n) in [("b88", 88), ("b88-1", 20), ("b88-2", 68)] {
            assert_eq!(a.dispatch(&format!("start:{code}"), 10.0), RENDER_TOP, "{code}");
            let at = a.attempt.as_ref().unwrap();
            assert_eq!(at.len(), n, "{code}");
            assert!(at.items.iter().all(|it| a.bank.questions[it.qid].set88));
            let ids: BTreeSet<usize> = at.items.iter().map(|it| it.qid).collect();
            assert_eq!(ids.len(), n);
            let order: Vec<usize> = at.items.iter().map(|it| it.qid).collect();
            let mut sorted = order.clone();
            sorted.sort();
            assert_ne!(order, sorted, "{code}: phải xáo trộn thứ tự câu");
            a.dispatch("home", 0.0);
        }
        // Bộ 88 câu luôn ở chế độ luyện tập (kể cả khi đang chọn Thi thử): chọn là khóa và lộ đáp án
        a.dispatch("mode:e", 0.0);
        a.dispatch("start:b88-1", 0.0);
        assert_eq!(a.attempt.as_ref().unwrap().mode, Mode::Practice);
        assert!(a.attempt.as_ref().unwrap().deadline_ms.is_none());
        a.dispatch("answer:0", 1.0);
        assert_eq!(a.dispatch("answer:1", 2.0), NO_CHANGE);
        a.dispatch("home", 0.0);
        a.dispatch("mode:p", 0.0);
        // Đề nhanh: 10 câu, xem đáp án ngay nhưng vẫn đếm ngược 10 phút (kể cả khi đang chọn Thi thử)
        a.dispatch("mode:e", 0.0);
        for code in ["q", "q88"] {
            assert_eq!(a.dispatch(&format!("start:{code}"), 0.0), RENDER_TOP);
            let at = a.attempt.as_ref().unwrap();
            assert_eq!(at.len(), 10);
            assert_eq!(at.mode, Mode::Practice);
            assert!(at.deadline_ms.is_some());
            assert_eq!(a.timer_text(), "10:00");
            let chs: BTreeSet<u8> = chapters_of(&a).into_iter().collect();
            assert!(chs.iter().all(|&c| c <= 3));
            if code == "q" {
                assert_eq!(chs.len(), 3);
            } else {
                assert!(at.items.iter().all(|it| a.bank.questions[it.qid].set88));
            }
            a.dispatch("answer:0", 1.0);
            assert_eq!(a.dispatch("answer:1", 2.0), NO_CHANGE, "chọn xong là khóa, lộ đáp án");
            a.dispatch("home", 0.0);
        }
        a.dispatch("mode:p", 0.0);
        // Hết 10 phút thì tự nộp
        a.dispatch("start:q", 1_000.0);
        assert_eq!(a.tick(1_000.0 + 600_000.0), 2);
        assert_eq!(a.screen, Screen::Result);
        assert_eq!(a.saved.history.last().unwrap().key, "q");
        // Hai lần mở đề nhanh liên tiếp cho bộ câu khác nhau
        a.dispatch("start:q", 2_000.0);
        let x: Vec<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        a.dispatch("home", 0.0);
        a.dispatch("start:q", 2_001.0);
        let y: Vec<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        assert_ne!(x, y);
        // Bộ 88 câu không lọt vào đề theo chương
        a.dispatch("home", 0.0);
        a.dispatch("start:c1", 0.0);
        assert!(a.attempt.as_ref().unwrap().items.iter().all(|it| !a.bank.questions[it.qid].set88));
    }

    #[test]
    fn final_exam_tests() {
        let mut a = app();
        // Thi thật: 35 câu, thi thử 40 phút, thứ tự câu xáo trộn, chỉ lấy câu của đề cuối kỳ
        assert_eq!(a.dispatch("start:ck", 0.0), RENDER_TOP);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!(at.len(), 35);
        assert_eq!(at.mode, Mode::Exam);
        assert_eq!(a.timer_text(), "40:00");
        assert!(at.items.iter().all(|it| a.bank.questions[it.qid].final_exam));
        let order: Vec<usize> = at.items.iter().map(|it| it.qid).collect();
        assert_ne!(order, a.bank.final_ids());
        a.dispatch("home", 0.0);
        // Luyện tập: xem đáp án ngay, không giới hạn thời gian
        a.dispatch("mode:e", 0.0);
        a.dispatch("start:ck-lt", 0.0);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!((at.mode, at.deadline_ms), (Mode::Practice, None));
        a.dispatch("answer:0", 1.0);
        assert_eq!(a.dispatch("answer:1", 2.0), NO_CHANGE);
        a.dispatch("home", 0.0);
        // Câu cuối kỳ không lọt vào đề theo chương / đề nhanh
        for code in ["c3", "q", "t7"] {
            a.dispatch(&format!("start:{code}"), 3.0);
            assert!(a.attempt.as_ref().unwrap().items.iter().all(|it| !a.bank.questions[it.qid].final_exam), "{code}");
            a.dispatch("home", 0.0);
        }
    }

    #[test]
    fn final_random_follows_matrix() {
        let mut a = app();
        let mut essays = BTreeSet::new();
        let mut sets = BTreeSet::new();
        for k in 0..30 {
            assert_eq!(a.dispatch("start:ckr", 100.0 + k as f64), RENDER_TOP);
            let at = a.attempt.as_ref().unwrap();
            assert_eq!(at.len(), 35);
            assert_eq!(at.mode, Mode::Exam);
            let mut per = [0usize; 7];
            for it in &at.items {
                let q = &a.bank.questions[it.qid];
                assert!(!q.set88 && !q.final_exam, "chỉ lấy từ ngân hàng 999 câu");
                per[q.chapter as usize] += 1;
            }
            assert_eq!(&per[1..], &[3, 8, 9, 4, 5, 6]);
            let calc = at.items.iter().filter(|it| a.bank.questions[it.qid].is_calc()).count();
            assert_eq!(calc, 1, "đúng 1 bài toán");
            let ids: BTreeSet<usize> = at.items.iter().map(|it| it.qid).collect();
            assert_eq!(ids.len(), 35);
            essays.insert(at.essay.unwrap());
            sets.insert(ids.into_iter().collect::<Vec<_>>());
            a.dispatch("home", 0.0);
        }
        assert_eq!(essays.len(), 3, "câu tự luận đổi giữa 3 câu");
        assert_eq!(sets.len(), 30, "mỗi lần một đề khác");
        a.dispatch("start:ckr-lt", 0.0);
        assert_eq!(a.attempt.as_ref().unwrap().mode, Mode::Practice);
        a.dispatch("confirm_submit", 1.0);
        let e = a.attempt.as_ref().unwrap().essay;
        a.dispatch("retry", 2.0);
        assert_eq!(a.attempt.as_ref().unwrap().essay, e, "làm lại giữ nguyên câu tự luận");
    }

    #[test]
    fn midterm_is_always_exam_mode() {
        let mut a = app();
        assert_eq!(a.mode, Mode::Practice);
        a.dispatch("start:gk", 0.0);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!(at.mode, Mode::Exam);
        assert!(at.deadline_ms.is_some());
        assert!(chapters_of(&a).iter().all(|&c| c <= 3));
    }

    #[test]
    fn each_start_reshuffles_questions_and_options() {
        let mut a = app();
        a.dispatch("start:c2", 5_000.0);
        let first: Vec<(usize, Vec<String>)> =
            a.attempt.as_ref().unwrap().items.iter().map(|it| (it.qid, it.options.clone())).collect();
        a.dispatch("home", 5_001.0);
        a.dispatch("start:c2", 5_002.0);
        let second: Vec<(usize, Vec<String>)> =
            a.attempt.as_ref().unwrap().items.iter().map(|it| (it.qid, it.options.clone())).collect();
        assert_ne!(first, second);
        // Làm lại: cùng bộ câu, khác thứ tự
        a.dispatch("confirm_submit", 6_000.0);
        let before: BTreeSet<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        let order_before: Vec<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        a.dispatch("retry", 6_500.0);
        let after: BTreeSet<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        let order_after: Vec<usize> = a.attempt.as_ref().unwrap().items.iter().map(|it| it.qid).collect();
        assert_eq!(before, after);
        assert_ne!(order_before, order_after);
    }

    #[test]
    fn practice_flow_records_result_and_wrong_set() {
        let mut a = app();
        assert_eq!(a.dispatch("start:t1", 1000.0), RENDER_TOP);
        let right0 = a.attempt.as_ref().unwrap().items[0].answer;
        a.dispatch(&format!("answer:{right0}"), 1001.0);
        // luyện tập: không đổi được đáp án đã chọn
        assert_eq!(a.dispatch(&format!("answer:{}", (right0 + 1) % 3), 1002.0), NO_CHANGE);
        a.dispatch("next", 1003.0);
        let it1 = a.attempt.as_ref().unwrap().items[1].clone();
        let wrong1 = (it1.answer + 1) % it1.options.len();
        a.dispatch(&format!("answer:{wrong1}"), 1004.0);
        assert_eq!(a.dispatch("submit", 1005.0), RENDER);
        assert!(a.attempt.as_ref().unwrap().confirm_submit);
        a.dispatch("confirm_submit", 61_000.0);
        assert_eq!(a.screen, Screen::Result);
        let at = a.attempt.as_ref().unwrap();
        assert_eq!((at.correct(), at.wrong()), (1, 1));
        let num1 = a.bank.questions[it1.qid].num;
        assert!(a.saved.wrong.contains(&num1));
        assert_eq!(a.saved.best["t1"], (1, 20));
        assert!(a.take_saved_dirty());
        a.dispatch("home", 62_000.0);
        assert_eq!(a.wrong_count(), 1);
        a.dispatch("start:wrong", 63_000.0);
        let w = a.attempt.as_ref().unwrap().items[0].clone();
        assert_eq!(w.qid, it1.qid);
        a.dispatch(&format!("answer:{}", w.answer), 63_500.0);
        a.dispatch("submit", 64_000.0);
        assert_eq!(a.screen, Screen::Result);
        assert_eq!(a.wrong_count(), 0);
    }

    #[test]
    fn exam_allows_changing_answers_and_times_out() {
        let mut a = app();
        a.dispatch("mode:e", 0.0);
        a.dispatch("start:t7", 5_000.0);
        assert_eq!(a.dispatch("answer:0", 6_000.0), RENDER);
        assert_eq!(a.dispatch("answer:1", 6_100.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[0], Some(1));
        assert_eq!(a.tick(10_000.0), 1);
        assert_eq!(a.timer_text(), "19:55");
        assert_eq!(a.tick(5_000.0 + 1_200_000.0), 2);
        assert_eq!(a.screen, Screen::Result);
        assert!(a.attempt.as_ref().unwrap().timed_out);
    }

    #[test]
    fn keyboard_shortcuts() {
        let mut a = app();
        a.dispatch("start:c1", 0.0);
        assert_eq!(a.dispatch("key:b", 1.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[0], Some(1));
        assert_eq!(a.dispatch("key:ArrowRight", 2.0), RENDER_TOP);
        assert_eq!(a.dispatch("key:3", 3.0), RENDER);
        assert_eq!(a.attempt.as_ref().unwrap().answers[1], Some(2));
        assert_eq!(a.dispatch("key:ArrowLeft", 4.0), RENDER_TOP);
        assert_eq!(a.dispatch("key:ArrowLeft", 5.0), NO_CHANGE);
        assert_eq!(a.dispatch("key:z", 6.0), NO_CHANGE);
    }

    #[test]
    fn invalid_starts_do_nothing() {
        let mut a = app();
        for bad in ["start:t0", "start:t8", "start:c0", "start:c7", "start:xyz", "start:wrong", "start:b88-3", "start:q2", "start:ck-x", "start:ckr-2"] {
            assert_eq!(a.dispatch(bad, 0.0), NO_CHANGE, "{bad}");
        }
    }
}
