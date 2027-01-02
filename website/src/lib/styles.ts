/** Nhân vật tự tạo lưu trong trình duyệt. `style` là kiểu dạng chữ của miu-wasm. */
export interface SavedStyle {
    name: string
    style: string
    species: string
}

const KEY = 'miudesk.styles'

export function loadStyles(): SavedStyle[] {
    try {
        const v = JSON.parse(localStorage.getItem(KEY) ?? '[]')
        return Array.isArray(v) ? v.filter((s) => typeof s?.name === 'string' && typeof s?.style === 'string') : []
    } catch {
        return []
    }
}

/** Lưu đè theo tên, mới nhất lên đầu, tối đa 24 như app desktop. */
export function saveStyle(s: SavedStyle) {
    const list = loadStyles().filter((x) => x.name !== s.name)
    localStorage.setItem(KEY, JSON.stringify([s, ...list].slice(0, 24)))
}

export function removeStyle(name: string) {
    localStorage.setItem(KEY, JSON.stringify(loadStyles().filter((x) => x.name !== name)))
}

// Nền pastel cho từng thẻ, cùng bảng màu với phần chọn nhân vật trong app.
const BACKDROPS = ['#fbe4ea', '#dcf1e8', '#dfe9fa', '#faf0cf', '#fde5d3', '#ebe3f7']
export function backdrop(name: string) {
    let sum = 0
    for (const b of new TextEncoder().encode(name)) sum += b
    return BACKDROPS[sum % BACKDROPS.length]
}

/** Bỏ dấu tiếng Việt để gõ "ho con" vẫn ra "Hổ con". */
export const fold = (s: string) =>
    s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'd').toLowerCase()
