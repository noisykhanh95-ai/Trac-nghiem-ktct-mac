//! Sinh giao diện HTML từ trạng thái ứng dụng. JS chỉ gắn chuỗi này vào trang.

use crate::bank::CHAPTERS;
use crate::final_exam::{ESSAYS, ESSAY_POINTS, FINAL_MINUTES, MATRIX, MCQ_POINTS};
use crate::quiz::{
    chapters_label, App, TestKind, Attempt, Item, Screen, EXAM_MINUTES, MIDTERM, PRACTICE_SETS, QUICK_MINUTES, QUICK_SIZE, TEST_SIZE, WRONG_SIZE,
};
use crate::storage::Mode;
use std::fmt::Write;

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

fn letter(i: usize) -> char {
    (b'a' + i as u8) as char
}

/// Điểm thang 10, một chữ số thập phân, dấu phẩy kiểu Việt Nam.
pub fn score10(correct: usize, total: usize) -> String {
    if total == 0 {
        return "0".into();
    }
    let tenths = (correct * 100 + total / 2) / total; // làm tròn tới 0,1
    if tenths.is_multiple_of(10) {
        format!("{}", tenths / 10)
    } else {
        format!("{},{}", tenths / 10, tenths % 10)
    }
}

pub fn duration(secs: u64) -> String {
    if secs >= 3600 {
        format!("{} giờ {:02} phút", secs / 3600, (secs % 3600) / 60)
    } else if secs >= 60 {
        format!("{} phút {:02} giây", secs / 60, secs % 60)
    } else {
        format!("{secs} giây")
    }
}

/// Dạng ngắn "mm:ss" (hoặc "h:mm:ss").
pub fn clock(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

/// Đổi mốc thời gian (ms, UTC) sang "dd/mm/yyyy hh:mm" theo múi giờ cho trước.
pub fn date_time(ms: f64, tz_offset_min: i64) -> String {
    let secs = (ms / 1000.0).floor() as i64 + tz_offset_min * 60;
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    // Thuật toán civil_from_days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{:02}/{:02}/{} {:02}:{:02}", d, m, y, sod / 3600, (sod % 3600) / 60)
}

pub fn render(app: &App) -> String {
    let mut h = String::with_capacity(16 * 1024);
    header(app, &mut h);
    h.push_str("<main class=\"wrap\">");
    match (app.screen, app.attempt.as_ref()) {
        (Screen::Quiz, Some(a)) => quiz(app, a, &mut h),
        (Screen::Result, Some(a)) => result(app, a, &mut h),
        (Screen::Review, Some(a)) => review(app, a, &mut h),
        _ => home(app, &mut h),
    }
    h.push_str("</main>");
    footer(app, &mut h);
    h
}

fn header(app: &App, h: &mut String) {
    let _ = write!(
        h,
        "<header class=\"topbar\"><div class=\"wrap topbar-in\">\
         <button class=\"brand\" data-act=\"home\" title=\"Về trang chủ\">\
         <span class=\"brand-mark\">KTCT</span>\
         <span class=\"brand-text\"><b>Trắc nghiệm Kinh tế chính trị</b><small>Mác – Lênin · {} câu hỏi · 6 chương · bộ {} câu ôn giữa kỳ</small></span>\
         </button></div></header>",
        app.bank.main_len(),
        app.bank.set88_ids().len()
    );
}

fn footer(app: &App, h: &mut String) {
    let added = app.bank.questions.iter().filter(|q| q.added).count();
    let main = app.bank.main_len();
    let _ = write!(
        h,
        "<footer class=\"foot wrap\"><p>Ngân hàng {} câu, sắp theo 6 chương của giáo trình Kinh tế chính trị Mác – Lênin (Bộ GD&amp;ĐT): \
         {} câu lấy từ bộ “689 câu KTCT” có đáp án khoanh sẵn và {} câu soạn bổ sung từ tài liệu tóm tắt môn học. \
         Thêm bộ {} câu ôn giữa kỳ (Ch.1–3) từ file “68 câu hỏi Kinh tế CT” và đề thi cuối kỳ soạn theo ma trận đề thi. \
         Đáp án theo tài liệu gốc — nếu thấy câu nào nghi sai, hãy đối chiếu giáo trình.</p></footer>",
        main,
        main - added,
        added,
        app.bank.set88_ids().len()
    );
}

fn best_badge(app: &App, key: &str) -> String {
    match app.saved.best.get(key) {
        Some(&(c, t)) => format!(
            "<span class=\"badge{}\">Cao nhất {} đ</span>",
            if c * 10 >= t * 8 {
                " good"
            } else if c * 10 >= t * 5 {
                ""
            } else {
                " low"
            },
            score10(c, t)
        ),
        None => "<span class=\"badge muted\">Chưa làm</span>".into(),
    }
}

fn home(app: &App, h: &mut String) {
    h.push_str("<section class=\"hero\"><h1>Tự luyện đề trắc nghiệm KTCT Mác – Lênin</h1>");
    let _ = write!(
        h,
        "<p class=\"lead\">{} câu hỏi theo 6 chương và bộ {} câu ôn giữa kỳ. <b>Mỗi lần mở đề, câu hỏi và thứ tự đáp án đều được xáo trộn</b>.</p>",
        app.bank.main_len(),
        app.bank.set88_ids().len()
    );

    let pr = app.mode == Mode::Practice;
    let _ = write!(
        h,
        "<div class=\"modes\" role=\"radiogroup\" aria-label=\"Chế độ làm bài\">\
         <button class=\"mode{}\" role=\"radio\" aria-checked=\"{}\" data-act=\"mode:p\">\
         <b>Luyện tập</b><span>Chọn xong thấy đáp án ngay, không giới hạn thời gian</span></button>\
         <button class=\"mode{}\" role=\"radio\" aria-checked=\"{}\" data-act=\"mode:e\">\
         <b>Thi thử</b><span>{} phút cho {} câu, chấm điểm khi nộp bài</span></button></div></section>",
        if pr { " on" } else { "" },
        pr,
        if !pr { " on" } else { "" },
        !pr,
        EXAM_MINUTES,
        TEST_SIZE
    );

    if let Some(a) = app.in_progress() {
        let _ = write!(
            h,
            "<div class=\"resume\"><div><b>Bài đang làm dở:</b> {} ({}) — đã làm {}/{} câu.</div>\
             <button class=\"btn primary\" data-act=\"resume\">Làm tiếp</button></div>",
            esc(&a.title),
            a.mode.label(),
            a.answered(),
            a.len()
        );
    }

    // Đề thi cuối kỳ
    let nf = app.bank.final_ids().len();
    if nf > 0 {
        let _ = write!(
            h,
            "<h2 class=\"sec\">Đề thi cuối kỳ <small>theo ma trận đề thi · {nf} câu trắc nghiệm + 1 câu tự luận</small></h2><div class=\"grid mid\">\
             <button class=\"card exam-card\" data-act=\"start:ck\"><span class=\"exam-top\"><b>Đề cố định · thi thật</b>{}</span>\
             <span class=\"big-meta\">{nf} câu · {FINAL_MINUTES} phút</span>\
             <span>Đếm ngược {FINAL_MINUTES} phút, nộp bài mới xem đáp án. Sau khi nộp có câu tự luận ({ESSAY_POINTS} điểm) kèm đáp án từ khóa.</span></button>\
             <button class=\"card quick\" data-act=\"start:ck-lt\"><span class=\"exam-top\"><b>Đề cố định · luyện tập</b>{}</span>\
             <span class=\"big-meta\">{nf} câu · không giới hạn thời gian</span>\
             <span>Chọn xong thấy ngay đáp án đúng. Câu hỏi và đáp án xáo trộn mỗi lần làm.</span></button>\
             <button class=\"card exam-card\" data-act=\"start:ckr\"><span class=\"exam-top\"><b>Đề ngẫu nhiên · thi thật</b>{}</span>\
             <span class=\"big-meta\">35 câu · {FINAL_MINUTES} phút · mỗi lần một đề mới</span>\
             <span>Bốc từ ngân hàng {} câu đúng số câu từng chương của ma trận ({}), luôn có 1 bài toán. Câu tự luận đổi ngẫu nhiên trong 3 câu hỏi ôn tập Chương 5.</span></button>\
             <button class=\"card quick\" data-act=\"start:ckr-lt\"><span class=\"exam-top\"><b>Đề ngẫu nhiên · luyện tập</b>{}</span>\
             <span class=\"big-meta\">35 câu · không giới hạn thời gian</span>\
             <span>Cùng cách bốc câu theo ma trận, chọn xong thấy ngay đáp án đúng.</span></button></div>",
            best_badge(app, "ck"),
            best_badge(app, "ck-lt"),
            best_badge(app, "ckr"),
            app.bank.main_len(),
            MATRIX.iter().map(|(c, n)| format!("Ch.{c}: {n}")).collect::<Vec<_>>().join(" · "),
            best_badge(app, "ckr-lt"),
        );
    }

    // Ôn luyện giữa kỳ
    let _ = write!(
        h,
        "<h2 class=\"sec\">Ôn luyện kiểm tra giữa kỳ <small>Chương 1–3 · có đồng hồ đếm ngược</small></h2><div class=\"grid mid\">\
         <button class=\"card quick\" data-act=\"start:q\"><span class=\"exam-top\"><b>Đề nhanh ngẫu nhiên</b>{}</span>\
         <span class=\"big-meta\">{} câu · {} phút</span>\
         <span>Bốc ngẫu nhiên từ Ch.1–3 (gồm cả bộ 88 câu), chia đều 3 chương. Chọn xong thấy ngay đáp án. Mỗi lần bấm là một đề mới.</span></button>\
         <button class=\"card quick\" data-act=\"start:q88\"><span class=\"exam-top\"><b>Đề nhanh từ bộ 88 câu</b>{}</span>\
         <span class=\"big-meta\">{} câu · {} phút</span>\
         <span>Bốc ngẫu nhiên {} câu trong bộ 88 câu ôn giữa kỳ. Chọn xong thấy ngay đáp án. Mỗi lần bấm là một đề mới.</span></button>\
         <button class=\"card exam-card\" data-act=\"start:gk\"><span class=\"exam-top\"><b>Kiểm tra giữa kỳ · {}</b>{}</span>\
         <span class=\"big-meta\">{} câu · {} phút</span>\
         <span>Chia đều cho Chương 1, 2, 3; chấm điểm khi nộp bài.</span></button></div>",
        best_badge(app, "q"),
        QUICK_SIZE,
        QUICK_MINUTES,
        best_badge(app, "q88"),
        QUICK_SIZE,
        QUICK_MINUTES,
        QUICK_SIZE,
        chapters_label(MIDTERM),
        best_badge(app, "gk"),
        TEST_SIZE,
        EXAM_MINUTES
    );

    // Bộ 88 câu
    let n88 = app.bank.set88_ids().len();
    let p1 = crate::bank::SET88_PART1.min(n88);
    let _ = write!(
        h,
        "<h2 class=\"sec\">Bộ {} câu ôn giữa kỳ <small>luyện tập: chọn xong thấy ngay đáp án đúng · xáo trộn câu và đáp án mỗi lần làm</small></h2>\
         <div class=\"grid sets\">\
         <button class=\"card test\" data-act=\"start:b88\"><span class=\"t-num\">Toàn bộ</span><span class=\"t-range\">{} câu · Ch.1–3</span>\
         <span class=\"t-mix\">Luyện tập · xem đáp án ngay</span>{}</button>\
         <button class=\"card test\" data-act=\"start:b88-1\"><span class=\"t-num\">Phần Ch.1</span><span class=\"t-range\">{} câu</span>\
         <span class=\"t-mix\">Luyện tập · xem đáp án ngay</span>{}</button>\
         <button class=\"card test\" data-act=\"start:b88-2\"><span class=\"t-num\">Phần Ch.2–3</span><span class=\"t-range\">{} câu</span>\
         <span class=\"t-mix\">Luyện tập · xem đáp án ngay</span>{}</button></div>",
        n88,
        n88,
        best_badge(app, "b88"),
        p1,
        best_badge(app, "b88-1"),
        n88 - p1,
        best_badge(app, "b88-2")
    );

    // Đề tự luyện nhiều chương
    h.push_str("<h2 class=\"sec\">Đề tự luyện <small>mỗi đề gồm từ 2 chương trở lên</small></h2><div class=\"grid sets\">");
    for (k, set) in PRACTICE_SETS.iter().enumerate() {
        let per: Vec<String> = crate::quiz::split_even(TEST_SIZE, set.len())
            .iter()
            .zip(set.iter())
            .map(|(n, c)| format!("{n} câu Ch.{c}"))
            .collect();
        let _ = write!(
            h,
            "<button class=\"card test\" data-act=\"start:t{}\"><span class=\"t-num\">Đề {}</span>\
             <span class=\"t-range\">{}</span><span class=\"t-mix\">{}</span>{}</button>",
            k + 1,
            k + 1,
            chapters_label(set),
            per.join(" · "),
            best_badge(app, &format!("t{}", k + 1))
        );
    }
    h.push_str("</div>");

    // Luyện theo chương
    h.push_str("<h2 class=\"sec\">Luyện theo chương</h2><div class=\"grid chapters\">");
    for ch in 1..=CHAPTERS as u8 {
        let _ = write!(
            h,
            "<button class=\"card chap\" data-act=\"start:c{ch}\"><span class=\"t-num\">Chương {ch}</span>\
             <span class=\"t-title\">{}</span><span class=\"t-range\">{} câu trong ngân hàng · mỗi lượt {} câu</span>{}</button>",
            esc(app.bank.chapter_title(ch)),
            app.bank.chapter_ids(ch).len(),
            TEST_SIZE,
            best_badge(app, &format!("c{ch}"))
        );
    }
    h.push_str("</div>");

    let wc = app.wrong_count();
    h.push_str("<h2 class=\"sec\">Ôn tập</h2>");
    if wc > 0 {
        let _ = write!(
            h,
            "<button class=\"card wide accent\" data-act=\"start:wrong\"><b>Ôn câu làm sai</b>\
             <span>Đang lưu {} câu bạn từng làm sai; mỗi lượt tối đa {} câu. Làm đúng thì câu được gỡ khỏi danh sách.</span></button>",
            wc, WRONG_SIZE
        );
    } else {
        h.push_str(
            "<div class=\"card wide disabled\" aria-disabled=\"true\"><b>Ôn câu làm sai</b>\
             <span>Chưa có câu sai nào. Làm một đề, các câu sai sẽ được gom vào đây.</span></div>",
        );
    }

    history(app, h);
}

fn history(app: &App, h: &mut String) {
    h.push_str("<h2 class=\"sec\">Lịch sử làm bài</h2>");
    if app.saved.history.is_empty() {
        h.push_str("<p class=\"muted\">Chưa có lượt làm bài nào.</p>");
        return;
    }
    h.push_str(
        "<div class=\"table-wrap\"><table class=\"hist\"><thead><tr><th>Thời gian</th><th>Đề</th>\
         <th>Chế độ</th><th>Kết quả</th><th>Điểm</th></tr></thead><tbody>",
    );
    for e in app.saved.history.iter().rev().take(15) {
        let _ = write!(
            h,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}/{} câu · {}</td><td><b>{}</b></td></tr>",
            date_time(e.date_ms, app.tz_offset_min),
            esc(&e.title),
            e.mode.label(),
            e.correct,
            e.total,
            duration(e.duration_s),
            score10(e.correct, e.total)
        );
    }
    h.push_str("</tbody></table></div>");
    if app.confirm_clear {
        h.push_str(
            "<div class=\"confirm-inline\"><span>Xóa toàn bộ lịch sử, điểm cao nhất và danh sách câu sai?</span>\
             <button class=\"btn danger\" data-act=\"confirm_clear\">Xóa hết</button>\
             <button class=\"btn\" data-act=\"cancel_clear\">Thôi</button></div>",
        );
    } else {
        h.push_str("<button class=\"btn ghost small\" data-act=\"clear_history\">Xóa lịch sử</button>");
    }
}

fn option_list(item: &Item, chosen: Option<usize>, reveal: bool, clickable: bool, h: &mut String) {
    h.push_str("<ol class=\"opts\">");
    for (i, text) in item.options.iter().enumerate() {
        let mut cls = String::from("opt");
        if chosen == Some(i) {
            cls.push_str(" chosen");
        }
        if reveal {
            if i == item.answer {
                cls.push_str(" right");
            } else if chosen == Some(i) {
                cls.push_str(" wrong");
            }
        }
        if clickable {
            let _ = write!(
                h,
                "<li><button class=\"{}\" data-act=\"answer:{}\" aria-pressed=\"{}\"><span class=\"ltr\">{}</span><span class=\"otext\">{}</span></button></li>",
                cls,
                i,
                chosen == Some(i),
                letter(i),
                esc(text)
            );
        } else {
            let _ = write!(
                h,
                "<li><div class=\"{}\"><span class=\"ltr\">{}</span><span class=\"otext\">{}</span></div></li>",
                cls,
                letter(i),
                esc(text)
            );
        }
    }
    h.push_str("</ol>");
}

fn question_tags(app: &App, item: &Item) -> String {
    let q = &app.bank.questions[item.qid];
    if q.final_exam {
        return format!(
            "<span class=\"qsrc\"><span class=\"chip\">Chương {}</span><span class=\"chip ck\">Đề cuối kỳ</span><span>Câu {} trong đề</span></span>",
            q.chapter,
            app.bank.final_no(item.qid).unwrap_or(0)
        );
    }
    if q.set88 {
        return format!(
            "<span class=\"qsrc\"><span class=\"chip\">Chương {}</span><span class=\"chip b88\">Bộ 88 câu</span><span>{}</span></span>",
            q.chapter,
            app.bank.set88_label(item.qid).unwrap_or_default()
        );
    }
    format!(
        "<span class=\"qsrc\"><span class=\"chip\">Chương {}</span>{}<span>Câu số {} trong ngân hàng</span></span>",
        q.chapter,
        if q.added { "<span class=\"chip add\">Bổ sung</span>" } else { "" },
        q.num
    )
}

fn quiz(app: &App, a: &Attempt, h: &mut String) {
    let i = a.current;
    let item = &a.items[i];
    let q = &app.bank.questions[item.qid];
    let chosen = a.answers[i];
    let practice = a.mode == Mode::Practice;
    let reveal = practice && chosen.is_some();
    let countdown = a.deadline_ms.is_some();

    let _ = write!(
        h,
        "<div class=\"qbar\"><div class=\"qbar-l\"><b>{}</b><span class=\"tag {}\">{}</span></div>\
         <div class=\"qbar-r\"><span class=\"prog\">Đã làm {}/{}</span>\
         <span class=\"timer{}\" title=\"{}\">⏱ <span id=\"timer\">{}</span></span></div></div>",
        esc(&a.title),
        if practice { "tag-p" } else { "tag-e" },
        if practice && countdown { "Luyện tập · tính giờ" } else { a.mode.label() },
        a.answered(),
        a.len(),
        if countdown { " countdown" } else { "" },
        if countdown { "Thời gian còn lại" } else { "Thời gian đã làm" },
        app.timer_text()
    );
    let pct = a.answered() * 100 / a.len().max(1);
    let _ = write!(h, "<div class=\"bar\"><span style=\"width:{pct}%\"></span></div>");

    h.push_str("<div class=\"quiz\"><section class=\"qcard\">");
    let _ = write!(
        h,
        "<div class=\"qhead\"><span class=\"qno\">Câu {}/{}</span>{}</div><p class=\"stem\">{}</p>",
        i + 1,
        a.len(),
        question_tags(app, item),
        esc(&q.stem)
    );
    option_list(item, chosen, reveal, !(practice && chosen.is_some()), h);

    if reveal {
        if chosen == Some(item.answer) {
            h.push_str("<p class=\"fb ok\" role=\"status\">✓ Chính xác!</p>");
        } else {
            let _ = write!(
                h,
                "<p class=\"fb bad\" role=\"status\">✗ Chưa đúng. Đáp án đúng: <b>{}</b>. {}</p>",
                letter(item.answer),
                esc(&item.options[item.answer])
            );
        }
    }

    let last = i + 1 == a.len();
    let _ = write!(
        h,
        "<div class=\"qnav\"><button class=\"btn\" data-act=\"prev\"{}>← Câu trước</button>{}\
         <button class=\"btn primary\" data-act=\"submit\">{}</button></div>",
        if i == 0 { " disabled" } else { "" },
        if last { String::new() } else { "<button class=\"btn\" data-act=\"next\">Câu sau →</button>".to_string() },
        if practice { "Kết thúc & xem điểm" } else { "Nộp bài" }
    );
    h.push_str(
        "<p class=\"hint\">Phím tắt: <kbd>1</kbd>–<kbd>4</kbd> hoặc <kbd>a</kbd>–<kbd>d</kbd> để chọn, \
         <kbd>←</kbd> <kbd>→</kbd> để chuyển câu.</p></section>",
    );

    h.push_str("<aside class=\"palette\"><div class=\"pal-title\">Danh sách câu</div><div class=\"pal\">");
    for j in 0..a.len() {
        let mut cls = String::from("pc");
        match (practice, a.answers[j]) {
            (_, None) => {}
            (true, Some(_)) => cls.push_str(if a.is_correct(j) == Some(true) { " ok" } else { " bad" }),
            (false, Some(_)) => cls.push_str(" done"),
        }
        if j == i {
            cls.push_str(" cur");
        }
        let _ = write!(h, "<button class=\"{}\" data-act=\"goto:{}\" aria-label=\"Câu {}\">{}</button>", cls, j, j + 1, j + 1);
    }
    h.push_str("</div><div class=\"legend\">");
    if practice {
        h.push_str("<span><i class=\"pc ok\"></i>Đúng</span><span><i class=\"pc bad\"></i>Sai</span>");
    } else {
        h.push_str("<span><i class=\"pc done\"></i>Đã chọn</span>");
    }
    h.push_str("<span><i class=\"pc\"></i>Chưa làm</span></div></aside></div>");

    if a.confirm_submit {
        let left = a.len() - a.answered();
        let _ = write!(
            h,
            "<div class=\"overlay\" role=\"dialog\" aria-modal=\"true\"><div class=\"dialog\">\
             <h3>{}</h3><p>Bạn còn <b>{} câu</b> chưa trả lời. Câu bỏ trống sẽ không được tính điểm.</p>\
             <div class=\"dlg-btns\"><button class=\"btn\" data-act=\"cancel_submit\">Làm tiếp</button>\
             <button class=\"btn primary\" data-act=\"confirm_submit\">{}</button></div></div></div>",
            if practice { "Kết thúc lượt luyện tập?" } else { "Nộp bài?" },
            left,
            if practice { "Kết thúc" } else { "Vẫn nộp bài" }
        );
    }
}

/// Bảng kết quả theo chương: (chương, đúng, tổng).
fn by_chapter(app: &App, a: &Attempt) -> Vec<(u8, usize, usize)> {
    let mut rows: Vec<(u8, usize, usize)> = Vec::new();
    for ch in 1..=CHAPTERS as u8 {
        let idx: Vec<usize> = (0..a.len()).filter(|&i| app.bank.questions[a.items[i].qid].chapter == ch).collect();
        if !idx.is_empty() {
            let ok = idx.iter().filter(|&&i| a.is_correct(i) == Some(true)).count();
            rows.push((ch, ok, idx.len()));
        }
    }
    rows
}

fn result(app: &App, a: &Attempt, h: &mut String) {
    let c = a.correct();
    let w = a.wrong();
    let blank = a.len() - a.answered();
    let s = score10(c, a.len());
    let ratio = c * 100 / a.len().max(1);
    let (cls, msg) = if ratio >= 80 {
        ("good", "Rất tốt! Bạn nắm chắc phần này.")
    } else if ratio >= 65 {
        ("ok", "Khá. Xem lại các câu sai để củng cố.")
    } else if ratio >= 50 {
        ("mid", "Đạt, nhưng cần ôn thêm. Hãy làm lại đề và dùng mục “Ôn câu làm sai”.")
    } else {
        ("low", "Chưa đạt. Nên ôn lại lý thuyết phần này rồi làm lại đề.")
    };
    let _ = write!(
        h,
        "<section class=\"result {cls}\"><p class=\"r-title\">{}</p>\
         <div class=\"score\"><span class=\"big\">{}</span><span class=\"of\">/10 điểm</span></div>\
         <p class=\"r-msg\">{}</p>{}\
         <div class=\"stats\"><div><b>{}</b><span>câu đúng</span></div><div><b>{}</b><span>câu sai</span></div>\
         <div><b>{}</b><span>bỏ trống</span></div><div><b>{}</b><span>thời gian làm</span></div></div>",
        esc(&a.title),
        s,
        msg,
        if a.timed_out { "<p class=\"r-note\">Hết giờ — bài đã được nộp tự động.</p>" } else { "" },
        c,
        w,
        blank,
        clock(a.elapsed_s(app.now_ms)),
    );

    if matches!(a.kind, TestKind::Final(_) | TestKind::FinalRandom(_)) {
        let _ = write!(
            h,
            "<p class=\"r-note ck\">Phần trắc nghiệm: {c}/{} câu đúng = <b>{}/{} điểm</b> (thang 100 của đề, chưa tính câu tự luận {} điểm).</p>",
            a.len(),
            c * MCQ_POINTS,
            a.len() * MCQ_POINTS,
            ESSAY_POINTS
        );
    }

    let rows = by_chapter(app, a);
    if rows.len() > 1 {
        h.push_str("<table class=\"bych\"><thead><tr><th>Chương</th><th>Đúng</th><th>Tỷ lệ</th><th>Đánh giá</th></tr></thead><tbody>");
        for (ch, ok, n) in rows {
            let pct = ok * 100 / n.max(1);
            let (lv, lc) = if pct >= 80 {
                ("Tốt", "good")
            } else if pct >= 60 {
                ("Khá", "ok")
            } else {
                ("Cần ôn", "low")
            };
            let _ = write!(
                h,
                "<tr><td>Chương {ch}</td><td>{ok}/{n}</td><td><span class=\"mini\"><i style=\"width:{pct}%\"></i></span>{pct}%</td>\
                 <td><span class=\"lv {lc}\">{lv}</span></td></tr>"
            );
        }
        h.push_str("</tbody></table>");
    }

    let _ = write!(
        h,
        "<div class=\"r-btns\">{}<button class=\"btn\" data-act=\"review:all\">Xem lại toàn bộ</button>\
         <button class=\"btn\" data-act=\"retry\">Làm lại (xáo trộn lại)</button>\
         <button class=\"btn ghost\" data-act=\"home\">Về trang chủ</button></div></section>{}",
        if w + blank > 0 {
            "<button class=\"btn primary\" data-act=\"review:wrong\">Xem câu sai &amp; bỏ trống</button>"
        } else {
            ""
        },
        a.essay.map(essay_block).unwrap_or_default()
    );
}

/// Câu tự luận của đề cuối kỳ: đề bài + đáp án từ khóa (ẩn, bấm để xem).
fn essay_block(idx: usize) -> String {
    let essay = &ESSAYS[idx.min(ESSAYS.len() - 1)];
    let mut h = String::new();
    let _ = write!(
        h,
        "<section class=\"essay\"><h3>Phần tự luận · Câu 36 ({ESSAY_POINTS} điểm, 30 phút)</h3>\
         <p class=\"stem\">{}</p><p class=\"muted\">{}</p>\
         <p>Hãy tự viết bài ra giấy trong 30 phút, rồi mở đáp án để tự chấm theo từ khóa.</p>\
         <details><summary>Xem đáp án từ khóa và thang điểm</summary>\
         <p class=\"muted\">Đủ điểm một ý khi nêu đúng từ khóa và có phân tích; chỉ liệt kê từ khóa được tối đa một nửa số điểm của ý.</p>\
         <table class=\"bych rubric\"><thead><tr><th>Ý</th><th>Từ khóa cần đạt</th><th>Điểm</th></tr></thead><tbody>",
        esc(essay.prompt),
        esc(essay.source)
    );
    for &(title, kw, pts) in essay.rubric {
        let _ = write!(h, "<tr><td><b>{}</b></td><td>{}</td><td>{pts}</td></tr>", esc(title), esc(kw));
    }
    let _ = write!(h, "<tr><td><b>Tổng</b></td><td></td><td><b>{ESSAY_POINTS}</b></td></tr></tbody></table></details></section>");
    h
}

fn review(app: &App, a: &Attempt, h: &mut String) {
    let only_wrong = a.review_only_wrong;
    let _ = write!(
        h,
        "<div class=\"qbar\"><div class=\"qbar-l\"><b>Xem lại: {}</b></div><div class=\"qbar-r\">\
         <button class=\"btn small{}\" data-act=\"review:all\">Tất cả</button>\
         <button class=\"btn small{}\" data-act=\"review:wrong\">Chỉ câu sai/bỏ trống</button>\
         <button class=\"btn small ghost\" data-act=\"result\">← Kết quả</button></div></div>",
        esc(&a.title),
        if only_wrong { "" } else { " primary" },
        if only_wrong { " primary" } else { "" }
    );
    let mut shown = 0;
    for i in 0..a.len() {
        let st = a.is_correct(i);
        if only_wrong && st == Some(true) {
            continue;
        }
        shown += 1;
        let item = &a.items[i];
        let q = &app.bank.questions[item.qid];
        let (cls, label) = match st {
            Some(true) => ("ok", "Đúng"),
            Some(false) => ("bad", "Sai"),
            None => ("blank", "Bỏ trống"),
        };
        let _ = write!(
            h,
            "<article class=\"rcard {cls}\"><div class=\"qhead\"><span class=\"qno\">Câu {} · <b>{}</b></span>{}</div>\
             <p class=\"stem\">{}</p>",
            i + 1,
            label,
            question_tags(app, item),
            esc(&q.stem)
        );
        option_list(item, a.answers[i], true, false, h);
        h.push_str("</article>");
    }
    if shown == 0 {
        h.push_str("<p class=\"muted center\">Không có câu sai nào. Tuyệt vời!</p>");
    }
    h.push_str(
        "<div class=\"r-btns\"><button class=\"btn primary\" data-act=\"retry\">Làm lại (xáo trộn lại)</button>\
         <button class=\"btn ghost\" data-act=\"home\">Về trang chủ</button></div>",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::parse_bank;
    use crate::storage::Saved;

    #[test]
    fn formatting() {
        assert_eq!(score10(42, 50), "8,4");
        assert_eq!(score10(50, 50), "10");
        assert_eq!(score10(1, 3), "3,3");
        assert_eq!(score10(0, 0), "0");
        assert_eq!(duration(75), "1 phút 15 giây");
        assert_eq!(clock(754), "12:34");
        assert_eq!(esc("<a href='x'>&\"</a>"), "&lt;a href=&#39;x&#39;&gt;&amp;&quot;&lt;/a&gt;");
        assert_eq!(date_time(1_796_631_240_000.0, 420), "07/12/2026 15:14");
    }

    #[test]
    fn every_screen_renders() {
        let bank = parse_bank(crate::BANK_SRC).unwrap();
        let mut app = App::new(bank, Saved::default(), 0.0, 420);
        let home = render(&app);
        assert!(home.contains("Kiểm tra giữa kỳ") && home.contains("data-act=\"start:t7\""));
        assert!(home.contains("data-act=\"start:q\"") && home.contains("data-act=\"start:b88-2\"") && home.contains("Phần Ch.2–3"));
        assert!(home.contains("data-act=\"start:ck\"") && home.contains("data-act=\"start:ck-lt\""));
        assert!(home.contains("data-act=\"start:ckr\"") && home.contains("Ch.3: 9"));
        for code in ["ckr", "ckr-lt"] {
            app.dispatch(&format!("start:{code}"), 0.05);
            app.dispatch("confirm_submit", 0.06);
            let r = render(&app);
            assert!(r.contains("Câu 36") && r.contains("/70 điểm") && r.contains("Câu hỏi ôn tập số"), "{code}");
            app.dispatch("home", 0.07);
        }
        app.dispatch("start:ck", 0.1);
        assert!(render(&app).contains("Đề cuối kỳ") && render(&app).contains("40:00"));
        app.dispatch("confirm_submit", 0.2);
        let ck = render(&app);
        assert!(ck.contains("Câu 36") && ck.contains("Xem đáp án từ khóa") && ck.contains("/70 điểm"));
        app.dispatch("home", 0.3);
        app.dispatch("start:q88", 0.5);
        let qq = render(&app);
        assert!(qq.contains("Câu 1/10") && qq.contains("Bộ 88 câu") && qq.contains("10:00"));
        app.dispatch("home", 0.6);
        assert!(home.contains("Chương 6") && home.contains("data-act=\"start:c6\""));
        assert!(home.contains("Chưa có lượt làm bài nào"));
        app.dispatch("start:t1", 1.0);
        let q = render(&app);
        assert!(q.contains("Câu 1/20") && q.contains("data-act=\"answer:3\"") && q.contains("chip"));
        let wrong = (app.attempt.as_ref().unwrap().items[0].answer + 1) % 4;
        app.dispatch(&format!("answer:{wrong}"), 2.0);
        assert!(render(&app).contains("Chưa đúng"));
        app.dispatch("submit", 3.0);
        assert!(render(&app).contains("dialog"));
        app.dispatch("confirm_submit", 4.0);
        let r = render(&app);
        assert!(r.contains("/10 điểm") && r.contains("Xem câu sai") && r.contains("class=\"bych\""));
        app.dispatch("review:wrong", 5.0);
        let rv = render(&app);
        assert!(rv.contains("rcard bad") && rv.contains("rcard blank"));
        app.dispatch("home", 6.0);
        let h2 = render(&app);
        assert!(h2.contains("Ôn câu làm sai") && h2.contains("Lịch sử làm bài") && h2.contains("Cao nhất 0 đ"));
    }
}
