//! Sinh giao diện HTML từ trạng thái ứng dụng. JS chỉ gắn chuỗi này vào trang.

use crate::bank::Question;
use crate::quiz::{fixed_count, fixed_range, App, Attempt, Screen, EXAM_MINUTES, TEST_SIZE};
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
    match app.screen {
        Screen::Home => home(app, &mut h),
        Screen::Quiz => match app.attempt.as_ref() {
            Some(a) => quiz(app, a, &mut h),
            None => home(app, &mut h),
        },
        Screen::Result => match app.attempt.as_ref() {
            Some(a) => result(app, a, &mut h),
            None => home(app, &mut h),
        },
        Screen::Review => match app.attempt.as_ref() {
            Some(a) => review(app, a, &mut h),
            None => home(app, &mut h),
        },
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
         <span class=\"brand-text\"><b>Trắc nghiệm Kinh tế chính trị</b><small>Mác – Lênin · {} câu hỏi</small></span>\
         </button></div></header>",
        app.bank.len()
    );
}

fn footer(app: &App, h: &mut String) {
    let _ = write!(
        h,
        "<footer class=\"foot wrap\"><p>Ngân hàng {} câu lấy từ bộ “689 câu KTCT” có đáp án khoanh sẵn \
         (theo chương trình cũ). Đáp án hiển thị đúng như tài liệu gốc — nếu thấy câu nào nghi sai, \
         hãy đối chiếu giáo trình.</p><p>Viết bằng Rust, chạy trên WebAssembly. Kết quả chỉ lưu trên trình duyệt của bạn.</p></footer>",
        app.bank.len()
    );
}

fn home(app: &App, h: &mut String) {
    let n = app.bank.len();
    h.push_str("<section class=\"hero\"><h1>Tự luyện đề trắc nghiệm KTCT Mác – Lênin</h1>");
    let _ = write!(
        h,
        "<p class=\"lead\">{} câu hỏi, chia thành {} đề cố định, mỗi đề {} câu. \
         Chọn chế độ, rồi chọn đề để bắt đầu.</p>",
        n,
        fixed_count(n),
        TEST_SIZE
    );

    // Chọn chế độ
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

    h.push_str("<h2 class=\"sec\">Đề theo thứ tự ngân hàng</h2><div class=\"grid\">");
    for k in 0..fixed_count(n) {
        let (a, b) = fixed_range(k, n);
        let best = app.saved.best.get(&format!("f{}", k + 1));
        let badge = match best {
            Some(&(c, t)) => format!(
                "<span class=\"badge{}\">Cao nhất {} đ</span>",
                if c * 10 >= t * 8 { " good" } else if c * 10 >= t * 5 { "" } else { " low" },
                score10(c, t)
            ),
            None => "<span class=\"badge muted\">Chưa làm</span>".into(),
        };
        let _ = write!(
            h,
            "<button class=\"card test\" data-act=\"start:{}\"><span class=\"t-num\">Đề {}</span>\
             <span class=\"t-range\">Câu {}–{}</span>{}</button>",
            k + 1,
            k + 1,
            app.bank[a].num,
            app.bank[b - 1].num,
            badge
        );
    }
    h.push_str("</div>");

    let wc = app.wrong_count();
    h.push_str("<h2 class=\"sec\">Đề tổng hợp</h2><div class=\"grid two\">");
    let _ = write!(
        h,
        "<button class=\"card wide\" data-act=\"start:random\"><b>Đề ngẫu nhiên</b>\
         <span>{} câu bốc ngẫu nhiên từ toàn bộ {} câu — mỗi lần một đề khác</span></button>",
        TEST_SIZE, n
    );
    if wc > 0 {
        let _ = write!(
            h,
            "<button class=\"card wide accent\" data-act=\"start:wrong\"><b>Ôn câu làm sai</b>\
             <span>Đang lưu {} câu bạn từng làm sai; mỗi lượt tối đa {} câu. Làm đúng thì câu được gỡ khỏi danh sách.</span></button>",
            wc, TEST_SIZE
        );
    } else {
        h.push_str(
            "<div class=\"card wide disabled\" aria-disabled=\"true\"><b>Ôn câu làm sai</b>\
             <span>Chưa có câu sai nào. Làm một đề, các câu sai sẽ được gom vào đây.</span></div>",
        );
    }
    h.push_str("</div>");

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

fn option_list(q: &Question, chosen: Option<usize>, reveal: bool, clickable: bool, h: &mut String) {
    h.push_str("<ol class=\"opts\">");
    for (i, text) in q.options.iter().enumerate() {
        let mut cls = String::from("opt");
        if chosen == Some(i) {
            cls.push_str(" chosen");
        }
        if reveal {
            if i == q.answer {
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

fn quiz(app: &App, a: &Attempt, h: &mut String) {
    let i = a.current;
    let q = &app.bank[a.ids[i]];
    let chosen = a.answers[i];
    let practice = a.mode == Mode::Practice;
    let reveal = practice && chosen.is_some();

    let _ = write!(
        h,
        "<div class=\"qbar\"><div class=\"qbar-l\"><b>{}</b><span class=\"tag {}\">{}</span></div>\
         <div class=\"qbar-r\"><span class=\"prog\">Đã làm {}/{}</span>\
         <span class=\"timer{}\" title=\"{}\">⏱ <span id=\"timer\">{}</span></span></div></div>",
        esc(&a.title),
        if practice { "tag-p" } else { "tag-e" },
        a.mode.label(),
        a.answered(),
        a.len(),
        if practice { "" } else { " countdown" },
        if practice { "Thời gian đã làm" } else { "Thời gian còn lại" },
        app.timer_text()
    );
    let pct = a.answered() * 100 / a.len().max(1);
    let _ = write!(h, "<div class=\"bar\"><span style=\"width:{pct}%\"></span></div>");

    h.push_str("<div class=\"quiz\"><section class=\"qcard\">");
    let _ = write!(
        h,
        "<div class=\"qhead\"><span class=\"qno\">Câu {}/{}</span><span class=\"qsrc\">Câu số {} trong ngân hàng</span></div>\
         <p class=\"stem\">{}</p>",
        i + 1,
        a.len(),
        q.num,
        esc(&q.stem)
    );
    option_list(q, chosen, reveal, !(practice && chosen.is_some()), h);

    if reveal {
        let ok = chosen == Some(q.answer);
        if ok {
            h.push_str("<p class=\"fb ok\" role=\"status\">✓ Chính xác!</p>");
        } else {
            let _ = write!(
                h,
                "<p class=\"fb bad\" role=\"status\">✗ Chưa đúng. Đáp án đúng: <b>{}</b>. {}</p>",
                letter(q.answer),
                esc(&q.options[q.answer])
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

    // Bảng điều hướng câu
    h.push_str("<aside class=\"palette\"><div class=\"pal-title\">Danh sách câu</div><div class=\"pal\">");
    for j in 0..a.len() {
        let mut cls = String::from("pc");
        match (practice, a.answers[j]) {
            (_, None) => {}
            (true, Some(_)) => cls.push_str(if a.is_correct(j, &app.bank) == Some(true) { " ok" } else { " bad" }),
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

fn result(app: &App, a: &Attempt, h: &mut String) {
    let c = a.correct(&app.bank);
    let w = a.wrong(&app.bank);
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
         <div><b>{}</b><span>bỏ trống</span></div><div><b>{}</b><span>thời gian làm</span></div></div>\
         <div class=\"r-btns\">{}<button class=\"btn\" data-act=\"review:all\">Xem lại toàn bộ</button>\
         <button class=\"btn\" data-act=\"retry\">Làm lại đề này</button>\
         <button class=\"btn ghost\" data-act=\"home\">Về trang chủ</button></div></section>",
        esc(&a.title),
        s,
        msg,
        if a.timed_out { "<p class=\"r-note\">Hết giờ — bài đã được nộp tự động.</p>" } else { "" },
        c,
        w,
        blank,
        clock(a.elapsed_s(app.now_ms)),
        if w + blank > 0 {
            "<button class=\"btn primary\" data-act=\"review:wrong\">Xem câu sai &amp; bỏ trống</button>"
        } else {
            ""
        }
    );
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
        let st = a.is_correct(i, &app.bank);
        if only_wrong && st == Some(true) {
            continue;
        }
        shown += 1;
        let q = &app.bank[a.ids[i]];
        let (cls, label) = match st {
            Some(true) => ("ok", "Đúng"),
            Some(false) => ("bad", "Sai"),
            None => ("blank", "Bỏ trống"),
        };
        let _ = write!(
            h,
            "<article class=\"rcard {cls}\"><div class=\"qhead\"><span class=\"qno\">Câu {}</span>\
             <span class=\"qsrc\">#{} · <b>{}</b></span></div><p class=\"stem\">{}</p>",
            i + 1,
            q.num,
            label,
            esc(&q.stem)
        );
        option_list(q, a.answers[i], true, false, h);
        h.push_str("</article>");
    }
    if shown == 0 {
        h.push_str("<p class=\"muted center\">Không có câu sai nào. Tuyệt vời!</p>");
    }
    h.push_str("<div class=\"r-btns\"><button class=\"btn primary\" data-act=\"retry\">Làm lại đề này</button>\
                <button class=\"btn ghost\" data-act=\"home\">Về trang chủ</button></div>");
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
        assert_eq!(esc("<a href='x'>&\"</a>"), "&lt;a href=&#39;x&#39;&gt;&amp;&quot;&lt;/a&gt;");
        // 2026-12-07 08:14:00 UTC = 15:14 giờ Việt Nam
        assert_eq!(date_time(1_796_631_240_000.0, 420), "07/12/2026 15:14");
    }

    #[test]
    fn every_screen_renders() {
        let bank = parse_bank(crate::BANK_SRC).unwrap();
        let mut app = App::new(bank, Saved::default(), 0.0, 420);
        let home = render(&app);
        assert!(home.contains("Đề 14") && home.contains("Câu 640–689"));
        assert!(home.contains("Chưa có lượt làm bài nào"));
        app.dispatch("start:1", 1.0);
        let q = render(&app);
        assert!(q.contains("Câu 1/50") && q.contains("data-act=\"answer:3\""));
        app.dispatch("answer:0", 2.0);
        assert!(render(&app).contains("Chưa đúng"));
        app.dispatch("submit", 3.0);
        assert!(render(&app).contains("dialog"));
        app.dispatch("confirm_submit", 4.0);
        let r = render(&app);
        assert!(r.contains("/10 điểm") && r.contains("Xem câu sai"));
        app.dispatch("review:wrong", 5.0);
        let rv = render(&app);
        assert!(rv.contains("rcard bad") && rv.contains("rcard blank"));
        app.dispatch("home", 6.0);
        let h2 = render(&app);
        assert!(h2.contains("Ôn câu làm sai") && h2.contains("Lịch sử làm bài") && h2.contains("Cao nhất 0 đ"));
    }
}
