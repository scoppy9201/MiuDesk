<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import DesktopProps from './DesktopProps.vue'
import WinTitleBar from './WinTitleBar.vue'
import { DOCS, RELEASES, characters, foods, stateLabels, suggestedNames, toys } from '../data/content'
import { petDescription, petFailed, petFood, petName, petReady, petState, petToy, feed, setName, setToy, soundOn, toggleSound } from '../composables/usePet'

const base = import.meta.env.BASE_URL
// Đủ loài trong một hàng ngắn.
const heroPicks = ['Miu', 'Cam Cam', 'Bánh Bao', 'Trúc', 'Bò Sữa', 'Ủn Ỉn', 'Mật Ngọt', 'Vòi Vòi']
const heroLineup = heroPicks.map((n) => characters.find((c) => c.name === n)!)
const status = computed(() =>
    petFailed.value ? 'Trình duyệt này chưa chạy được WebAssembly' : petReady.value ? stateLabel() : 'Đang gọi mèo…',
)
// Lúc ăn vặt (17) thì nói theo món của loài: mèo nhai cá, cún gặm xương...
const food = computed(() => foods[petFood.value] ?? foods[0])
function stateLabel() {
    return petState.value === 17 ? food.value.eating : stateLabels[petState.value]
}
const shown = computed(() => petName.value.trim() || 'Miu')

const copied = ref(false)
async function copyLink() {
    await navigator.clipboard.writeText(location.href)
    copied.value = true
    setTimeout(() => (copied.value = false), 1600)
}
function roll() {
    let next = petName.value
    while (next === petName.value) next = suggestedNames[Math.floor(Math.random() * suggestedNames.length)]
    setName(next)
}

const clock = ref('')
const today = ref('')
let timer = 0
function tickClock() {
    const now = new Date()
    clock.value = now.toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })
    today.value = now.toLocaleDateString('vi-VN')
}
onMounted(() => {
    tickClock()
    timer = window.setInterval(tickClock, 15000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 pt-12 sm:px-6 md:pt-16">
        <div class="grid items-center gap-10 lg:grid-cols-[1.05fr_1fr]">
            <div>
                <p class="inline-flex items-center gap-2 rounded-full bg-leaf/12 px-3.5 py-1.5 text-[15px] font-extrabold text-leaf">
                    <span class="size-2 rounded-full bg-leaf" /> Miễn phí, mã nguồn mở
                </p>
                <h1 class="mt-5 text-[3rem] leading-[1.02] text-balance sm:text-[4rem] xl:text-[4.9rem]">Bạn nhỏ chạy theo con trỏ của bạn</h1>
                <p class="mt-6 max-w-xl text-[19px] leading-relaxed text-muted">
                    {{ characters.length }} nhân vật thuộc 24 loài sống ngay trên màn hình Windows. Chạy theo chuột, ngồi chờ khi bạn dừng tay, rình vồ khi bạn trêu và cuộn tròn ngủ khi bạn đi vắng. Chuột vẫn bấm xuyên qua như thường.
                </p>
                <div class="mt-8 flex flex-wrap gap-3">
                    <a :href="RELEASES" class="btn btn-primary text-[18px]">
                        <svg viewBox="0 0 16 16" class="size-5" aria-hidden="true"><path d="M8 2v8m0 0L4.5 6.5M8 10l3.5-3.5M2.5 13.5h11" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" /></svg>
                        Tải cho Windows
                    </a>
                    <a :href="`${base}?studio=${encodeURIComponent(shown)}&edit=1`" class="btn text-[18px]">Tự tạo bạn nhỏ</a>
                </div>
                <p class="mt-5 text-[15px] font-semibold text-muted">Windows 10 và 11 · Không quảng cáo, không thu thập dữ liệu</p>
            </div>

            <div class="relative">
                <div class="relative overflow-hidden rounded-[2.5rem] border-[3px] border-ink bg-[#c8ece4] shadow-[8px_8px_0_var(--c-text)] [background-image:radial-gradient(#00000014_1.5px,transparent_1.5px)] [background-size:22px_22px]">
                    <span class="absolute top-5 left-6 rounded-full bg-paper px-4 py-1.5 text-[16px] font-black shadow-[0_3px_0_#00000020]">{{ shown }}</span>
                    <span class="absolute top-5 right-6 rounded-full bg-ink px-3.5 py-1.5 text-[14px] font-extrabold text-cream" aria-live="polite">{{ status }}</span>
                    <div class="flex h-[23rem] items-end justify-center pb-8 sm:h-[26rem]">
                        <CatPortrait :name="shown" :kind="3" :size="1.9" />
                    </div>
                </div>
                <ul class="mt-6 flex flex-wrap justify-center gap-2" aria-label="Đổi nhân vật">
                    <li v-for="c in heroLineup" :key="c.name">
                        <button
                            type="button"
                            class="grid size-[3.6rem] place-items-center overflow-hidden rounded-full border-[3px] bg-paper transition-transform hover:-translate-y-1"
                            :class="shown.toLowerCase() === c.name.toLowerCase() ? 'border-ink' : 'border-line hover:border-sky-deep'"
                            :title="`${c.name} (${c.species})`"
                            :aria-label="c.name"
                            :aria-pressed="shown.toLowerCase() === c.name.toLowerCase()"
                            @click="setName(c.name)"
                        >
                            <span class="-mb-3 block [&_canvas]:!h-[56px] [&_canvas]:!w-[66px]">
                                <CatPortrait :name="c.name" :kind="0" :size="0.5" :animate="false" />
                            </span>
                        </button>
                    </li>
                </ul>
            </div>
        </div>

        <h2 class="mt-24 text-center text-[2.4rem] leading-tight sm:text-[3rem]">Thử ngay trên màn hình nhỏ này</h2>
        <p class="mx-auto mt-3 max-w-2xl text-center text-[18px] text-muted">Đặt tên, chọn đồ chơi, cho ăn. Bạn nhỏ cũng đang chạy theo chuột của bạn khắp trang.</p>

        <!-- Màn hình thu nhỏ -->
        <div class="relative mt-10 overflow-hidden rounded-[2.5rem] border-[3px] border-ink bg-[#e8dccf] shadow-[8px_8px_0_var(--c-text)]">
            <DesktopProps />

            <div class="relative grid min-h-[33rem] gap-6 p-5 pt-36 pb-24 sm:p-8 sm:pt-36 sm:pb-24 md:grid-cols-[1.15fr_1fr] lg:pl-28">
                <div class="relative self-start">
                    <div class="absolute -top-[9.6rem] right-4 z-10">
                        <CatPortrait :name="shown" :kind="3" :size="1.05" />
                    </div>
                    <div class="overflow-hidden rounded-lg border border-black/10 bg-paper shadow-[0_8px_32px_#00000030]">
                        <WinTitleBar title="Tên mèo" :maximize="false" />
                        <form class="px-5 pt-2 pb-5" @submit.prevent>
                            <label for="hero-name" class="text-[13px] text-muted">Gõ một cái tên, mèo đổi ngay theo tên đó</label>
                            <div class="mt-2 flex gap-2">
                                <input
                                    id="hero-name"
                                    :value="petName"
                                    maxlength="40"
                                    placeholder="Miu"
                                    autocomplete="off"
                                    class="min-w-0 flex-1 rounded-md border border-line border-b-muted/60 bg-sky px-3 py-1.5 text-[15px] outline-none focus:border-b-2 focus:border-b-ginger focus:bg-paper"
                                    @input="setName(($event.target as HTMLInputElement).value)"
                                />
                                <button type="button" class="rounded-md border border-line bg-sky px-3.5 text-[13px] hover:bg-paper" @click="roll">Tên khác</button>
                            </div>
                            <p class="mt-3 min-h-10 text-[13px] leading-relaxed" aria-live="polite">{{ petDescription }}</p>
                            <div class="mt-3 flex flex-wrap items-center gap-1.5 text-[13px]" role="radiogroup" aria-label="Đồ chơi khi rảnh">
                                <span class="mr-1 text-muted">Đồ chơi khi rảnh</span>
                                <button
                                    v-for="t in toys"
                                    :key="t.kind"
                                    type="button"
                                    role="radio"
                                    :aria-checked="petToy === t.kind"
                                    class="rounded-md border px-2.5 py-0.5"
                                    :class="petToy === t.kind ? 'border-ginger bg-sky' : 'border-line hover:bg-sky'"
                                    @click="setToy(t.kind)"
                                >
                                    {{ t.label }}
                                </button>
                            </div>
                            <div class="mt-3 flex flex-wrap gap-2">
                                <button type="button" class="rounded-md border border-line bg-sky px-3 py-1 text-[13px] hover:bg-paper" @click="feed">{{ food.feed }}</button>
                                <label class="flex items-center gap-2.5 text-[13px]">
                                    <input type="checkbox" class="win-switch" :checked="soundOn" @change="toggleSound" />
                                    Tiếng mèo
                                </label>
                                <button type="button" class="ml-auto rounded-md px-2.5 py-1 text-[13px] text-ginger-deep hover:bg-ink/5" @click="copyLink">
                                    {{ copied ? 'Đã chép liên kết' : 'Chép liên kết chia sẻ' }}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>

                <div class="hidden self-end overflow-hidden rounded-lg border border-black/10 bg-paper shadow-[0_8px_32px_#00000030] md:block">
                    <WinTitleBar title="Thử ngay trên trang này" :maximize="false" />
                    <ul class="space-y-2 px-5 pt-2 pb-4 text-[13px]">
                        <li><strong class="font-semibold">Rê chuột</strong> khắp trang, mèo chạy theo.</li>
                        <li><strong class="font-semibold">Lắc lư chuột</strong> sát mèo để nó rình rồi vồ.</li>
                        <li><strong class="font-semibold">Bấm vào mèo</strong> để vuốt ve, bấm chuột phải thì bị vả.</li>
                        <li><strong class="font-semibold">Giữ và kéo</strong> để xách mèo đi, lắc mạnh là mèo chóng mặt.</li>
                        <li><strong class="font-semibold">Lăn chuột</strong> trên mèo, mèo nằm ngửa giơ chân.</li>
                        <li><strong class="font-semibold">Để yên nửa phút</strong>, mèo ngáp rồi ngủ.</li>
                    </ul>
                    <p class="flex items-center gap-2 border-t border-line px-5 py-2.5 text-[13px]" aria-live="polite">
                        <span class="size-2 rounded-full bg-leaf" />
                        <span class="text-muted">Trạng thái:</span> <span class="font-semibold">{{ status }}</span>
                    </p>
                </div>
            </div>

            <div class="pointer-events-none absolute inset-x-0 bottom-[2.75rem] [container-type:inline-size]" aria-hidden="true">
                <div class="stroll w-max [--stroll:calc(100cqw-15rem)]">
                    <CatPortrait name="Bơ" :kind="1" :size="0.8" />
                </div>
            </div>

            <!-- Thanh tác vụ kiểu Windows 11 -->
            <div class="absolute inset-x-0 bottom-0 flex h-12 items-center border-t border-black/5 bg-paper/85 px-3 backdrop-blur-xl">
                <div class="mx-auto flex items-center gap-1">
                    <span class="grid size-10 place-items-center rounded-md hover:bg-ink/5">
                        <svg viewBox="0 0 20 20" class="size-5" aria-hidden="true"><circle cx="10" cy="10" r="7.5" fill="none" stroke="var(--c-accent-fg)" stroke-width="2" /><circle cx="10" cy="10" r="3" fill="var(--c-accent)" /></svg>
                    </span>
                    <span class="hidden h-8 w-48 items-center gap-2 rounded-full border border-line bg-sky px-3 text-xs text-muted sm:flex">
                        <svg viewBox="0 0 16 16" class="size-3.5" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.3" /><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.3" /></svg>
                        Tìm kiếm
                    </span>
                    <span class="grid size-10 place-items-center rounded-md hover:bg-ink/5"><svg viewBox="0 0 48 40" class="h-5 w-6" aria-hidden="true"><path d="M2 6a3 3 0 0 1 3-3h13l4 4h21a3 3 0 0 1 3 3v25a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3z" fill="#f4b73f" /></svg></span>
                    <span class="relative grid size-10 place-items-center rounded-md bg-ink/5">
                        <img :src="`${base}favicon.svg`" alt="" class="size-5" />
                        <span class="absolute bottom-0.5 h-[3px] w-4 rounded-full bg-ginger" />
                    </span>
                </div>
                <div class="absolute right-2 flex items-center gap-1 text-[11px]">
                    <span class="relative hidden rounded-md px-2 py-1.5 hover:bg-ink/5 sm:block">
                        <span class="absolute right-0 bottom-10 rounded-md border border-line bg-paper px-2.5 py-1 text-xs whitespace-nowrap shadow-[0_4px_16px_#00000024]">MiuDesk: {{ shown }} {{ status.toLowerCase() }}</span>
                        <img :src="`${base}favicon.svg`" alt="MiuDesk ở khay hệ thống" class="size-4" />
                    </span>
                    <span class="rounded-md px-2 py-1.5">VIE</span>
                    <span class="rounded-md px-2 py-0.5 text-right leading-tight tabular-nums">{{ clock }}<br />{{ today }}</span>
                </div>
            </div>
        </div>
    </section>
</template>
