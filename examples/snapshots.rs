//! Sinh ảnh chụp HTML tĩnh của các màn hình (dùng để xem trước giao diện khi phát triển).
//! Chạy: cargo run --example snapshots -- <thư_mục_ra>
use trac_nghiem_ktct_mac::{bank::parse_bank, quiz::App, storage::Saved, view::render, BANK_SRC};

fn page(body: &str) -> String {
    format!("<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><link rel=\"stylesheet\" href=\"style.css\"></head><body><div id=\"app\">{body}</div></body></html>")
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "snapshots".into());
    std::fs::create_dir_all(&out).unwrap();
    let save = |name: &str, app: &App| std::fs::write(format!("{out}/{name}.html"), page(&render(app))).unwrap();
    let t0 = 1_796_631_240_000.0;
    let mut app = App::new(parse_bank(BANK_SRC).unwrap(), Saved::default(), t0, 420);
    // tạo chút lịch sử
    for (k, n) in [(1, 41), (2, 28)] {
        app.dispatch(&format!("start:{k}"), t0);
        for i in 0..n { let a = app.bank[app.attempt.as_ref().unwrap().ids[i]].answer; app.dispatch(&format!("goto:{i}"), t0); app.dispatch(&format!("answer:{a}"), t0); }
        for i in n..50 { app.dispatch(&format!("goto:{i}"), t0); app.dispatch("answer:0", t0); }
        app.dispatch("submit", t0 + 1_500_000.0);
        app.dispatch("confirm_submit", t0 + 1_500_000.0);
    }
    app.dispatch("home", t0);
    save("home", &app);
    app.dispatch("start:3", t0);
    app.dispatch("answer:0", t0 + 1000.0);
    app.dispatch("next", t0); app.dispatch("next", t0);
    let a = app.bank[app.attempt.as_ref().unwrap().ids[2]].answer;
    app.dispatch(&format!("answer:{}", (a + 1) % 4), t0 + 65_000.0);
    app.tick(t0 + 125_000.0);
    save("practice", &app);
    app.dispatch("home", t0);
    app.dispatch("mode:e", t0);
    app.dispatch("start:random", t0);
    for i in 0..7 { app.dispatch(&format!("goto:{i}"), t0); app.dispatch("answer:1", t0); }
    app.tick(t0 + 754_000.0);
    save("exam", &app);
    app.dispatch("submit", t0 + 754_000.0);
    save("confirm", &app);
    app.dispatch("confirm_submit", t0 + 754_000.0);
    save("result", &app);
    app.dispatch("review:wrong", t0);
    save("review", &app);
}
