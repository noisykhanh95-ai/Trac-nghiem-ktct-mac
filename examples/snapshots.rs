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
    for (code, n) in [("t1", 16), ("c3", 11)] {
        app.dispatch(&format!("start:{code}"), t0);
        for i in 0..20 {
            let it = app.attempt.as_ref().unwrap().items[i].clone();
            let pick = if i < n { it.answer } else { (it.answer + 1) % it.options.len() };
            app.dispatch(&format!("goto:{i}"), t0);
            app.dispatch(&format!("answer:{pick}"), t0);
        }
        app.dispatch("submit", t0 + 1_500_000.0);
    }
    app.dispatch("home", t0);
    save("home", &app);
    app.dispatch("start:t2", t0);
    // tìm một câu có phương án "Cả ..." để xem
    let idx = (0..50).find(|&i| app.attempt.as_ref().unwrap().items[i].options.iter().any(|o| o.starts_with("Cả "))).unwrap_or(0);
    app.dispatch(&format!("goto:{idx}"), t0);
    let it = app.attempt.as_ref().unwrap().items[idx].clone();
    app.dispatch(&format!("answer:{}", (it.answer + 1) % it.options.len()), t0 + 65_000.0);
    app.tick(t0 + 125_000.0);
    save("practice", &app);
    app.dispatch("home", t0);
    app.dispatch("start:q88", t0);
    for i in 0..4 { app.dispatch(&format!("goto:{i}"), t0); app.dispatch("answer:1", t0); }
    app.tick(t0 + 254_000.0);
    save("exam", &app);
    app.dispatch("submit", t0 + 754_000.0);
    save("confirm", &app);
    app.dispatch("confirm_submit", t0 + 754_000.0);
    save("result", &app);
    app.dispatch("review:wrong", t0);
    save("review", &app);
    app.dispatch("home", t0);
    app.dispatch("start:ck", t0);
    for i in 0..30 { let it = app.attempt.as_ref().unwrap().items[i].clone(); app.dispatch(&format!("goto:{i}"), t0); app.dispatch(&format!("answer:{}", if i % 5 == 0 { (it.answer + 1) % 4 } else { it.answer }), t0); }
    app.dispatch("submit", t0 + 1_900_000.0);
    app.dispatch("confirm_submit", t0 + 1_900_000.0);
    save("final", &app);
    app.dispatch("home", t0);
    save("home2", &app);
}
