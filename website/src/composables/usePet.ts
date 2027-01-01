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
    miu_take_events(): number
    miu_sound(kind: number): number
    miu_sound_len(): number
    miu_sample_rate(): number
    miu_text_buffer(): number
    miu_set_name(len: number): number
    miu_describe(len: number): number
    miu_portrait(len: number, kind: number, t: number, scale: number): number
    miu_portrait_width(): number
    miu_portrait_height(): number
}

// Trạng thái dùng chung cho cả trang: chỉ có một chú mèo.
export const petState = ref(0)
export const petReady = ref(false)
export const petFailed = ref(false)
export const petName = ref(new URLSearchParams(location.search).get('name') ?? 'Miu')
export const petDescription = ref('')
export const petVisible = ref(true)

export const soundOn = ref(false)

let wasm: MiuExports | null = null
let audio: AudioContext | null = null
let buffers: AudioBuffer[] = []
let purr: { source: AudioBufferSourceNode; gain: GainNode } | null = null

/** Đọc mẫu âm thanh do miu-audio tổng hợp (trong WebAssembly) thành AudioBuffer. */
function loadSounds(ctx: AudioContext, w: MiuExports): AudioBuffer[] {
    const rate = w.miu_sample_rate()
    return [0, 1, 2, 3, 4].map((kind) => {
        const ptr = w.miu_sound(kind)
        const samples = new Float32Array(w.memory.buffer, ptr, w.miu_sound_len())
        const buf = ctx.createBuffer(1, samples.length, rate)
        buf.copyToChannel(samples, 0)
        return buf
    })
}

/** Bật/tắt tiếng. Phải gọi từ cú bấm của người dùng vì trình duyệt chặn tự phát âm thanh. */
export async function toggleSound() {
    if (!wasm) return
    if (!audio) {
        audio = new AudioContext()
        buffers = loadSounds(audio, wasm)
        const gain = audio.createGain()
        gain.gain.value = 0
        gain.connect(audio.destination)
        const source = audio.createBufferSource()
        source.buffer = buffers[4]
        source.loop = true
        source.connect(gain)
        source.start()
        purr = { source, gain }
    }
    soundOn.value = !soundOn.value
    if (soundOn.value) await audio.resume()
    else purr?.gain.gain.setTargetAtTime(0, audio.currentTime, 0.05)
}

function handleEvents(bits: number) {
    if (!audio || !soundOn.value) return
    // 1 thức dậy → meo, 2 giật mình → mew, 4 vồ → mrrp, 8 ngáp.
    const kind = [1, 2, 4, 8].findIndex((b) => bits & b)
    if (kind >= 0) {
        const src = audio.createBufferSource()
        src.buffer = buffers[kind]
        const gain = audio.createGain()
        gain.gain.value = 0.6
        src.connect(gain).connect(audio.destination)
        src.start()
    }
    purr?.gain.gain.setTargetAtTime(bits & 16 ? 0.35 : 0, audio.currentTime, 0.3)
}

/** Đổi mèo theo tên; cùng tên luôn ra cùng một chú mèo (xem Appearance::from_name). */
export function setName(name: string) {
    petName.value = name
    const url = new URL(location.href)
    if (name.trim()) url.searchParams.set('name', name.trim())
    else url.searchParams.delete('name')
    history.replaceState(null, '', url)
    if (!wasm) return
    const bytes = new TextEncoder().encode(name).slice(0, 256)
    new Uint8Array(wasm.memory.buffer, wasm.miu_text_buffer(), 256).set(bytes)
    const len = wasm.miu_set_name(bytes.length)
    const text = new Uint8Array(wasm.memory.buffer, wasm.miu_text_buffer(), len)
    petDescription.value = new TextDecoder().decode(text)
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
    setName(petName.value)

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
        handleEvents(w.miu_take_events())
    }
    frame = requestAnimationFrame(tick)
    petReady.value = true

    return () => {
        cancelAnimationFrame(frame)
        window.removeEventListener('pointermove', onMove)
        window.removeEventListener('pointerdown', onDown)
    }
}

function writeName(w: MiuExports, name: string): number {
    const bytes = new TextEncoder().encode(name).slice(0, 256)
    new Uint8Array(w.memory.buffer, w.miu_text_buffer(), 256).set(bytes)
    return bytes.length
}

/** Mô tả tiếng Việt của mèo mang tên `name`, không đổi chú mèo chính. */
export function describe(name: string): string {
    if (!wasm) return ''
    const len = wasm.miu_describe(writeName(wasm, name))
    return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.miu_text_buffer(), len))
}

/**
 * Vẽ chân dung mèo `name` ở tư thế mẫu `kind` (xem miu-wasm `sample_pose`) lên `canvas`.
 * `size` là tỉ lệ theo điểm ảnh CSS; ảnh được vẽ nét theo devicePixelRatio.
 */
export function drawPortrait(canvas: HTMLCanvasElement, name: string, kind: number, t: number, size: number): boolean {
    if (!wasm) return false
    const w = wasm
    const dpr = Math.min(window.devicePixelRatio || 1, 2)
    const ptr = w.miu_portrait(writeName(w, name), kind, t, size * dpr)
    const width = w.miu_portrait_width()
    const height = w.miu_portrait_height()
    if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width
        canvas.height = height
        canvas.style.width = `${width / dpr}px`
        canvas.style.height = `${height / dpr}px`
    }
    const pixels = new Uint8ClampedArray(w.memory.buffer, ptr, width * height * 4)
    canvas.getContext('2d')!.putImageData(new ImageData(pixels, width, height), 0, 0)
    return true
}
