---
title: Tệp cấu hình
order: 5
---

# Tệp cấu hình

Mọi cài đặt nằm trong một tệp JSON. Cửa sổ cài đặt ghi vào tệp này; bạn cũng có thể sửa tay bằng bất kỳ trình soạn thảo nào.

## Vị trí

| Hệ điều hành | Đường dẫn |
|---|---|
| Windows | `%APPDATA%\MiuDesk\config.json` |
| macOS, Linux (khi có bản) | `~/.config/MiuDesk/config.json` |

Tệp chưa tồn tại thì MiuDesk dùng giá trị mặc định và tạo tệp ở lần lưu đầu tiên.

## Các trường

| Trường | Kiểu | Mặc định | Giới hạn | Ý nghĩa |
|---|---|---|---|---|
| `name` | chuỗi | `"Miu"` | tối đa 40 ký tự | Tên nhân vật. Trùng tên một nhân vật tự tạo trong `styles` thì dùng kiểu đó, trùng nhân vật dựng sẵn thì ra nhân vật đó, còn lại sinh một chú mèo theo tên |
| `size` | số | `1.0` | `0.6` – `1.6` | Kích thước so với mặc định |
| `speed` | số | `1.0` | `0.5` – `1.8` | Tốc độ đi, chạy và gia tốc |
| `typing_opacity` | số | `0.3` | `0.1` – `1.0` | Độ rõ khi đang gõ phím; `1.0` là không mờ |
| `distance` | số | `1.0` | `0.5` – `2.5` | Khoảng cách nhân vật đứng chờ cạnh con trỏ |
| `volume` | số | `0.7` | `0.0` – `1.0` | Âm lượng tiếng mèo |
| `muted` | đúng/sai | `false` | | Tắt hẳn tiếng mèo |
| `autostart` | đúng/sai | `false` | | Chạy MiuDesk khi đăng nhập Windows |
| `toy` | chữ | `"yarn"` | `yarn`, `mouse`, `feather`, `fish`, `surprise`, `none` | Đồ chơi khi rảnh: cuộn len, chuột đồ chơi, lông vũ, cá bông, bất ngờ (mỗi lần một món), hoặc không chơi |
| `theme` | chữ | `"ginger"` | `ginger`, `matcha` | Màu nhấn của cửa sổ cài đặt: Gừng hoặc Trà xanh |
| `polite` | đúng/sai | `true` | | Con trỏ đứng yên trên nhân vật một lúc thì nhân vật bước sang bên nhường chỗ |
| `max_fps` | số | `60` | `30`, `60`, `120` | Số khung hình mỗi giây tối đa khi nhân vật đang chạy nhảy; màn hình 144 Hz cũng không vẽ nhanh hơn mức này. Thấp hơn thì nhẹ máy hơn. Số khác được đưa về mức gần nhất |
| `hide_after` | số | `0` | 0 tới 86400 | Không đụng tới chuột, phím bấy nhiêu giây thì ẩn nhân vật (cửa sổ cài đặt có 1, 5, 15 phút); động vào máy là hiện lại. 0 là không tự ẩn |
| `quiet` | danh sách | `[]` | `calls`, `play`, `yawn`, `purr` | Nhóm tiếng tắt riêng: tiếng kêu khi thức dậy, giật mình; tiếng khi vồ, vả, lăn; tiếng ngáp; gừ gừ và tiếng vui. Ví dụ `["calls", "yawn"]` chỉ giữ tiếng chơi và gừ gừ |
| `styles` | danh sách | `[]` | tối đa 24, tên không trùng | Nhân vật tự tạo (xem bên dưới) |

Giá trị nằm ngoài giới hạn được kéo về mép gần nhất. Giá trị hỏng (ví dụ không phải số) được thay bằng mặc định. Trường thiếu cũng dùng mặc định, nên tệp chỉ cần chứa những gì bạn muốn đổi.

## Nhân vật tự tạo

Mỗi phần tử của `styles` là một nhân vật. Trình tạo nhân vật trong cửa sổ cài đặt ghi các trường này; sửa tay cũng được.

| Trường | Ý nghĩa |
|---|---|
| `name` | Tên nhân vật, không trùng tên khác (không phân biệt hoa thường) |
| `species` | `cat`, `fox`, `bunny`, `bear`, `puppy`, `panda`, `tiger`, `hamster` |
| `pattern` | `tabby` (mướp), `solid` (trơn), `tuxedo`, `calico` (tam thể), `points` (Xiêm) |
| `fur` | Màu lông `[đỏ, lục, lam]`; màu bóng, bụng và viền được suy ra từ đây |
| `trim` | Màu phụ: màu vằn của mướp, yếm của tuxedo, mảng loang của tam thể, tai và đuôi của Xiêm |
| `eye`, `odd_eye` | Màu mắt; `odd_eye` là mắt trái khác màu, `null` nếu hai mắt cùng màu |
| `accessory`, `accessory_color` | `none`, `bell`, `bow`, `flower`, `scarf` và màu của nó |
| `chubby`, `ear_size`, `eye_size`, `tail_length` | Dáng người, `0.8` – `1.25` |

Mã lạ được thay bằng mặc định (mèo, mướp, không phụ kiện).

## Ví dụ

```json
{
  "name": "Mochi",
  "size": 1.2,
  "speed": 0.8,
  "volume": 0.5,
  "muted": false,
  "autostart": true,
  "toy": "feather"
}
```

## Áp dụng thay đổi

MiuDesk kiểm tra tệp mỗi nửa giây. Lưu tệp xong là mèo đổi ngay, không cần mở lại ứng dụng.

> **Mẹo:** tệp được ghi qua một tệp tạm rồi đổi tên, nên không bao giờ bị ghi dở nếu máy tắt đột ngột.

## Chạy cùng Windows

Khi `autostart` là `true`, MiuDesk thêm một mục tên `MiuDesk` vào khoá `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Tắt tuỳ chọn là mục đó bị xoá. Chỉ tài khoản của bạn bị ảnh hưởng, không cần quyền quản trị.
