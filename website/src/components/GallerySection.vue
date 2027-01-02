<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import StudioDialog from './StudioDialog.vue'
import { DOCS, characters, galleryNames, groups, speciesList } from '../data/content'
import { applyStyle, petName, petReady, setName, styleOf } from '../composables/usePet'
import { backdrop, fold, loadStyles, removeStyle, type SavedStyle } from '../lib/styles'

const isPicked = (n: string) => petName.value.trim().toLowerCase() === n.toLowerCase()

const MINE = 'Kiểu của tôi'
const PAGE = 16
const query = ref('')
const group = ref<string | null>(null)
const limit = ref(PAGE)
watch([query, group], () => (limit.value = PAGE))

const mine = ref<SavedStyle[]>(loadStyles())
const matches = (text: string) => {
    const q = fold(query.value.trim())
    return !q || fold(text).includes(q)
}
const shown = computed(() =>
    group.value === MINE ? [] : characters.filter((c) => (!group.value || c.group === group.value) && matches(`${c.name} ${c.species} ${c.group} ${c.note}`)),
)
const shownMine = computed(() => (!group.value || group.value === MINE ? mine.value.filter((s) => matches(`${s.name} ${s.species}`)) : []))
const visible = computed(() => shown.value.slice(0, limit.value))
const total = computed(() => characters.length + mine.value.length)
const count = (g: string) => characters.filter((c) => c.group === g).length

// Hộp thoại xưởng: xem thử nhân vật dựng sẵn, hoặc chỉnh một bản sao.
const studio = ref<{ name: string; style: string; editable: boolean; species: string } | null>(null)
function preview(name: string, species: string) {
    studio.value = { name, style: styleOf(name), editable: false, species }
}
function edit(name: string, species: string, style?: string) {
    const own = mine.value.some((s) => s.name === name)
    studio.value = { name: own ? name : `${name} của tôi`, style: style ?? styleOf(name), editable: true, species }
}
function fromPreview() {
    const s = studio.value
    if (s) edit(s.name, s.species, s.style)
}
function onSaved() {
    mine.value = loadStyles()
}
function forget(name: string) {
    removeStyle(name)
    mine.value = loadStyles()
}
// Liên kết ?studio=Tên (thêm &edit=1 để chỉnh) mở thẳng xưởng cho nhân vật đó.
const wanted = new URLSearchParams(location.search)
watch(
    petReady,
    (ready) => {
        const name = wanted.get('studio')
        const c = name && characters.find((x) => x.name === name)
        if (!ready || !c) return
        if (wanted.get('edit')) edit(c.name, c.species)
        else preview(c.name, c.species)
    },
    { immediate: true },
)
const intro = `${characters.length} nhân vật dựng sẵn thuộc ${speciesList.length} loài. Xem thử từng bạn ở mọi động tác, hoặc chỉnh một bản sao theo ý mình rồi cho nó chạy theo chuột ngay trên trang.`
</script>

<template>
    <section id="gallery" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <SectionHead title="Chọn bạn đồng hành" :body="intro" />
            <a :href="`${DOCS}/guide/cat-names`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Danh sách nhân vật</a>
        </div>

        <label class="relative mt-10 block">
            <span class="sr-only">Tìm nhân vật</span>
            <svg viewBox="0 0 16 16" class="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-muted" aria-hidden="true">
                <circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.5" fill="none" />
                <path d="m10.5 10.5 3 3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
            </svg>
            <input
                v-model="query"
                type="search"
                placeholder="Tìm theo tên hoặc loài"
                class="w-full rounded-2xl border border-line bg-paper py-3.5 pr-4 pl-12 text-[15px] outline-none focus:border-ginger focus-visible:ring-2 focus-visible:ring-ginger/40"
            />
        </label>
        <div class="mt-4 flex flex-wrap items-center gap-2" role="radiogroup" aria-label="Lọc theo nhóm">
            <button type="button" role="radio" :aria-checked="group === null" class="filter" :class="group === null && 'filter-on'" @click="group = null">Tất cả</button>
            <button v-for="g in groups" :key="g" type="button" role="radio" :aria-checked="group === g" class="filter" :class="group === g && 'filter-on'" @click="group = g">
                {{ g }}
            </button>
            <button type="button" role="radio" :aria-checked="group === MINE" class="filter" :class="group === MINE && 'filter-on'" @click="group = MINE">
                {{ MINE }} <span v-if="mine.length" class="ml-1 rounded-full bg-[#d8f0e4] px-1.5 text-[12px] text-ink">{{ mine.length }}</span>
            </button>
            <span class="ml-auto text-[14px] text-muted" aria-live="polite">Khớp <b class="text-ink">{{ shown.length + shownMine.length }} / {{ total }}</b></span>
        </div>

        <template v-if="shownMine.length">
            <h3 class="mt-10 flex items-center gap-2 text-xl font-bold">{{ MINE }} <span class="rounded-full bg-[#d8f0e4] px-2 text-sm">{{ shownMine.length }}</span></h3>
            <ul class="mt-4 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-4" :aria-label="MINE">
                <li v-for="s in shownMine" :key="s.name" class="card" :class="isPicked(s.name) && 'card-on'">
                    <div class="card-art" :style="{ background: backdrop(s.name) }">
                        <CatPortrait :name="s.name" :style="s.style" :kind="0" :size="1.1" :animate="false" />
                        <button type="button" class="absolute top-3 right-3 rounded-full bg-paper/90 px-2.5 py-1 text-[12.5px] font-semibold hover:bg-paper" :aria-label="`Xoá ${s.name}`" @click="forget(s.name)">Xoá</button>
                    </div>
                    <div class="card-body">
                        <p class="flex items-baseline justify-between gap-2"><b class="text-[18px]">{{ s.name }}</b><span class="text-[13px] text-muted">{{ s.species }}</span></p>
                        <p class="text-[14px] text-muted">Nhân vật bạn tự tạo, lưu trong trình duyệt này.</p>
                        <div class="mt-auto grid grid-cols-2 gap-2 pt-3">
                            <button type="button" class="btn-soft" @click="edit(s.name, s.species, s.style)">Chỉnh sửa</button>
                            <button type="button" class="btn-main" @click="applyStyle(s.name, s.style)">{{ isPicked(s.name) ? 'Đang dùng' : 'Dùng' }}</button>
                        </div>
                    </div>
                </li>
            </ul>
        </template>

        <ul v-if="visible.length" class="mt-8 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-4" aria-label="Nhân vật dựng sẵn">
            <li v-for="c in visible" :key="c.name" class="card" :class="isPicked(c.name) && 'card-on'">
                <div class="card-art" :style="{ background: backdrop(c.name) }">
                    <CatPortrait :name="c.name" :kind="0" :size="1.1" :animate="false" />
                    <span v-if="isPicked(c.name)" class="absolute top-3 right-3 rounded-full bg-ink px-2.5 py-1 text-[12.5px] font-semibold text-cream">Đang chạy theo chuột</span>
                </div>
                <div class="card-body">
                    <p class="flex items-baseline justify-between gap-2"><b class="text-[18px]">{{ c.name }}</b><span class="text-[13px] text-muted">{{ c.species }}</span></p>
                    <p class="line-clamp-2 text-[14px] leading-snug text-muted">{{ c.note }}</p>
                    <div class="mt-auto grid grid-cols-2 gap-2 pt-3">
                        <button type="button" class="btn-soft" :aria-label="`Xem thử ${c.name}`" @click="preview(c.name, c.species)">Xem thử</button>
                        <button type="button" class="btn-main" :aria-label="`Chỉnh sửa ${c.name}`" @click="edit(c.name, c.species)">Chỉnh sửa</button>
                    </div>
                    <button type="button" class="mt-1 text-[13px] text-ginger-deep hover:underline" @click="setName(c.name)">Cho chạy theo chuột</button>
                </div>
            </li>
        </ul>

        <p v-if="!shown.length && !shownMine.length" class="mt-8 rounded-xl border border-dashed border-line p-8 text-center text-sm text-muted">
            <template v-if="group === MINE && !query">Bạn chưa lưu nhân vật nào. Bấm “Chỉnh sửa” trên một thẻ để bắt đầu.</template>
            <template v-else>Không có nhân vật nào khớp "{{ query }}". Thử gõ tên loài như "cáo" hay "ong".</template>
        </p>
        <div v-else-if="shown.length > visible.length" class="mt-8 flex justify-center">
            <button type="button" class="rounded-full border border-line bg-paper px-5 py-2 text-sm font-medium hover:bg-sky" @click="limit += PAGE">
                Xem thêm {{ Math.min(PAGE, shown.length - visible.length) }}
            </button>
        </div>

        <div class="mt-12 rounded-xl border border-line bg-paper p-5">
            <h3 class="text-base">Hoặc đặt một cái tên bất kỳ</h3>
            <p class="mt-1 max-w-prose text-sm text-muted">
                Tên khác với danh sách trên sinh ra một chú mèo riêng: màu lông, kiểu lông, màu mắt và phụ kiện đều do tên quyết định. Cùng tên luôn ra cùng một con.
            </p>
            <ul class="mt-4 flex flex-wrap gap-2" aria-label="Thử vài tên">
                <li v-for="n in galleryNames" :key="n">
                    <button
                        type="button"
                        class="flex items-center gap-1 rounded-lg border py-0.5 pl-0.5 pr-3 text-[13px] transition-colors hover:bg-sky"
                        :class="isPicked(n) ? 'border-ginger bg-sky' : 'border-line'"
                        :aria-pressed="isPicked(n)"
                        @click="setName(n)"
                    >
                        <span class="flex h-12 w-12 items-end [&_canvas]:-mb-2 justify-center overflow-hidden [&_canvas]:!h-[72px] [&_canvas]:!w-[86px] [&_canvas]:max-w-none">
                            <CatPortrait :name="n" :kind="0" :size="0.5" :animate="false" />
                        </span>
                        {{ n }}
                    </button>
                </li>
            </ul>
        </div>
        <StudioDialog
            v-if="studio"
            :key="`${studio.name}-${studio.editable}`"
            :name="studio.name"
            :style="studio.style"
            :editable="studio.editable"
            :species="studio.species"
            @close="studio = null"
            @edit="fromPreview"
            @saved="onSaved"
        />
    </section>
</template>

<style scoped>
@reference "../style.css";
.filter {
    @apply rounded-full border border-line bg-paper px-4 py-2 text-[14.5px] font-semibold hover:bg-sky focus-visible:outline-2 focus-visible:outline-ginger;
}
.filter-on {
    @apply border-ink bg-ink text-cream hover:bg-ink;
}
.card {
    @apply flex flex-col overflow-hidden rounded-3xl border border-line bg-paper transition-shadow hover:shadow-[0_8px_24px_#2b1e1614];
}
.card-on {
    @apply border-2 border-ginger-deep;
}
.card-art {
    @apply relative flex h-48 items-end justify-center overflow-hidden;
}
.card-body {
    @apply flex flex-1 flex-col gap-1.5 px-4 pt-3 pb-4;
}
.btn-soft {
    @apply rounded-xl border border-line bg-paper py-2 text-[14px] font-semibold shadow-[0_2px_0_var(--c-line-strong)] hover:bg-sky focus-visible:outline-2 focus-visible:outline-ginger;
}
.btn-main {
    @apply rounded-xl bg-ginger py-2 text-[14px] font-bold text-on-accent shadow-[0_2px_0_var(--c-accent-fg)] hover:brightness-105 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink;
}
</style>
