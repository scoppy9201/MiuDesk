import { ref } from 'vue'

/** Các hàm mà miu.wasm (crate miu-wasm) xuất ra. */
interface MiuExports {
    memory: WebAssembly.Memory
    miu_init(scale: number, x: number, y: number): void
    miu_set_palette(index: number): void
    miu_update(dt: number, x: number, y: number, clicked: number): void
    miu_render_rgba(): number
    miu_width(): number
    miu_height(): number
    miu_left(): number
    miu_top(): number
    miu_state(): number
}

// Trạng thái dùng chung cho cả trang: chỉ có một chú mèo.
export const petState = ref(0)
export const petReady = ref(false)
export const petFailed = ref(false)
export const petPalette = ref(0)
export const petVisible = ref(true)

let wasm: MiuExports | null = null

export function setPalette(index: number) {
    petPalette.value = index
    wasm?.miu_set_palette(index)
}

/** Nạp WebAssembly và cho mèo chạy trên `canvas` (đặt cố định, phủ theo toạ độ màn hình). */
export async function startPet(canvas: HTMLCanvasElement): Promise<() => void> {
    const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    try {
        const url = `${import.meta.env.BASE_URL}miu.wasm`
        const { instance } = await WebAssembly.instantiateStreaming(fetch(url), {})
        wasm = instance.exports as unknown as MiuExports
    } catch {
        petFailed.value = true
        return () => {}
    }
    const w = wasm
    const dpr = Math.min(window.devicePixelRatio || 1, 2)
    let cursor = { x: window.innerWidth * 0.62 * dpr, y: window.innerHeight * 0.55 * dpr }
    w.miu_init(dpr, cursor.x - 160 * dpr, cursor.y + 60 * dpr)
    w.miu_set_palette(petPalette.value)

    const ctx = canvas.getContext('2d')!
    let clicked = false
    const onMove = (e: PointerEvent) => (cursor = { x: e.clientX * dpr, y: e.clientY * dpr })
    const onDown = (e: PointerEvent) => {
        onMove(e)
        clicked = true
    }
    window.addEventListener('pointermove', onMove, { passive: true })
    window.addEventListener('pointerdown', onDown, { passive: true })

    let last = performance.now()
    let frame = 0
    const tick = (now: number) => {
        frame = requestAnimationFrame(tick)
        const dt = Math.min((now - last) / 1000, 0.1)
        last = now
        if (!petVisible.value) return
        w.miu_update(reduceMotion ? dt * 0.5 : dt, cursor.x, cursor.y, clicked ? 1 : 0)
        clicked = false

        const width = w.miu_width()
        const height = w.miu_height()
        if (canvas.width !== width || canvas.height !== height) {
            canvas.width = width
            canvas.height = height
            canvas.style.width = `${width / dpr}px`
            canvas.style.height = `${height / dpr}px`
        }
        const ptr = w.miu_render_rgba()
        const pixels = new Uint8ClampedArray(w.memory.buffer, ptr, width * height * 4)
        ctx.putImageData(new ImageData(pixels, width, height), 0, 0)
        canvas.style.transform = `translate3d(${w.miu_left() / dpr}px, ${w.miu_top() / dpr}px, 0)`
        petState.value = w.miu_state()
    }
    frame = requestAnimationFrame(tick)
    petReady.value = true

    return () => {
        cancelAnimationFrame(frame)
        window.removeEventListener('pointermove', onMove)
        window.removeEventListener('pointerdown', onDown)
    }
}
