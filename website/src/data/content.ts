export const REPO = 'https://github.com/scoppy9201/MiuDesk'
export const RELEASES = `${REPO}/releases`

export const stateLabels = [
    'Đang đứng ngó',
    'Đang đi theo bạn',
    'Đang chạy vù vù',
    'Ngồi chờ bạn',
    'Ngủ khò khò',
    'Giật cả mình!',
    'Ngáp một cái thật dài',
    'Đang liếm chân rửa mặt',
    'Phục xuống, ngoáy mông rình…',
    'Vồ!',
    'Được vuốt ve, gừ gừ',
    'Vả cho một cái!',
    'Nằm ngửa giơ bốn chân',
    'Đang bị xách đi',
    'Chóng mặt quá…',
    'Vươn vai một cái cho đã',
    'Đang chơi đồ chơi',
    'Đang ăn vặt',
    'Chạy vòng vòng quanh bạn',
    'Nhảy cẫng vì vui quá!',
    'Đứng hai chân ngó nghiêng',
    'Đuổi theo đuôi mình!',
    'Nhồi bột, gừ gừ…',
    'Rửa mặt cho sạch',
    'Gãi lưng đã quá',
    'Nghe ngóng gì đó…',
]

/** Món ăn vặt theo loài, thứ tự khớp `Food::ALL` (miu_food): nút cho ăn và dòng trạng thái. */
export const foods = [
    { feed: 'Cho ăn cà rốt', eating: 'Gặm cà rốt rộp rộp' },
    { feed: 'Cho ăn cá khô', eating: 'Nhai cá khô nhóp nhép' },
    { feed: 'Cho gặm xương', eating: 'Gặm xương rộp rộp' },
    { feed: 'Cho ăn mật ong', eating: 'Liếm mật ong chùn chụt' },
    { feed: 'Cho nhai tre', eating: 'Nhai tre rắc rắc' },
    { feed: 'Cho ăn quả mọng', eating: 'Ăn quả mọng ngọt lịm' },
]

export const toys = [
    { kind: 1, label: 'Cuộn len' },
    { kind: 2, label: 'Chuột' },
    { kind: 3, label: 'Lông vũ' },
    { kind: 4, label: 'Cá bông' },
    { kind: 5, label: 'Bất ngờ' },
    { kind: 0, label: 'Không' },
]

export const suggestedNames = ['Miu', 'Mun', 'Bơ', 'Mochi', 'Tiêu', 'Xíu', 'Sữa', 'Đậu', 'Bông', 'Mít']

export const DOCS = `${import.meta.env.BASE_URL}docs`

export const stats = [
    { value: '15', label: 'nhân vật' },
    { value: '7', label: 'loài' },
    { value: '15', label: 'hành vi' },
    { value: '4', label: 'phụ kiện' },
]

/** Nhân vật dựng sẵn, cùng thứ tự với `crates/miu-render/src/roster.rs`. */
export const characters = [
    { name: 'Miu', species: 'Mèo' },
    { name: 'Mun', species: 'Mèo' },
    { name: 'Tiêu', species: 'Mèo' },
    { name: 'Bông', species: 'Mèo' },
    { name: 'Sữa', species: 'Mèo' },
    { name: 'Khói', species: 'Mèo' },
    { name: 'Cam Cam', species: 'Cáo' },
    { name: 'Bánh Bao', species: 'Thỏ' },
    { name: 'Gấu Mật', species: 'Gấu' },
    { name: 'Lu Lu', species: 'Cún' },
    { name: 'Trúc', species: 'Gấu trúc' },
    { name: 'Hổ Con', species: 'Hổ con' },
    { name: 'Sô Cô La', species: 'Cún' },
    { name: 'Tuyết', species: 'Cáo' },
    { name: 'Hạt Dẻ', species: 'Thỏ' },
    { name: 'Âm Dương', species: 'Mèo' },
    { name: 'Bánh Mì', species: 'Cún' },
    { name: 'Su Su', species: 'Chuột hamster' },
    { name: 'Mây', species: 'Mèo' },
    { name: 'Gừng', species: 'Mèo' },
    { name: 'Mực', species: 'Mèo' },
    { name: 'Kem Dâu', species: 'Mèo' },
    { name: 'Ú', species: 'Mèo' },
    { name: 'Sương', species: 'Mèo' },
    { name: 'Mặt Nạ', species: 'Gấu mèo' },
    { name: 'Lém', species: 'Gấu mèo' },
    { name: 'Lửa', species: 'Gấu trúc đỏ' },
    { name: 'Táo Đỏ', species: 'Gấu trúc đỏ' },
    { name: 'Chít', species: 'Chuột nhắt' },
    { name: 'Phô Mai', species: 'Chuột nhắt' },
    { name: 'Be Be', species: 'Dê con' },
    { name: 'Cỏ Non', species: 'Dê con' },
    { name: 'Ngọc', species: 'Rồng con' },
    { name: 'Than', species: 'Rồng con' },
    { name: 'Băng', species: 'Gấu' },
    { name: 'Nhọ', species: 'Cún' },
    { name: 'Bắp', species: 'Chuột hamster' },
    { name: 'Bạch Hổ', species: 'Hổ con' },
    { name: 'Noel', species: 'Mèo' },
    { name: 'Tuần Lộc', species: 'Cún' },
    { name: 'Bông Tuyết', species: 'Gấu' },
    { name: 'Rồng Tết', species: 'Rồng con' },
    { name: 'Thỏ Ngọc', species: 'Thỏ' },
    { name: 'Ma Lem', species: 'Mèo' },
    { name: 'Tim', species: 'Mèo' },
    { name: 'Xuân', species: 'Cáo' },
]

/** Vài tên tự do, mỗi tên sinh một chú mèo riêng. */
export const galleryNames = [
    'Bơ', 'Mochi', 'Xíu', 'Đậu', 'Mít', 'Na', 'Kem', 'Cốm', 'Khoai', 'Sóc', 'Chanh', 'Gạo',
]

export const behaviors = [
    { kind: 1, title: 'Đi theo', body: 'Rê chuột chậm, mèo thong thả bước theo, đuôi đung đưa.' },
    { kind: 2, title: 'Chạy', body: 'Kéo chuột một mạch, mèo phi nước đại, thân đổ về phía trước.' },
    { kind: 3, title: 'Ngồi chờ', body: 'Dừng tay vài giây, mèo ngồi xuống và ngước nhìn con trỏ.' },
    { kind: 6, title: 'Ngáp', body: 'Ngồi lâu là buồn ngủ: há miệng ngáp một cái thật dài.' },
    { kind: 7, title: 'Liếm chân', body: 'Lúc rảnh rỗi, mèo giơ chân lên liếm rồi rửa mặt.' },
    { kind: 8, title: 'Rình', body: 'Rê chuột lắc lư sát bên, mèo phục xuống, ngoáy mông.' },
    { kind: 9, title: 'Vồ', body: 'Rình đủ lâu là bật lên vồ con trỏ, kêu “mrrp”.' },
    { kind: 5, title: 'Giật mình', body: 'Bấm trúng mèo là dựng lông, nảy người, kêu “mew”.' },
    { kind: 4, title: 'Ngủ', body: 'Bạn đi vắng, mèo cuộn tròn ngủ và gừ gừ khe khẽ.' },
    { kind: 0, title: 'Đứng ngó', body: 'Thức dậy là đứng ngó quanh, chờ bạn quay lại.' },
]

export const quickstart = [
    {
        id: 'download',
        label: 'Tải về',
        lang: 'text',
        code: '1. Tải miudesk-windows-x64.zip ở trang Releases trên GitHub rồi giải nén\n2. Mở miudesk.exe, mèo xuất hiện ngay trên màn hình\n3. Bấm chuột phải biểu tượng mèo ở khay hệ thống → Cài đặt…',
    },
    {
        id: 'cargo',
        label: 'Cargo',
        lang: 'sh',
        code: 'git clone https://github.com/scoppy9201/MiuDesk.git\ncd MiuDesk\ncargo run --release -p miudesk',
    },
    {
        id: 'cli',
        label: 'Dòng lệnh',
        lang: 'sh',
        code: '# Thử nhanh một chú mèo, không ghi vào cấu hình\nmiudesk --name Mochi\n\n# Chỉ mở cửa sổ cài đặt\nmiudesk --settings',
    },
    {
        id: 'config',
        label: 'config.json',
        lang: 'json',
        code: '// %APPDATA%\\MiuDesk\\config.json: sửa là mèo đổi ngay, không cần mở lại\n{\n  "name": "Mochi",\n  "size": 1.0,\n  "speed": 1.0,\n  "volume": 0.7,\n  "muted": false,\n  "autostart": false\n}',
    },
]

export const craft = [
    {
        title: 'Chuyển động có vật lý',
        body: 'Gia tốc và quán tính thật, thân nghiêng theo lực kéo, đuôi là một lò xo tắt dần. Vẽ lệch từng phần điểm ảnh nên không giật, bám nhịp làm tươi của màn hình.',
        link: 'development/architecture',
        cta: 'Đọc kiến trúc',
    },
    {
        title: 'Tiếng kêu tổng hợp',
        body: 'Không có tệp âm thanh nào. Tiếng meo, “mrrp”, ngáp và gừ gừ được tạo bằng bộ cộng hưởng formant, nên nhỏ gọn và mỗi lần kêu hơi khác nhau.',
        link: 'guide/behaviors',
        cta: 'Xem các hành vi',
    },
    {
        title: 'Vẽ bằng vector',
        body: 'Mèo vẽ từ đường cong bằng tiny-skia, không dùng ảnh. Sắc nét ở mọi DPI, và chính mã vẽ đó chạy trên trang này qua WebAssembly.',
        link: 'development/web-embedding',
        cta: 'Nhúng mèo vào web',
    },
]

export const principles = [
    { title: 'MIT hoặc Apache 2.0', body: 'Dùng, sửa, phát hành lại tuỳ ý. Nhân vật là sáng tác riêng của dự án.' },
    { title: 'Không thu thập dữ liệu', body: 'Không tài khoản, không gửi gì lên mạng. Cấu hình nằm gọn trong một tệp JSON trên máy bạn.' },
    { title: 'Không có bản trả phí', body: 'Mọi tính năng đều miễn phí. Ai cũng góp sức được: mã, hình, tiếng kêu hay tài liệu.' },
]

export const footerColumns = [
    {
        title: 'Sản phẩm',
        links: [
            { label: 'Tải về', href: RELEASES },
                        { label: 'Nhân vật', href: `${import.meta.env.BASE_URL}#gallery` },
            { label: 'Hành vi', href: `${import.meta.env.BASE_URL}#features` },
            { label: 'Nhật ký thay đổi', href: `${REPO}/blob/main/CHANGELOG.md` },
        ],
    },
    {
        title: 'Tài liệu',
        links: [
            { label: 'Giới thiệu', href: `${import.meta.env.BASE_URL}docs/guide/introduction` },
            { label: 'Cài đặt', href: `${import.meta.env.BASE_URL}docs/guide/installation` },
            { label: 'Tên và ngoại hình', href: `${import.meta.env.BASE_URL}docs/guide/cat-names` },
            { label: 'Câu hỏi thường gặp', href: `${import.meta.env.BASE_URL}docs/guide/faq` },
        ],
    },
    {
        title: 'Phát triển',
        links: [
            { label: 'Kiến trúc', href: `${import.meta.env.BASE_URL}docs/development/architecture` },
            { label: 'Build và kiểm tra', href: `${import.meta.env.BASE_URL}docs/development/building` },
            { label: 'Quy trình đóng góp', href: `${import.meta.env.BASE_URL}docs/development/contributing` },
            { label: 'GitHub', href: REPO },
        ],
    },
    {
        title: 'Dự án',
        links: [
            { label: 'Báo lỗi', href: `${REPO}/issues` },
            { label: 'Đề xuất tính năng', href: `${REPO}/issues/new/choose` },
            { label: 'Bảo mật', href: `${REPO}/blob/main/SECURITY.md` },
            { label: 'Giấy phép', href: `${REPO}#giấy-phép` },
        ],
    },
]

export const faqs = [
    {
        q: 'MiuDesk có tốn tài nguyên không?',
        a: 'Rất ít. Ứng dụng chỉ vẽ một vùng khoảng 240×200 điểm ảnh quanh chú mèo và hạ nhịp vẽ khi mèo ngủ.',
    },
    {
        q: 'Mèo có che mất nút bấm của ứng dụng khác không?',
        a: 'Không. Cửa sổ của mèo cho chuột bấm xuyên qua, bạn vẫn thao tác bình thường ngay cả khi mèo đứng đè lên.',
    },
    {
        q: 'Có bản cho macOS không?',
        a: 'Hiện có bản Windows 10/11. Lõi hành vi và bộ vẽ dùng chung, macOS nằm trong lộ trình.',
    },
    {
        q: 'Chú mèo trên trang này là ảnh động à?',
        a: 'Không, đó chính là mã Rust của ứng dụng được biên dịch sang WebAssembly và chạy ngay trong trình duyệt của bạn.',
    },
    {
        q: 'Làm sao cho mèo tự chạy khi bật máy?',
        a: 'Mở Cài đặt từ khay hệ thống và bật “Chạy cùng Windows”. Tắt lại lúc nào cũng được.',
    },
    {
        q: 'Tôi muốn mèo của mình giống mèo thật ở nhà?',
        a: 'Thử vài cái tên ở mục Nhân vật hoặc Sân chơi. Cùng tên luôn ra cùng một con, nên tìm được rồi thì giữ tên đó.',
    },
]
