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
]

export const palettes = [
    { name: 'Mướp cam', swatch: '#f6a656' },
    { name: 'Xám tro', swatch: '#b0b6c4' },
    { name: 'Mun đen', swatch: '#403e4a' },
]

export const features = [
    {
        title: 'Theo chân con trỏ',
        body: 'Có gia tốc và quán tính thật: đi thong thả khi bạn rê chuột chậm, phi nước đại khi bạn kéo một mạch qua màn hình.',
    },
    {
        title: 'Có tâm trạng riêng',
        body: 'Dừng tay một lúc là mèo ngồi chờ, đi vắng lâu thì cuộn tròn ngủ. Bấm trúng là giật mình dựng đuôi.',
    },
    {
        title: 'Biết chơi đùa',
        body: 'Rê chuột lắc lư sát mèo là nó phục xuống, ngoáy mông rồi vồ. Lúc rảnh thì ngáp, liếm chân rửa mặt.',
    },
    {
        title: 'Có tiếng kêu',
        body: 'Meo khi thức dậy, "mrrp" khi vồ, gừ gừ khi ngủ. Mọi tiếng đều tổng hợp bằng code, tắt được từ khay hệ thống.',
    },
    {
        title: 'Không cản việc',
        body: 'Cửa sổ trong suốt, chuột bấm xuyên qua. Mèo không chiếm focus, không hiện trên thanh tác vụ.',
    },
    {
        title: 'Nhẹ như lông',
        body: 'Viết bằng Rust, chỉ vẽ một khung nhỏ quanh mèo. Bám nhịp màn hình khi thức, giảm khung hình khi ngủ.',
    },
    {
        title: 'Vẽ bằng vector',
        body: 'Nhân vật được vẽ từ từng bộ phận bằng code, sắc nét ở mọi độ phân giải và dễ đổi màu lông.',
    },
    {
        title: 'Thuần tiếng Việt, mã nguồn mở',
        body: 'Giao diện tiếng Việt từ đầu. Mã nguồn theo giấy phép MIT hoặc Apache 2.0, ai cũng góp sức được.',
    },
]

export const faqs = [
    {
        q: 'MiuDesk có tốn tài nguyên không?',
        a: 'Rất ít. Ứng dụng chỉ vẽ một vùng khoảng 240×190 điểm ảnh quanh chú mèo và hạ nhịp vẽ khi mèo ngủ.',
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
]
