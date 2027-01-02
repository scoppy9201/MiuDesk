<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import { DOCS, characters, galleryNames, groups, speciesList } from '../data/content'
import { petName, setName } from '../composables/usePet'

const isPicked = (n: string) => petName.value.trim().toLowerCase() === n.toLowerCase()

// Nền pastel cho từng thẻ, cùng bảng màu với phần chọn nhân vật trong app.
const BACKDROPS = ['#fbe4ea', '#dcf1e8', '#dfe9fa', '#faf0cf', '#fde5d3', '#ebe3f7']
function backdrop(name: string) {
    let sum = 0
    for (const b of new TextEncoder().encode(name)) sum += b
    return BACKDROPS[sum % BACKDROPS.length]
}

/** Bỏ dấu tiếng Việt để gõ "ho con" vẫn ra "Hổ con". */
const fold = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'd').toLowerCase()

const PAGE = 15
const query = ref('')
const group = ref<string | null>(null)
const limit = ref(PAGE)
watch([query, group], () => (limit.value = PAGE))

const shown = computed(() => {
    const q = fold(query.value.trim())
    return characters.filter(
        (c) => (!group.value || c.group === group.value) && (!q || fold(`${c.name} ${c.species} ${c.group} ${c.note}`).includes(q)),
    )
})
const visible = computed(() => shown.value.slice(0, limit.value))
const count = (g: string) => characters.filter((c) => c.group === g).length
const intro = `${characters.length} nhân vật dựng sẵn thuộc ${speciesList.length} loài, từ mèo mướp tới ong, bò sữa và nhóm anh hùng khoác áo choàng. Bấm vào một con để nó chạy theo chuột của bạn ngay trên trang này.`
</script>

<template>
    <section id="gallery" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <SectionHead title="Chọn bạn đồng hành" :body="intro" />
            <a :href="`${DOCS}/guide/cat-names`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Danh sách nhân vật</a>
        </div>

        <div class="mt-10 flex flex-wrap items-center gap-3">
            <label class="relative w-full sm:w-72">
                <span class="sr-only">Tìm nhân vật</span>
                <svg viewBox="0 0 16 16" class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted" aria-hidden="true">
                    <circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.5" fill="none" />
                    <path d="m10.5 10.5 3 3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
                </svg>
                <input
                    v-model="query"
                    type="search"
                    placeholder="Tìm theo tên, loài hay tính cách"
                    class="w-full rounded-full border border-line bg-paper py-2 pr-4 pl-9 text-sm outline-none focus:border-ginger"
                />
            </label>
            <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Lọc theo nhóm">
                <button
                    type="button"
                    role="radio"
                    :aria-checked="group === null"
                    class="rounded-full border px-3.5 py-1.5 text-[13px] transition-colors"
                    :class="group === null ? 'border-ink bg-ink text-cream' : 'border-line bg-paper hover:bg-sky'"
                    @click="group = null"
                >
                    Tất cả <span class="opacity-60">{{ characters.length }}</span>
                </button>
                <button
                    v-for="g in groups"
                    :key="g"
                    type="button"
                    role="radio"
                    :aria-checked="group === g"
                    class="rounded-full border px-3.5 py-1.5 text-[13px] transition-colors"
                    :class="group === g ? 'border-ink bg-ink text-cream' : 'border-line bg-paper hover:bg-sky'"
                    @click="group = g"
                >
                    {{ g }} <span class="opacity-60">{{ count(g) }}</span>
                </button>
            </div>
        </div>

        <ul class="mt-6 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5" aria-label="Chọn nhân vật">
            <li v-for="c in visible" :key="c.name">
                <button
                    type="button"
                    class="group flex h-full w-full flex-col overflow-hidden rounded-2xl border bg-paper text-left transition-[transform,box-shadow] hover:-translate-y-0.5 hover:shadow-[0_6px_20px_#2b1e1614] focus-visible:outline-2 focus-visible:outline-ginger"
                    :class="isPicked(c.name) ? 'border-ginger ring-2 ring-ginger/60' : 'border-line'"
                    :aria-pressed="isPicked(c.name)"
                    @click="setName(c.name)"
                >
                    <span class="m-2 mb-0 flex h-36 items-end justify-center overflow-hidden rounded-xl" :style="{ background: backdrop(c.name) }">
                        <CatPortrait :name="c.name" :kind="0" :size="0.9" :animate="false" />
                    </span>
                    <span class="flex flex-1 flex-col gap-1 px-3 pt-2.5 pb-3">
                        <span class="flex items-center justify-between gap-2">
                            <span class="text-[15px] font-semibold">{{ c.name }}</span>
                            <span class="rounded-full bg-sky px-2 py-0.5 text-[11.5px] text-muted">{{ c.species }}</span>
                        </span>
                        <span class="line-clamp-2 text-[12.5px] leading-snug text-muted">{{ c.note }}</span>
                    </span>
                </button>
            </li>
        </ul>

        <p v-if="!shown.length" class="mt-8 rounded-xl border border-dashed border-line p-8 text-center text-sm text-muted">
            Không có nhân vật nào khớp "{{ query }}". Thử gõ tên loài như "cáo" hay "ong".
        </p>
        <div v-else class="mt-8 flex flex-wrap items-center justify-center gap-4 text-sm text-muted">
            <span>Đang hiện {{ visible.length }} / {{ shown.length }}</span>
            <button
                v-if="visible.length < shown.length"
                type="button"
                class="rounded-full border border-line bg-paper px-5 py-2 font-medium text-ink hover:bg-sky"
                @click="limit += PAGE"
            >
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
    </section>
</template>
