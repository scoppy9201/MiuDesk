<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { applyStyle, catalog, drawStyle, petReady, petToy, petVisible, setToy, soundOn, toggleSound } from '../composables/usePet'
import { subscribe } from '../composables/useTicker'
import { habits, toys } from '../data/content'
import { backdrop, fold, saveStyle, type SavedStyle } from '../lib/styles'

const props = defineProps<{ name: string; style: string; editable: boolean; species: string }>()
const emit = defineEmits<{ close: []; edit: []; saved: [SavedStyle] }>()

/** Các trường của kiểu dạng chữ (xem miu-wasm `style_text`). */
type Fields = string[]
/** Kiểu cũ chỉ có 12 trường: thêm viền giấy trắng dày 1 và câu nói trống. */
const TAIL = ['1.000', 'fffdfa', '']
const parse = (s: string): Fields => {
    const f = s.split('|')
    const head = f.slice(0, 14)
    while (head.length < 14) head.push(TAIL[head.length - 12] ?? '')
    return [...head, f.slice(14).join('|')]
}
const fields = ref<Fields>(parse(props.style))
const title = ref(props.editable ? props.name : props.name)
const text = computed(() => fields.value.join('|'))

const speciesList = ref<[string, string][]>([])
const patterns = ref<[string, string][]>([])
const accessories = ref<[string, string][]>([])
const furs = ref<[string, string][]>([])
const trims = ref<[string, string][]>([])
const eyes = ref<[string, string][]>([])
const range = ref<[number, number]>([0.8, 1.25])
function loadCatalog() {
    speciesList.value = catalog(0)
    patterns.value = catalog(1)
    accessories.value = catalog(2)
    furs.value = catalog(3)
    trims.value = catalog(4)
    eyes.value = catalog(5)
    const r = catalog(6)[0]
    if (r) range.value = [Number(r[0]), Number(r[1])]
}

// Hoàn tác: mỗi lần đổi ghi một bản chụp; kéo thanh trượt liền tay chỉ tính một bước.
const past = ref<string[]>([])
const future = ref<string[]>([])
let lastPush = 0
function set(i: number, v: string) {
    if (!props.editable || fields.value[i] === v) return
    const now = performance.now()
    if (now - lastPush > 400) {
        past.value.push(text.value)
        if (past.value.length > 80) past.value.shift()
        future.value = []
    }
    lastPush = now
    const next = [...fields.value] as Fields
    next[i] = v
    fields.value = next
}
function undo() {
    const prev = past.value.pop()
    if (prev === undefined) return
    future.value.push(text.value)
    fields.value = parse(prev)
    lastPush = 0
}
function redo() {
    const next = future.value.pop()
    if (next === undefined) return
    past.value.push(text.value)
    fields.value = parse(next)
    lastPush = 0
}

const hex = (c: string) => `#${c}`
const unhex = (c: string) => c.replace('#', '').toLowerCase()

// Sân khấu: tư thế đang xem, góc xoay khi kéo, nền.
const tabs = ['Bộ lông', 'Khuôn mặt', 'Dáng', 'Phụ kiện', 'Sticker', 'Con trỏ'] as const
const tab = ref<(typeof tabs)[number]>('Bộ lông')
const kind = ref(0)
const turn = ref(0)
const backdrops = ['#c8ece4', '#fbe4ea', '#dfe9fa', '#faf0cf', '#fde5d3', '#ebe3f7']
const stage = ref(backdrop(props.name))
const says = computed({
    get: () => fields.value[14] ?? '',
    set: (v: string) => set(14, v.slice(0, 24)),
})
const edges: [string, string][] = [
    ['fffdfa', 'Giấy trắng'], ['f6ecd8', 'Kem'], ['f9d3dd', 'Hồng'], ['fbe6a2', 'Vàng'],
    ['c9eedd', 'Xanh bạc hà'], ['cfe2f8', 'Xanh trời'], ['e3d7f5', 'Tím nhạt'], ['2b2a33', 'Mực'],
]
const showSays = ref(false)

const speciesName = computed(() => speciesList.value.find(([id]) => id === fields.value[0])?.[1] ?? props.species)
const trick = computed(() => {
    const n = fold(speciesName.value)
    return habits.filter((h) => fold(h.species).split(/,\s*/).some((s) => s === n))
})
const actions = computed(() => [
    { kind: 0, label: 'Đứng' },
    { kind: 1, label: 'Đi' },
    { kind: 2, label: 'Chạy' },
    { kind: 3, label: 'Ngồi' },
    { kind: 4, label: 'Ngủ' },
    { kind: 6, label: 'Ngáp' },
    { kind: 7, label: 'Liếm chân' },
    { kind: 8, label: 'Rình' },
    { kind: 9, label: 'Vồ' },
    { kind: 5, label: 'Giật mình' },
    ...trick.value.map((h) => ({ kind: h.kind, label: h.title })),
])

const canvas = ref<HTMLCanvasElement | null>(null)
const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
let unsub: (() => void) | undefined
function paint(t: number) {
    if (canvas.value) drawStyle(canvas.value, text.value, kind.value, t, 1.7, turn.value)
}
function start() {
    unsub?.()
    if (!petReady.value) return
    loadCatalog()
    if (reduceMotion) paint(1.5)
    else unsub = subscribe(paint)
}
watch(petReady, start)
watch([text, turn, kind], () => reduceMotion && paint(1.5))

let drag: { x: number; turn: number } | null = null
function down(e: PointerEvent) {
    drag = { x: e.clientX, turn: turn.value }
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
}
function move(e: PointerEvent) {
    if (drag) turn.value = Math.max(-2.6, Math.min(2.6, drag.turn + (e.clientX - drag.x) / 90))
}
const up = () => (drag = null)
function stageKey(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft') turn.value = Math.max(-2.6, turn.value - 0.2)
    else if (e.key === 'ArrowRight') turn.value = Math.min(2.6, turn.value + 0.2)
    else return
    e.preventDefault()
}

// Tự lưu bản nháp; "Lưu" ghi vào danh sách kiểu của tôi.
const DRAFT = 'miudesk.draft'
const saved = ref(false)
watch(text, (v) => {
    if (!props.editable) return
    localStorage.setItem(DRAFT, JSON.stringify({ name: title.value, style: v }))
    saved.value = false
})
function save() {
    const s = { name: title.value.trim() || props.name, style: text.value, species: speciesName.value }
    saveStyle(s)
    saved.value = true
    emit('saved', s)
}
function use() {
    applyStyle(title.value.trim() || props.name, text.value)
    emit('close')
}

const dialog = ref<HTMLElement | null>(null)
let opener: Element | null = null
function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
        e.preventDefault()
        emit('close')
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && !e.shiftKey) {
        if ((e.target as HTMLElement).tagName === 'INPUT' && (e.target as HTMLInputElement).type === 'text') return
        e.preventDefault()
        undo()
    } else if ((e.ctrlKey || e.metaKey) && (e.key.toLowerCase() === 'y' || (e.shiftKey && e.key.toLowerCase() === 'z'))) {
        e.preventDefault()
        redo()
    } else if (e.key === 'Tab' && dialog.value) {
        // Giữ tiêu điểm trong hộp thoại.
        const items = dialog.value.querySelectorAll<HTMLElement>('button, input, select, [tabindex="0"]')
        const first = items[0]
        const last = items[items.length - 1]
        if (e.shiftKey && document.activeElement === first) {
            e.preventDefault()
            last.focus()
        } else if (!e.shiftKey && document.activeElement === last) {
            e.preventDefault()
            first.focus()
        }
    }
}
onMounted(async () => {
    opener = document.activeElement
    document.documentElement.style.overflow = 'hidden'
    start()
    await nextTick()
    dialog.value?.querySelector<HTMLElement>('[data-autofocus]')?.focus()
})
onBeforeUnmount(() => {
    unsub?.()
    document.documentElement.style.overflow = ''
    ;(opener as HTMLElement | null)?.focus?.()
})

const slider = (i: number) => Number(fields.value[i])
const pct = (v: number) => `${Math.round(v * 100)}%`
</script>

<template>
    <div class="fixed inset-0 z-[2147483000] flex items-end justify-center bg-ink/40 sm:items-center sm:p-6" @keydown="onKey" @click.self="emit('close')">
        <section
            ref="dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="studio-title"
            class="studio flex max-h-[100dvh] w-full max-w-6xl flex-col overflow-hidden rounded-t-3xl bg-cream shadow-[0_24px_80px_#2b1e1640] sm:max-h-[94vh] sm:rounded-3xl"
        >
            <header class="flex flex-wrap items-center gap-3 border-b border-line px-5 py-4 sm:px-7">
                <div class="min-w-0 basis-full sm:flex-1 sm:basis-auto">
                    <p class="text-[13px] text-muted">{{ editable ? 'Xưởng nhân vật' : 'Xưởng nhân vật, đang xem thử' }}</p>
                    <h2 id="studio-title" class="truncate text-2xl font-bold">{{ title || name }}</h2>
                </div>
                <template v-if="editable">
                    <button type="button" class="icon-btn" :disabled="!past.length" title="Hoàn tác (Ctrl+Z)" aria-label="Hoàn tác" @click="undo">
                        <svg viewBox="0 0 20 20" class="size-5" aria-hidden="true"><path d="M7 5 3 9l4 4M3.5 9H12a4.5 4.5 0 0 1 0 9H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" /></svg>
                    </button>
                    <button type="button" class="icon-btn" :disabled="!future.length" title="Làm lại (Ctrl+Y)" aria-label="Làm lại" @click="redo">
                        <svg viewBox="0 0 20 20" class="size-5" aria-hidden="true"><path d="m13 5 4 4-4 4M16.5 9H8a4.5 4.5 0 0 0 0 9h3" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" /></svg>
                    </button>
                    <span class="hidden text-[13px] text-leaf sm:inline" aria-live="polite">{{ saved ? 'Đã lưu vào trình duyệt này' : 'Bản nháp tự lưu' }}</span>
                    <button type="button" class="btn-ghost" @click="save">Lưu</button>
                    <button type="button" class="btn-main" @click="use">Dùng nhân vật này</button>
                </template>
                <template v-else>
                    <button type="button" class="btn-ghost" @click="use">Cho chạy theo chuột</button>
                    <button type="button" class="btn-main" data-autofocus @click="emit('edit')">Chỉnh sửa bản sao</button>
                </template>
                <button type="button" class="icon-btn" aria-label="Đóng (Esc)" title="Đóng (Esc)" :data-autofocus="editable ? '' : undefined" @click="emit('close')">
                    <svg viewBox="0 0 20 20" class="size-5" aria-hidden="true"><path d="m5 5 10 10M15 5 5 15" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" /></svg>
                </button>
            </header>

            <div class="grid min-h-0 flex-1 auto-rows-max grid-cols-[minmax(0,1fr)] gap-5 overflow-y-auto p-4 sm:p-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)] lg:items-start">
                <div class="flex flex-col overflow-hidden rounded-2xl border-2 border-ink bg-paper shadow-[0_4px_0_var(--c-text)]">
                    <div
                        class="relative flex h-[300px] cursor-grab touch-none items-center justify-center overflow-hidden select-none active:cursor-grabbing sm:h-[380px]"
                        :style="{ background: `radial-gradient(circle at 1px 1px, #2b1e1614 1px, transparent 0) 0 0 / 18px 18px, ${stage}` }"
                        tabindex="0"
                        role="img"
                        :aria-label="`Xem trước ${title || name}. Kéo hoặc dùng phím mũi tên để xoay.`"
                        @pointerdown="down"
                        @pointermove="move"
                        @pointerup="up"
                        @pointercancel="up"
                        @keydown="stageKey"
                    >
                        <canvas ref="canvas" aria-hidden="true" class="pointer-events-none max-h-full max-w-full object-contain" />
                        <span v-if="showSays" class="absolute top-8 left-1/2 ml-10 rounded-2xl rounded-bl-sm border-2 border-ink bg-paper px-3 py-1 text-sm font-bold">{{ says || 'Meo!' }}</span>
                        <span class="absolute top-3 left-4 text-[13px] text-ink/60">Kéo để xoay</span>
                    </div>
                    <div class="border-t border-line p-3">
                        <div class="flex flex-wrap justify-center gap-1.5" role="radiogroup" aria-label="Động tác">
                            <button
                                v-for="a in actions"
                                :key="a.label"
                                type="button"
                                role="radio"
                                :aria-checked="kind === a.kind"
                                class="chip"
                                :class="kind === a.kind && 'chip-on'"
                                @click="kind = a.kind"
                            >
                                {{ a.label }}
                            </button>
                            <button type="button" class="chip" :class="showSays && 'chip-on'" :aria-pressed="showSays" @click="showSays = !showSays">Nói</button>
                        </div>
                        <div class="mt-2 flex justify-center">
                            <button type="button" class="chip bg-sky" :disabled="turn === 0" @click="turn = 0">Đặt lại góc nhìn</button>
                        </div>
                    </div>
                </div>

                <div class="rounded-2xl border border-line bg-paper p-4 sm:p-5">
                    <div class="grid grid-cols-3 gap-1.5 sm:grid-cols-6" role="tablist" aria-label="Nhóm chỉnh">
                        <button
                            v-for="t in tabs"
                            :id="`tab-${t}`"
                            :key="t"
                            type="button"
                            role="tab"
                            :aria-selected="tab === t"
                            class="rounded-xl border px-1 py-2 text-[13.5px] font-semibold whitespace-nowrap"
                            :class="tab === t ? 'border-ink bg-ink text-cream' : 'border-line hover:bg-sky'"
                            @click="tab = t"
                        >
                            {{ t }}
                        </button>
                    </div>

                    <p v-if="!editable && tab !== 'Con trỏ'" class="mt-4 rounded-xl bg-[#fdf1cf] px-3 py-2 text-[14px]">
                        Đây là nhân vật dựng sẵn. Bấm <b>Chỉnh sửa bản sao</b> để đổi màu, dáng và phụ kiện.
                    </p>

                    <fieldset :disabled="!editable && tab !== 'Con trỏ'" class="mt-4 grid gap-5" role="tabpanel" :aria-labelledby="`tab-${tab}`">
                        <template v-if="tab === 'Bộ lông'">
                            <label class="field">
                                <span>Tên</span>
                                <input v-model="title" type="text" maxlength="40" class="input" />
                            </label>
                            <div class="field">
                                <span>Loài</span>
                                <div class="flex flex-wrap gap-1.5">
                                    <button v-for="[id, n] in speciesList" :key="id" type="button" class="chip" :class="fields[0] === id && 'chip-on'" :aria-pressed="fields[0] === id" @click="set(0, id)">{{ n }}</button>
                                </div>
                            </div>
                            <div class="field">
                                <span>Kiểu lông</span>
                                <div class="flex flex-wrap gap-1.5">
                                    <button v-for="[id, n] in patterns" :key="id" type="button" class="chip" :class="fields[1] === id && 'chip-on'" :aria-pressed="fields[1] === id" @click="set(1, id)">{{ n }}</button>
                                </div>
                            </div>
                            <div class="field">
                                <span>Màu lông <code>{{ hex(fields[2]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in furs" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[2] === c" @click="set(2, c)" />
                                    <input type="color" :value="hex(fields[2])" aria-label="Màu lông tuỳ chọn" class="swatch-pick" @input="set(2, unhex(($event.target as HTMLInputElement).value))" />
                                </div>
                            </div>
                            <div class="field">
                                <span>Màu phụ (vằn, yếm, đốm) <code>{{ hex(fields[3]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in trims" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[3] === c" @click="set(3, c)" />
                                    <input type="color" :value="hex(fields[3])" aria-label="Màu phụ tuỳ chọn" class="swatch-pick" @input="set(3, unhex(($event.target as HTMLInputElement).value))" />
                                </div>
                            </div>
                        </template>

                        <template v-else-if="tab === 'Khuôn mặt'">
                            <label class="field">
                                <span class="flex justify-between">Cỡ mắt <b>{{ pct(slider(10)) }}</b></span>
                                <input type="range" :min="range[0]" :max="range[1]" step="0.01" :value="slider(10)" @input="set(10, ($event.target as HTMLInputElement).value)" />
                            </label>
                            <div class="field">
                                <span>Màu mắt <code>{{ hex(fields[4]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in eyes" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[4] === c" @click="set(4, c)" />
                                    <input type="color" :value="hex(fields[4])" aria-label="Màu mắt tuỳ chọn" class="swatch-pick" @input="set(4, unhex(($event.target as HTMLInputElement).value))" />
                                </div>
                            </div>
                            <label class="flex items-center gap-3 text-[15px] font-semibold">
                                <input type="checkbox" class="toggle" :checked="fields[5] !== '-'" @change="set(5, ($event.target as HTMLInputElement).checked ? '7ab8e8' : '-')" />
                                Hai mắt khác màu
                            </label>
                            <div v-if="fields[5] !== '-'" class="field">
                                <span>Màu mắt trái <code>{{ hex(fields[5]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in eyes" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[5] === c" @click="set(5, c)" />
                                </div>
                            </div>
                        </template>

                        <template v-else-if="tab === 'Dáng'">
                            <label v-for="[i, label] in ([[8, 'Độ mũm mĩm'], [9, 'Cỡ tai'], [11, 'Độ dài đuôi']] as const)" :key="i" class="field">
                                <span class="flex justify-between">{{ label }} <b>{{ pct(slider(i)) }}</b></span>
                                <input type="range" :min="range[0]" :max="range[1]" step="0.01" :value="slider(i)" @input="set(i, ($event.target as HTMLInputElement).value)" />
                            </label>
                        </template>

                        <template v-else-if="tab === 'Phụ kiện'">
                            <div class="field">
                                <span>Đeo gì</span>
                                <div class="flex flex-wrap gap-1.5">
                                    <button v-for="[id, n] in accessories" :key="id" type="button" class="chip" :class="fields[6] === id && 'chip-on'" :aria-pressed="fields[6] === id" @click="set(6, id)">{{ n }}</button>
                                </div>
                            </div>
                            <div class="field">
                                <span>Màu phụ kiện <code>{{ hex(fields[7]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in trims" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[7] === c" @click="set(7, c)" />
                                    <input type="color" :value="hex(fields[7])" aria-label="Màu phụ kiện tuỳ chọn" class="swatch-pick" @input="set(7, unhex(($event.target as HTMLInputElement).value))" />
                                </div>
                            </div>
                        </template>

                        <template v-else-if="tab === 'Sticker'">
                            <div class="field">
                                <span>Nền sân khấu</span>
                                <div class="swatches">
                                    <button v-for="c in backdrops" :key="c" type="button" class="swatch" :style="{ background: c }" :aria-label="`Nền ${c}`" :aria-pressed="stage === c" @click="stage = c" />
                                </div>
                            </div>
                            <label class="field">
                                <span>Câu cửa miệng</span>
                                <input v-model="says" type="text" maxlength="24" class="input" @focus="showSays = true" />
                            </label>
                            <label class="field">
                                <span class="flex justify-between">Độ dày viền <b>{{ Number(fields[12]).toFixed(2) }}</b></span>
                                <input type="range" min="0" max="2" step="0.05" :value="fields[12]" @input="set(12, ($event.target as HTMLInputElement).value)" />
                                <small class="text-muted">Kéo về 0 để bỏ viền.</small>
                            </label>
                            <div class="field">
                                <span>Màu viền <code>{{ hex(fields[13]) }}</code></span>
                                <div class="swatches">
                                    <button v-for="[c, n] in edges" :key="c" type="button" class="swatch" :style="{ background: hex(c) }" :aria-label="n" :title="n" :aria-pressed="fields[13] === c" @click="set(13, c)" />
                                </div>
                            </div>
                        </template>

                        <template v-else>
                            <div class="field">
                                <span>Khi bạn rảnh tay, bạn nhỏ chơi với</span>
                                <div class="flex flex-wrap gap-1.5">
                                    <button v-for="t in toys" :key="t.kind" type="button" class="chip" :class="petToy === t.kind && 'chip-on'" :aria-pressed="petToy === t.kind" @click="setToy(t.kind)">{{ t.label }}</button>
                                </div>
                            </div>
                            <label class="flex items-center gap-3 text-[15px] font-semibold">
                                <input v-model="petVisible" type="checkbox" class="toggle" />
                                Hiện bạn nhỏ chạy theo chuột trên trang
                            </label>
                            <label class="flex items-center gap-3 text-[15px] font-semibold">
                                <input type="checkbox" class="toggle" :checked="soundOn" @change="toggleSound" />
                                Âm thanh
                            </label>
                            <p class="text-[13.5px] text-muted">Trong app desktop còn chỉnh được cỡ, tốc độ, né khi gõ phím và giờ ngủ trong phần cài đặt.</p>
                        </template>
                    </fieldset>
                </div>
            </div>
        </section>
    </div>
</template>

<style scoped>
@reference "../style.css";
.icon-btn {
    @apply flex size-10 items-center justify-center rounded-full border border-line bg-paper hover:bg-sky disabled:opacity-40;
}
.btn-ghost {
    @apply rounded-full border border-line bg-paper px-4 py-2 text-[14px] font-semibold hover:bg-sky;
}
.btn-main {
    @apply rounded-full bg-ginger px-4 py-2 text-[14px] font-bold text-on-accent shadow-[0_3px_0_var(--c-accent-fg)] hover:brightness-105 active:translate-y-px active:shadow-none;
}
.chip {
    @apply rounded-full border border-line bg-paper px-3 py-1.5 text-[13.5px] font-semibold hover:bg-sky disabled:opacity-50;
}
.chip-on {
    @apply border-ink bg-ink text-cream hover:bg-ink;
}
.field {
    @apply grid gap-2 text-[15px] font-semibold;
}
.field code {
    @apply ml-1 font-mono text-[12px] font-normal text-muted;
}
.input {
    @apply rounded-xl border border-line bg-cream px-3 py-2 font-normal outline-none focus:border-ginger;
}
.swatches {
    @apply flex flex-wrap items-center gap-2;
}
.swatch {
    @apply size-9 rounded-full border-2 border-paper shadow-[0_0_0_1px_var(--c-line-strong)];
}
.swatch[aria-pressed='true'] {
    @apply shadow-[0_0_0_2px_var(--c-text)];
}
.swatch-pick {
    @apply size-9 cursor-pointer rounded-full border border-line bg-transparent p-0.5;
}
.toggle {
    @apply size-5 accent-ginger;
}
input[type='range'] {
    @apply w-full accent-ginger;
}
fieldset:disabled {
    @apply opacity-60;
}
.studio :focus-visible {
    @apply outline-2 outline-offset-2 outline-ginger;
}
</style>
