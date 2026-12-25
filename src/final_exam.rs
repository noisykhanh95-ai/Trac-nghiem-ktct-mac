//! Câu tự luận (Câu 36) của đề thi cuối kỳ và đáp án từ khóa.
//! Phần trắc nghiệm (35 câu) nằm trong `data/questions.txt` với `@nguon cuoi-ky`.
//! Đề cuối kỳ ngẫu nhiên bốc 35 câu từ ngân hàng chính theo số câu từng chương của ma trận (`MATRIX`).

/// Số câu trắc nghiệm, điểm mỗi câu và thời gian phần trắc nghiệm theo ma trận đề thi.
pub const MCQ_POINTS: usize = 2;
pub const FINAL_MINUTES: u64 = 40;
pub const ESSAY_POINTS: u32 = 30;
/// Số câu trắc nghiệm mỗi chương theo ma trận đề thi (CLO1: 3; CLO2: 8 + 9 + 4; CLO3: 5 + 6) = 35.
pub const MATRIX: [(u8, usize); 6] = [(1, 3), (2, 8), (3, 9), (4, 4), (5, 5), (6, 6)];

/// Một câu tự luận: đề bài, nguồn, đáp án từ khóa theo từng ý (ý, từ khóa cần đạt, điểm).
pub struct Essay {
    pub prompt: &'static str,
    pub source: &'static str,
    pub rubric: &'static [(&'static str, &'static str, u32)],
}

/// Ba câu tự luận lấy từ câu hỏi ôn tập cuối Chương 5 (mục 3.7 của ma trận). Câu 0 là câu của đề cuối kỳ cố định.
pub const ESSAYS: [Essay; 3] = [
    Essay {
        prompt: "Phân tích tính tất yếu khách quan của việc phát triển kinh tế thị trường định hướng xã hội chủ nghĩa ở Việt Nam. \
Từ đó, liên hệ trách nhiệm của bản thân sinh viên trong việc góp phần xây dựng và phát triển nền kinh tế thị trường \
định hướng xã hội chủ nghĩa ở nước ta hiện nay.",
        source: "Câu hỏi ôn tập số 1 cuối Chương 5; mục 3.7 của ma trận đề thi (30 điểm, 30 phút).",
        rubric: &[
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
            ("6. Hình thức trình bày", "bố cục rõ (mở bài – thân bài – kết luận) · lập luận chặt chẽ · có ví dụ thực tiễn Việt Nam", 2),
        ],
    },
    Essay {
        prompt: "Trình bày những đặc trưng của kinh tế thị trường định hướng xã hội chủ nghĩa ở Việt Nam. Phân tích những nhiệm vụ \
chủ yếu để hoàn thiện thể chế kinh tế thị trường định hướng xã hội chủ nghĩa ở Việt Nam. Liên hệ trách nhiệm của sinh viên.",
        source: "Câu hỏi ôn tập số 2 cuối Chương 5; mục 3.7 của ma trận đề thi (30 điểm, 30 phút).",
        rubric: &[
            (
                "1. Đặc trưng về mục tiêu",
                "phát triển lực lượng sản xuất · xây dựng cơ sở vật chất – kỹ thuật của CNXH · nâng cao đời sống nhân dân · \
                 dân giàu, nước mạnh, dân chủ, công bằng, văn minh · khác biệt về mục tiêu so với kinh tế thị trường TBCN",
                3,
            ),
            (
                "2. Đặc trưng về sở hữu và thành phần kinh tế",
                "sở hữu có nội dung kinh tế và nội dung pháp lý · nhiều hình thức sở hữu, nhiều thành phần kinh tế · kinh tế nhà nước \
                 giữ vai trò chủ đạo · kinh tế tư nhân là một động lực quan trọng · các thành phần bình đẳng, hợp tác, cạnh tranh \
                 cùng phát triển theo pháp luật",
                4,
            ),
            (
                "3. Đặc trưng về quan hệ quản lý",
                "Nhà nước pháp quyền XHCN của nhân dân, do nhân dân, vì nhân dân quản lý · Đảng Cộng sản Việt Nam lãnh đạo \
                 (cương lĩnh, đường lối, chủ trương) · nhân dân làm chủ, giám sát · công cụ: pháp luật, chiến lược, kế hoạch, \
                 quy hoạch, cơ chế chính sách",
                3,
            ),
            (
                "4. Đặc trưng về quan hệ phân phối",
                "phân phối công bằng các yếu tố sản xuất, cơ hội phát triển (đầu vào) · phân phối kết quả (đầu ra) theo kết quả lao \
                 động, hiệu quả kinh tế, mức đóng góp vốn và qua an sinh, phúc lợi xã hội · phân phối do quan hệ sở hữu quyết định · \
                 phân phối theo lao động và phúc lợi phản ánh định hướng XHCN",
                3,
            ),
            (
                "5. Đặc trưng gắn tăng trưởng kinh tế với công bằng xã hội",
                "tiến bộ, công bằng xã hội ngay trong từng chính sách, chiến lược, giai đoạn · vừa là điều kiện phát triển bền vững, \
                 vừa là mục tiêu · không cào bằng, không bình quân chia đều",
                2,
            ),
            (
                "6. Hoàn thiện thể chế: lý do và nội dung",
                "thể chế kinh tế là hệ thống quy tắc, luật pháp, bộ máy quản lý, cơ chế vận hành · lý do: thể chế chưa đồng bộ, \
                 chưa đầy đủ, kém hiệu lực, thiếu các yếu tố thị trường và loại thị trường · nội dung: hoàn thiện thể chế về sở hữu, \
                 phát triển các thành phần kinh tế, loại hình doanh nghiệp (thể chế hóa quyền tài sản, một chế độ pháp lý chung) · \
                 phát triển đồng bộ các yếu tố thị trường và các loại thị trường · gắn tăng trưởng với tiến bộ, công bằng xã hội và \
                 thúc đẩy hội nhập quốc tế · nâng cao năng lực lãnh đạo của Đảng, vai trò Nhà nước, quyền làm chủ của nhân dân",
                9,
            ),
            (
                "7. Liên hệ trách nhiệm của sinh viên",
                "tìm hiểu, chấp hành pháp luật kinh tế · học tập nâng cao chất lượng sức lao động · kinh doanh, khởi nghiệp đúng \
                 pháp luật, cạnh tranh lành mạnh · tham gia góp ý, giám sát chính sách · phê phán quan điểm phủ nhận định hướng XHCN \
                 (nêu ít nhất 3 việc làm cụ thể, có giải thích)",
                4,
            ),
            ("8. Hình thức trình bày", "bố cục rõ · lập luận chặt chẽ · có ví dụ thực tiễn Việt Nam", 2),
        ],
    },
    Essay {
        prompt: "Trình bày khái niệm, vai trò của lợi ích kinh tế và các nhân tố ảnh hưởng đến quan hệ lợi ích kinh tế. Phân tích vai \
trò của Nhà nước trong việc bảo đảm hài hòa các quan hệ lợi ích kinh tế. Liên hệ: sinh viên cần làm gì để bảo vệ lợi ích hợp \
pháp của mình khi tham gia các hoạt động kinh tế – xã hội?",
        source: "Câu hỏi ôn tập số 3 và vấn đề thảo luận số 2 cuối Chương 5; mục 3.7 của ma trận đề thi (30 điểm, 30 phút).",
        rubric: &[
            (
                "1. Khái niệm, bản chất, biểu hiện của lợi ích kinh tế",
                "lợi ích vật chất, thu được khi thực hiện hoạt động kinh tế · lợi ích vật chất giữ vai trò quyết định xuyên suốt · \
                 bản chất: phản ánh mục đích, động cơ của quan hệ giữa các chủ thể trong sản xuất xã hội · biểu hiện: chủ doanh nghiệp \
                 là lợi nhuận, người lao động là thu nhập (tiền công)",
                4,
            ),
            (
                "2. Vai trò của lợi ích kinh tế",
                "động lực trực tiếp của các chủ thể và hoạt động kinh tế – xã hội · cơ sở thúc đẩy sự phát triển các lợi ích khác \
                 (chính trị, văn hóa, xã hội) · chỉ phát huy vai trò khi có sự thống nhất, đồng thuận giữa các lợi ích",
                4,
            ),
            (
                "3. Quan hệ lợi ích kinh tế: thống nhất và mâu thuẫn",
                "tương tác giữa con người, cộng đồng, tổ chức nhằm xác lập lợi ích kinh tế · thống nhất: chủ thể này là bộ phận của \
                 chủ thể khác, lợi ích bên này thực hiện thì bên kia cũng được thực hiện · mâu thuẫn: các chủ thể theo đuổi lợi ích \
                 riêng khác nhau · mâu thuẫn lợi ích là cội nguồn của xung đột xã hội · lợi ích cá nhân là cơ sở, nền tảng",
                4,
            ),
            (
                "4. Nhân tố ảnh hưởng đến quan hệ lợi ích kinh tế",
                "trình độ phát triển của lực lượng sản xuất · địa vị của chủ thể trong hệ thống quan hệ sản xuất (trước hết là \
                 quan hệ sở hữu) · chính sách phân phối thu nhập của nhà nước · hội nhập kinh tế quốc tế",
                4,
            ),
            (
                "5. Vai trò của Nhà nước bảo đảm hài hòa lợi ích",
                "bảo vệ lợi ích hợp pháp, tạo môi trường thuận lợi (giữ vững ổn định chính trị, pháp luật, kết cấu hạ tầng) · \
                 điều hòa lợi ích cá nhân – doanh nghiệp – xã hội (chính sách phân phối thu nhập) · kiểm soát, ngăn ngừa quan hệ \
                 lợi ích tiêu cực, chống \"lợi ích nhóm\", công bằng phân phối (theo mức độ và theo chức năng) · giải quyết mâu \
                 thuẫn: có sự tham gia của các bên, có nhân nhượng, đặt lợi ích đất nước lên trên hết",
                8,
            ),
            (
                "6. Liên hệ: sinh viên bảo vệ lợi ích hợp pháp",
                "tìm hiểu pháp luật (lao động, hợp đồng, bảo vệ người tiêu dùng) · ký hợp đồng rõ ràng khi đi làm thêm, thực tập · \
                 dùng kênh hợp pháp khi bị xâm phạm (công đoàn, khiếu nại, cơ quan chức năng) · không xâm phạm lợi ích người khác, \
                 thực hiện nghĩa vụ công dân (nêu ít nhất 3 việc làm cụ thể, có giải thích)",
                4,
            ),
            ("7. Hình thức trình bày", "bố cục rõ · lập luận chặt chẽ · có ví dụ thực tiễn Việt Nam", 2),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rubric_totals_30() {
        for e in &ESSAYS {
            assert_eq!(e.rubric.iter().map(|r| r.2).sum::<u32>(), ESSAY_POINTS, "{}", e.source);
        }
    }
}
