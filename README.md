# Trac-nghiem-ktct-mac

Ứng dụng web **tự luyện đề trắc nghiệm Kinh tế chính trị Mác – Lênin**, viết bằng **Rust** và chạy trên trình duyệt qua **WebAssembly**.

👉 **Dùng ngay:** https://noisykhanh95-ai.github.io/Trac-nghiem-ktct-mac/

## Tính năng

- **999 câu hỏi** sắp theo **6 chương** của giáo trình Kinh tế chính trị Mác – Lênin (Bộ GD&ĐT, 2021):
  689 câu từ bộ “689 câu KTCT” có đáp án khoanh sẵn + 310 câu soạn bổ sung từ tài liệu tóm tắt môn học
  (trong đó 50 câu tính toán c, v, m, m', p', lợi tức, địa tô, lượng tiền lưu thông… có đáp án tính bằng code).
- **Đề tự luyện** (mỗi đề 20 câu, gồm từ 2 chương trở lên, số câu chia đều cho các chương):
  Ch.1+2, Ch.2+3, Ch.3+4, Ch.4+5, Ch.5+6, Ch.4–6, Tổng hợp Ch.1–6.
- **Đề thi cuối kỳ** soạn theo ma trận đề thi và đề mẫu: 35 câu trắc nghiệm (2 điểm/câu) — làm *thi thật* (40 phút, nộp mới xem đáp án)
  hoặc *luyện tập* (xem đáp án ngay); sau khi nộp có câu tự luận 30 điểm (câu hỏi ôn tập 1 cuối Chương 5) kèm đáp án từ khóa.
- **Đề cuối kỳ ngẫu nhiên theo ma trận**: mỗi lần bốc 35 câu mới từ ngân hàng 999 câu đúng số câu từng chương của ma trận
  (Ch.1: 3 · Ch.2: 8 · Ch.3: 9 · Ch.4: 4 · Ch.5: 5 · Ch.6: 6), luôn có 1 bài toán; câu tự luận đổi ngẫu nhiên giữa 3 câu hỏi ôn tập Chương 5, mỗi câu có đáp án từ khóa.
- **Ôn luyện kiểm tra giữa kỳ (Ch.1–3)**, có đồng hồ đếm ngược (đề nhanh: chọn xong thấy ngay đáp án đúng):
  - **Đề nhanh ngẫu nhiên**: 10 câu · 10 phút, chia đều Ch.1–3 (lấy cả ngân hàng chính và bộ 88 câu), mỗi lần bấm là một đề mới.
  - **Đề nhanh từ bộ 88 câu**: 10 câu · 10 phút, bốc ngẫu nhiên trong bộ 88 câu.
  - **Kiểm tra giữa kỳ**: 20 câu · 20 phút.
- **Bộ 88 câu ôn giữa kỳ** (file “68 câu hỏi Kinh tế CT”: phần Ch.1 20 câu + phần Ch.2–3 68 câu) là bộ đề riêng:
  làm toàn bộ, chỉ phần Ch.1 hoặc chỉ phần Ch.2–3; luôn ở chế độ **luyện tập** (chọn xong thấy ngay đáp án đúng); câu và đáp án xáo trộn mỗi lần làm.
  Bộ này không trộn vào đề theo chương / đề tự luyện.
- **Luyện theo chương**: mỗi lượt 20 câu của một chương.
- **Xáo trộn mỗi lần làm**: bốc câu ngẫu nhiên, đảo thứ tự câu và thứ tự đáp án. Phương án dạng
  “Cả a và c” được giữ vị trí và tự đổi chữ cái cho khớp với thứ tự mới.
- **Ôn câu làm sai**: tự gom các câu từng làm sai; làm đúng thì câu được gỡ khỏi danh sách.
- Hai chế độ **Luyện tập** (thấy đáp án ngay) và **Thi thử** (20 phút cho đề 20 câu, chấm khi nộp).
- Chấm **thang điểm 10**, bảng kết quả **theo chương** (Tốt / Khá / Cần ôn), lịch sử và điểm cao nhất lưu trên trình duyệt.

## Cấu trúc

```
data/questions.txt   Ngân hàng câu hỏi (văn bản thuần, dễ sửa)
src/bank.rs          Đọc & kiểm tra ngân hàng câu hỏi
src/quiz.rs          Trạng thái ứng dụng: tạo đề theo chương, làm bài, chấm điểm, hẹn giờ
src/shuffle.rs       Xáo trộn phương án (giữ đúng các phương án “Cả a và c”)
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
@chuong 3 Giá trị thặng dư trong nền kinh tế thị trường
@nguon bo-sung
Câu 1000. Nội dung câu hỏi?
a. Phương án a
*b. Phương án đúng (đánh dấu * ở đầu dòng)
c. Phương án c
d. Phương án d
```

Các câu cách nhau bởi một dòng trống. Lệnh `cargo test` sẽ báo lỗi nếu câu nào thiếu đáp án hoặc sai định dạng.

## Nguồn câu hỏi

689 câu lấy từ tài liệu “KTCT 689 câu (đã khoanh đáp án)” — tài liệu gốc ghi rõ đây là câu hỏi theo **chương trình KTCT cũ**; các câu này đã được xếp vào chương gần nhất của giáo trình mới. 310 câu còn lại (đánh dấu “Bổ sung” trong ứng dụng) được soạn dựa trên tài liệu tóm tắt môn học theo giáo trình Bộ GD&ĐT (2021). Bộ 88 câu lấy từ file “68 câu hỏi Kinh tế CT” (đáp án theo chữ in đậm; đã sửa lỗi chính tả và sửa đáp án phần Ch.2–3 câu 63 thành “TSX giản đơn và TSX mở rộng”). Hãy đối chiếu giáo trình khi thấy đáp án nào đáng ngờ.
