// Một vòng requestAnimationFrame dùng chung cho mọi chân dung mèo động trên trang.
type Tick = (t: number) => void

const subscribers = new Set<Tick>()
let frame = 0
const start = performance.now()

function loop(now: number) {
    frame = subscribers.size ? requestAnimationFrame(loop) : 0
    const t = (now - start) / 1000
    subscribers.forEach((fn) => fn(t))
}

export function subscribe(fn: Tick): () => void {
    subscribers.add(fn)
    if (!frame) frame = requestAnimationFrame(loop)
    return () => subscribers.delete(fn)
}
