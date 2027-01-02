import roster from './roster.json'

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
    'Cúi mõm đánh hơi…',
    'Nhảy lắc báo chỗ có mật',
    'Chụm tay xoa xoa',
    'Ngửa cổ tru a-ooo…',
    'Giơ vòi phun nước',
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

/** Một nhân vật dựng sẵn, xuất từ `crates/miu-render` bằng ví dụ `roster`. */
export interface Character {
    name: string
    species: string
    group: string
    note: string
}

/** Nhân vật dựng sẵn, cùng thứ tự với app. Sinh lại: xem `website/README` hoặc CONTRIBUTING. */
export const characters: Character[] = roster

/** Các nhóm theo thứ tự xuất hiện. */
export const groups = [...new Set(characters.map((c) => c.group))]

/** Các loài theo thứ tự xuất hiện. */
export const speciesList = [...new Set(characters.map((c) => c.species))]

/** Vài tên tự do, mỗi tên sinh một chú mèo riêng. */
export const galleryNames = [
    'Bơ', 'Mochi', 'Xíu', 'Đậu', 'Mít', 'Na', 'Kem', 'Cốm', 'Khoai', 'Sóc', 'Chanh', 'Gạo',
]

export const behaviors = [
    { kind: 1, title: 'Đi theo', body: 'Rê chuột chậm, bạn nhỏ thong thả bước theo, đuôi đung đưa.' },
    { kind: 2, title: 'Chạy', body: 'Kéo chuột một mạch là phi nước đại, thân đổ về phía trước. Mỗi loài một nhịp: koala lững thững, sóc lao vút.' },
    { kind: 3, title: 'Ngồi chờ', body: 'Dừng tay vài giây, bạn nhỏ ngồi xuống và ngước nhìn con trỏ.' },
    { kind: 6, title: 'Ngáp', body: 'Ngồi lâu là buồn ngủ: há miệng ngáp một cái thật dài.' },
    { kind: 7, title: 'Liếm chân', body: 'Lúc rảnh rỗi thì giơ chân lên liếm rồi rửa mặt.' },
    { kind: 8, title: 'Rình', body: 'Rê chuột lắc lư sát bên, bạn nhỏ phục xuống, ngoáy mông.' },
    { kind: 9, title: 'Vồ', body: 'Rình đủ lâu là bật lên vồ con trỏ.' },
    { kind: 5, title: 'Giật mình', body: 'Bấm chuột giữa trúng người là dựng lông, nảy lên một cái.' },
    { kind: 4, title: 'Ngủ', body: 'Bạn đi vắng thì cuộn tròn ngủ, thở đều khe khẽ.' },
    { kind: 0, title: 'Đứng ngó', body: 'Con trỏ dừng sát bên là nghiêng đầu tò mò, chờ bạn làm gì tiếp.' },
]

/** Nết riêng theo loài: `who` là nhân vật đứng ra diễn, `species` là các loài làm được. */
export const habits = [
    { kind: 10, who: 'Bánh Bao', species: 'Thỏ, sóc', title: 'Nhảy cẫng', body: 'Vui quá là bật lên, vặn người giữa không trung rồi đáp bốn chân.' },
    { kind: 11, who: 'Gấu Mật', species: 'Gấu, gấu trúc', title: 'Đứng hai chân', body: 'Đứng thẳng trên hai chân sau, ngó sang hai bên rồi hạ xuống.' },
    { kind: 15, who: 'Trúc', species: 'Gấu, gấu trúc, gấu trúc đỏ, koala', title: 'Gãi lưng', body: 'Ngả lưng ra sau, ngoáy hông qua lại cho đã ngứa.' },
    { kind: 12, who: 'Miu', species: 'Mèo, cún, hổ, rồng, sư tử', title: 'Đuổi đuôi', body: 'Xoay vòng đuổi theo đuôi mình hơn hai vòng, xong thì loạng choạng.' },
    { kind: 13, who: 'Hổ Con', species: 'Mèo, hổ', title: 'Nhồi bột', body: 'Hai chân trước thay nhau ấn xuống, mắt lim dim, gừ gừ.' },
    { kind: 14, who: 'Su Su', species: 'Thỏ, hamster, chuột, gấu mèo, sóc', title: 'Rửa mặt', body: 'Ngồi dựng lên, hai chân trước xoa mặt, mắt nhắm tịt.' },
    { kind: 16, who: 'Cam Cam', species: 'Cáo, thỏ, chuột, hươu, bê, dê, sóc', title: 'Nghe ngóng', body: 'Dỏng tai, nghiêng đầu chậm sang trái rồi sang phải.' },
    { kind: 17, who: 'Ủn Ỉn', species: 'Heo, cún', title: 'Đánh hơi', body: 'Cúi mõm sát đất, quét qua hai bên, mũi hít từng nhịp ngắn.' },
    { kind: 19, who: 'Gai Gai', species: 'Nhím', title: 'Cuộn tròn', body: 'Giật mình là cuộn thành quả bóng gai, nằm im một lúc rồi mới hé mắt mở ra.' },
    { kind: 20, who: 'Rái Rái', species: 'Rái cá', title: 'Xoa tay', body: 'Ngồi chụm hai tay trước ngực xoa xoa như chà hòn sỏi, thỉnh thoảng ngẩng lên nhìn bạn.' },
    { kind: 21, who: 'Trăng Rằm', species: 'Sói con', title: 'Tru', body: 'Ngồi ưỡn ngực, ngửa cổ lên trời, nhắm mắt tru một tràng “a-ooo” thật dài.' },
    { kind: 22, who: 'Vòi Vòi', species: 'Voi con', title: 'Phun nước', body: 'Ngẩng đầu giơ vòi, phun từng đợt tia nước thành vòng cung lấp lánh.' },
    { kind: 18, who: 'Mật Ngọt', species: 'Ong', title: 'Nhảy lắc', body: 'Lượn hình số 8, tới đoạn giữa thì lắc mông thật nhanh.' },
]

export const quickstart = [
    {
        id: 'download',
        label: 'Tải về',
        lang: 'text',
        code: '1. Tải miudesk-windows-x64.zip ở trang Releases trên GitHub rồi giải nén\n   (hai tệp miudesk.exe và miudesk-settings.exe để chung một thư mục)\n2. Mở miudesk.exe, bạn nhỏ xuất hiện ngay trên màn hình\n3. Bấm chuột phải biểu tượng ở khay hệ thống, chọn Cài đặt…\n4. Vào mục Tự tạo để chọn loài, màu lông, dáng người và phụ kiện',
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
        code: '# Thử nhanh một nhân vật theo tên, không ghi vào cấu hình\nmiudesk --name "Bánh Bao"\n\n# Chỉ mở cửa sổ cài đặt\nmiudesk --settings',
    },
    {
        id: 'config',
        label: 'config.json',
        lang: 'json',
        code: '// %APPDATA%\\MiuDesk\\config.json: sửa xong là đổi ngay, không cần mở lại\n{\n  "name": "Bánh Bao",\n  "size": 1.0,\n  "speed": 1.0,\n  "volume": 0.7,\n  "toy": "surprise",\n  "polite": true,\n  "hide_after": 0,\n  "max_fps": 60\n}',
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
        q: 'Có bao nhiêu nhân vật để chọn?',
        a: `${roster.length} nhân vật dựng sẵn thuộc ${new Set(roster.map((c) => c.species)).size} loài, từ mèo, cún, thỏ tới ong, sư tử con và sóc. Không ưng con nào thì vào mục Tự tạo trong cài đặt để chọn loài, màu lông, kiểu lông, dáng người và phụ kiện theo ý mình.`,
    },
    {
        q: 'Mỗi loài có cư xử khác nhau không?',
        a: 'Có. Mỗi loài có nhịp đi riêng và vài nết riêng: thỏ và sóc nhảy cóc, gấu đứng hai chân gãi lưng, mèo nhồi bột, cáo nghe ngóng, heo cúi mõm đánh hơi, ong nhảy lắc hình số 8. Món ăn vặt cũng theo loài.',
    },
    {
        q: 'MiuDesk có tốn tài nguyên không?',
        a: 'Rất ít. Ứng dụng chỉ vẽ một vùng nhỏ quanh nhân vật, hạ nhịp vẽ khi nhân vật ngồi yên hay ngủ, và bạn đặt được số khung hình tối đa trong cài đặt. Cửa sổ cài đặt là tệp riêng, chỉ chạy khi bạn mở.',
    },
    {
        q: 'Nhân vật có che mất nút bấm của ứng dụng khác không?',
        a: 'Không. Chỉ khi con trỏ nằm đúng trên hình nhân vật thì cú bấm mới tới nó, chỗ khác vẫn bấm xuyên qua. Để con trỏ yên trên người nó một lúc, nó còn tự bước sang bên nhường chỗ.',
    },
    {
        q: 'Có bản cho macOS không?',
        a: 'Hiện có bản Windows 10/11. Lõi hành vi và bộ vẽ dùng chung, macOS nằm trong lộ trình.',
    },
    {
        q: 'Nhân vật trên trang này là ảnh động à?',
        a: 'Không, đó chính là mã Rust của ứng dụng được biên dịch sang WebAssembly và chạy ngay trong trình duyệt của bạn.',
    },
    {
        q: 'Làm sao cho nhân vật tự chạy khi bật máy?',
        a: 'Mở Cài đặt từ khay hệ thống và bật “Chạy cùng Windows”. Tắt lại lúc nào cũng được.',
    },
]
