# Trac-nghiem-ktct-mac

Ứng dụng web **tự luyện đề trắc nghiệm Kinh tế chính trị Mác – Lênin**, viết bằng **Rust** và chạy trên trình duyệt qua **WebAssembly**.

👉 **Dùng ngay:** https://noisykhanh95-ai.github.io/Trac-nghiem-ktct-mac/

## Tính năng

- **689 câu hỏi** có đáp án, chia thành **14 đề cố định, mỗi đề 50 câu** (Đề 14 lấy câu 640–689 để đủ 50 câu).
- **Đề ngẫu nhiên**: bốc 50 câu bất kỳ từ toàn bộ ngân hàng, mỗi lần một đề khác.
- **Ôn câu làm sai**: tự gom các câu bạn từng làm sai; làm đúng thì câu được gỡ khỏi danh sách.
- Hai chế độ:
  - **Luyện tập**: chọn xong thấy ngay đúng/sai và đáp án đúng.
  - **Thi thử**: 60 phút cho 50 câu, được đổi đáp án, chấm điểm khi nộp hoặc khi hết giờ.
- Chấm **thang điểm 10**, xem lại toàn bộ bài hoặc chỉ các câu sai/bỏ trống.
- Lưu **lịch sử làm bài** và **điểm cao nhất từng đề** ngay trên trình duyệt (localStorage), không cần tài khoản.
- Phím tắt: `1`–`4` hoặc `a`–`d` để chọn, `←` `→` để chuyển câu. Dùng tốt trên điện thoại.

## Cấu trúc

```
data/questions.txt   Ngân hàng câu hỏi (văn bản thuần, dễ sửa)
src/bank.rs          Đọc & kiểm tra ngân hàng câu hỏi
src/quiz.rs          Trạng thái ứng dụng: tạo đề, làm bài, chấm điểm, hẹn giờ
src/storage.rs       Lưu/đọc lịch sử, điểm cao nhất, danh sách câu sai
src/view.rs          Sinh giao diện HTML
src/rng.rs           Bộ sinh số ngẫu nhiên (SplitMix64)
src/lib.rs           Các hàm xuất ra WebAssembly
web/                 index.html, style.css và main.js (lớp keo ~100 dòng chuyển sự kiện vào Rust)
```

Không dùng crate ngoài: toàn bộ logic và giao diện do Rust tạo ra, JavaScript chỉ nạp `app.wasm`, chuyển thao tác click/phím vào Rust và gắn HTML lên trang.

## Chạy trên máy

```bash
rustup target add wasm32-unknown-unknown
cargo test                                   # kiểm thử
cargo build --release --lib --target wasm32-unknown-unknown
mkdir -p dist && cp web/* dist/
cp target/wasm32-unknown-unknown/release/trac_nghiem_ktct_mac.wasm dist/app.wasm
python3 -m http.server -d dist 8080          # mở http://localhost:8080
```

Mỗi lần đẩy lên nhánh `main`, GitHub Actions tự kiểm thử, biên dịch và triển khai lên GitHub Pages.

## Sửa hoặc thêm câu hỏi

Mở `data/questions.txt`. Mỗi câu có dạng:

```
Câu 690. Nội dung câu hỏi?
a. Phương án a
*b. Phương án đúng (đánh dấu * ở đầu dòng)
c. Phương án c
d. Phương án d
```

Các câu cách nhau bởi một dòng trống. Lệnh `cargo test` sẽ báo lỗi nếu câu nào thiếu đáp án hoặc sai định dạng.

## Nguồn câu hỏi

Câu hỏi và đáp án lấy từ tài liệu “KTCT 689 câu (đã khoanh đáp án)”. Tài liệu gốc ghi rõ đây là hệ thống câu hỏi theo **chương trình KTCT cũ**, đáp ứng khoảng 60% kiến thức — hãy dùng song song với giáo trình Kinh tế chính trị Mác – Lênin hiện hành của Bộ GD&ĐT, và đối chiếu giáo trình khi thấy đáp án nào đáng ngờ.
