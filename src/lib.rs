//! Trắc nghiệm KTCT Mác – Lênin: ứng dụng tự luyện đề viết bằng Rust, biên dịch sang WebAssembly.
//!
//! Toàn bộ dữ liệu, logic chấm điểm và giao diện (chuỗi HTML) nằm trong Rust.
//! Lớp JavaScript (`web/main.js`) chỉ chuyển sự kiện vào và gắn HTML ra trang.

pub mod bank;
pub mod final_exam;
pub mod quiz;
pub mod rng;
pub mod shuffle;
pub mod storage;
pub mod view;

use std::cell::RefCell;

/// Ngân hàng câu hỏi được nhúng thẳng vào tệp .wasm khi biên dịch.
pub const BANK_SRC: &str = include_str!("../data/questions.txt");

thread_local! {
    static APP: RefCell<Option<quiz::App>> = const { RefCell::new(None) };
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn set_out(s: String) {
    OUT.with(|o| *o.borrow_mut() = s);
}

fn with_app<R>(f: impl FnOnce(&mut quiz::App) -> R, default: R) -> R {
    APP.with(|a| match a.borrow_mut().as_mut() {
        Some(app) => f(app),
        None => default,
    })
}

/// Cấp phát vùng nhớ để JS ghi chuỗi UTF-8 vào. Rust sẽ tự giải phóng khi nhận chuỗi.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let b = vec![0u8; len].into_boxed_slice();
    Box::into_raw(b) as *mut u8
}

/// # Safety
/// `ptr` phải là con trỏ do `alloc(len)` trả về và chưa được dùng lại.
unsafe fn take_string(ptr: *mut u8, len: usize) -> String {
    let b: Box<[u8]> = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
    String::from_utf8_lossy(&b).into_owned()
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// Khởi tạo ứng dụng với dữ liệu đã lưu. Trả về số câu hỏi (0 nếu ngân hàng lỗi).
///
/// # Safety
/// `ptr`/`len` phải đến từ `alloc`.
#[no_mangle]
pub unsafe extern "C" fn app_init(ptr: *mut u8, len: usize, now_ms: f64, tz_offset_min: f64) -> u32 {
    let saved = storage::Saved::parse(&take_string(ptr, len));
    match bank::parse_bank(BANK_SRC) {
        Ok(b) => {
            let n = b.len() as u32;
            let app = quiz::App::new(b, saved, now_ms, tz_offset_min as i64);
            APP.with(|a| *a.borrow_mut() = Some(app));
            n
        }
        Err(e) => {
            set_out(e);
            0
        }
    }
}

/// Xử lý một thao tác. Trả về 0 (không đổi), 1 (vẽ lại), 3 (vẽ lại và cuộn lên đầu).
///
/// # Safety
/// `ptr`/`len` phải đến từ `alloc`.
#[no_mangle]
pub unsafe extern "C" fn app_dispatch(ptr: *mut u8, len: usize, now_ms: f64) -> u32 {
    let action = take_string(ptr, len);
    with_app(|app| app.dispatch(&action, now_ms), 0)
}

/// Ghi giao diện hiện tại (HTML) vào bộ đệm OUT.
#[no_mangle]
pub extern "C" fn app_view() {
    let html = with_app(|app| view::render(app), String::new());
    set_out(html);
}

/// Nếu dữ liệu cần lưu đã thay đổi: ghi vào OUT và trả về 1.
#[no_mangle]
pub extern "C" fn app_storage() -> u32 {
    match with_app(|app| app.take_saved_dirty().then(|| app.saved.serialize()), None) {
        Some(s) => {
            set_out(s);
            1
        }
        None => 0,
    }
}

/// Gọi mỗi giây. 0 = không có bài đang làm, 1 = cập nhật đồng hồ, 2 = hết giờ, cần vẽ lại.
#[no_mangle]
pub extern "C" fn app_tick(now_ms: f64) -> u32 {
    with_app(|app| app.tick(now_ms), 0)
}

/// Ghi chuỗi đồng hồ "mm:ss" vào OUT.
#[no_mangle]
pub extern "C" fn app_timer_text() {
    let t = with_app(|app| app.timer_text(), String::new());
    set_out(t);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(s: &str) -> (*mut u8, usize) {
        let p = alloc(s.len());
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
        (p, s.len())
    }

    fn out() -> String {
        unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(out_ptr(), out_len())).into_owned() }
    }

    #[test]
    fn ffi_roundtrip() {
        let (p, l) = send("");
        assert!(unsafe { app_init(p, l, 0.0, 420.0) } >= 999);
        app_view();
        assert!(out().contains("Tự luyện đề"));
        let (p, l) = send("start:t3");
        assert_eq!(unsafe { app_dispatch(p, l, 10.0) }, quiz::RENDER_TOP);
        assert_eq!(app_tick(1_010.0), 1);
        app_timer_text();
        assert_eq!(out(), "00:01");
        let (p, l) = send("confirm_submit");
        unsafe { app_dispatch(p, l, 20.0) };
        assert_eq!(app_storage(), 1);
        assert!(out().starts_with("ktct-v2"));
        assert_eq!(app_storage(), 0);
    }
}
