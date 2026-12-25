//! Câu tự luận (Câu 36) của đề thi cuối kỳ và đáp án từ khóa.
//! Phần trắc nghiệm (35 câu) nằm trong `data/questions.txt` với `@nguon cuoi-ky`.

/// Số câu trắc nghiệm, điểm mỗi câu và thời gian phần trắc nghiệm theo ma trận đề thi.
pub const MCQ_POINTS: usize = 2;
pub const FINAL_MINUTES: u64 = 40;
pub const ESSAY_POINTS: u32 = 30;

pub const ESSAY_PROMPT: &str = "Phân tích tính tất yếu khách quan của việc phát triển kinh tế thị trường định hướng xã hội chủ nghĩa ở Việt Nam. \
Từ đó, liên hệ trách nhiệm của bản thân sinh viên trong việc góp phần xây dựng và phát triển nền kinh tế thị trường \
định hướng xã hội chủ nghĩa ở nước ta hiện nay.";

pub const ESSAY_SOURCE: &str = "Câu hỏi ôn tập số 1 cuối Chương 5; mục 3.7 của ma trận đề thi (30 điểm, 30 phút).";

/// (Ý, từ khóa cần đạt, điểm)
pub const ESSAY_RUBRIC: [(&str, &str, u32); 6] = [
    (
        "1. Khái niệm kinh tế thị trường định hướng XHCN",
        "vận hành theo các quy luật của thị trường · hướng tới dân giàu, nước mạnh, dân chủ, công bằng, văn minh · \
         có sự điều tiết của Nhà nước · Đảng Cộng sản Việt Nam lãnh đạo · vừa có đặc trưng chung của kinh tế thị trường, \
         vừa có đặc trưng riêng của Việt Nam",
        3,
    ),
    (
        "2. Tất yếu thứ nhất: phù hợp xu hướng phát triển khách quan",
        "kinh tế thị trường là kinh tế hàng hóa phát triển ở trình độ cao · đủ điều kiện thì kinh tế hàng hóa tự hình thành, \
         đạt tới kinh tế thị trường là tính quy luật · điều kiện ra đời (phân công lao động xã hội; tách biệt kinh tế giữa \
         các chủ thể) đang tồn tại khách quan ở Việt Nam · phù hợp xu thế thời đại và đặc điểm phát triển của dân tộc · \
         không mâu thuẫn với tiến trình đi lên CNXH",
        7,
    ),
    (
        "3. Tất yếu thứ hai: tính ưu việt của kinh tế thị trường",
        "phương thức phân bổ nguồn lực hiệu quả · động lực thúc đẩy lực lượng sản xuất phát triển nhanh · kích thích tiến bộ \
         kỹ thuật – công nghệ, nâng cao năng suất lao động, chất lượng sản phẩm, hạ giá thành · không mâu thuẫn với mục tiêu \
         của CNXH · kinh tế thị trường có khuyết tật (khủng hoảng, phân hóa giàu nghèo, ô nhiễm môi trường) nên cần Nhà nước \
         điều tiết, định hướng XHCN",
        7,
    ),
    (
        "4. Tất yếu thứ ba: phù hợp nguyện vọng của nhân dân",
        "dân giàu, nước mạnh, dân chủ, công bằng, văn minh là khát vọng của nhân dân Việt Nam · kinh tế thị trường là phương \
         tiện để thực hiện mục tiêu đó · phát triển kinh tế thị trường gắn với tiến bộ và công bằng xã hội",
        5,
    ),
    (
        "5. Liên hệ trách nhiệm của sinh viên",
        "học tập, rèn luyện, nâng cao chất lượng sức lao động (lao động phức tạp, kỹ năng số, ngoại ngữ) · tìm hiểu, chấp hành \
         chủ trương của Đảng, pháp luật của Nhà nước về kinh tế · tinh thần đổi mới sáng tạo, khởi nghiệp, cạnh tranh lành \
         mạnh · tiêu dùng có trách nhiệm, ưu tiên hàng Việt, không tiếp tay hàng giả, gian lận thương mại · đấu tranh với \
         quan điểm sai trái cho rằng kinh tế thị trường không thể đi cùng CNXH (nêu ít nhất 3 việc làm cụ thể, có giải thích)",
        6,
    ),
    (
        "6. Hình thức trình bày",
        "bố cục rõ (mở bài – thân bài – kết luận) · lập luận chặt chẽ · có ví dụ thực tiễn Việt Nam",
        2,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rubric_totals_30() {
        assert_eq!(ESSAY_RUBRIC.iter().map(|r| r.2).sum::<u32>(), ESSAY_POINTS);
    }
}
