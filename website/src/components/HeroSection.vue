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
                    <a :href="`${base}characters?studio=${encodeURIComponent(shown)}&edit=1`" class="btn text-[18px]">Tự tạo bạn nhỏ</a>
                </div>
                <p class="mt-5 text-[15px] font-semibold text-muted">Windows 10 và 11 · Không quảng cáo, không thu thập dữ liệu</p>
            </div>

            <div class="relative">
                <div class="relative overflow-hidden rounded-[2.5rem] border-[3px] border-ink bg-[#c8ece4] shadow-[8px_8px_0_var(--c-text)] [background-image:radial-gradient(#00000014_1.5px,transparent_1.5px)] [background-size:22px_22px]">
                    <span class="absolute top-5 left-6 rounded-full bg-paper px-4 py-1.5 text-[16px] font-black shadow-[0_3px_0_#00000020]">{{ shown }}</span>
                    <span class="absolute top-5 right-6 rounded-full bg-ink px-3.5 py-1.5 text-[14px] font-extrabold text-cream" aria-live="polite">{{ status }}</span>
                    <div class="relative flex h-[23rem] items-center justify-center sm:h-[26rem]">
                        <span class="absolute bottom-[4.2rem] h-6 w-52 rounded-[50%] bg-ink/10 blur-[6px]" aria-hidden="true" />
                        <div class="relative translate-y-3"><CatPortrait :name="shown" :kind="0" :size="2.1" /></div>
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

    </section>
</template>
