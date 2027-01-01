<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import DesktopProps from './DesktopProps.vue'
import WinTitleBar from './WinTitleBar.vue'
import { DOCS, RELEASES, stateLabels, suggestedNames } from '../data/content'
import { petDescription, petFailed, petName, petReady, petState, setName, soundOn, toggleSound } from '../composables/usePet'

const status = computed(() =>
    petFailed.value ? 'Trình duyệt này chưa chạy được WebAssembly' : petReady.value ? stateLabels[petState.value] : 'Đang gọi mèo…',
)
const base = import.meta.env.BASE_URL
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
let timer = 0
const today = ref('')
function tickClock() {
    today.value = new Date().toLocaleDateString('vi-VN')
    clock.value = new Date().toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })
}
onMounted(() => {
    tickClock()
    timer = window.setInterval(tickClock, 15000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 pt-12 sm:px-6 md:pt-20">
        <div class="mx-auto max-w-3xl text-center">
            <h1 class="text-[2.9rem] leading-[1.02] font-extrabold text-balance sm:text-6xl md:text-[5rem]">
                Một chú mèo nhỏ sống trên màn hình của bạn
            </h1>
            <p class="mx-auto mt-6 max-w-xl text-lg leading-relaxed text-muted">
                Mèo chạy theo con trỏ, ngồi chờ khi bạn dừng tay, rình vồ khi bạn trêu và cuộn tròn ngủ khi bạn đi vắng. Chuột vẫn
                bấm xuyên qua, công việc không bị cản.
            </p>
            <div class="mt-8 flex flex-wrap justify-center gap-3">
                <a :href="RELEASES" class="rounded-full bg-ginger px-7 py-3.5 font-semibold text-ink shadow-[0_5px_0_var(--color-ginger-deep)] transition hover:translate-y-0.5 hover:shadow-[0_3px_0_var(--color-ginger-deep)]">
                    Tải cho Windows
                </a>
                <a :href="`${DOCS}/guide/introduction`" class="rounded-full bg-paper px-7 py-3.5 font-semibold ring-1 ring-line hover:ring-ink/30">
                    Đọc hướng dẫn
                </a>
            </div>
        </div>

        <!-- Màn hình thu nhỏ: hình nền, hai cửa sổ, thanh tác vụ và mèo đi dạo. -->
        <div class="relative mt-14 overflow-hidden rounded-[28px] bg-[#f9e7d2] ring-1 ring-sky-deep/60 shadow-[0_50px_100px_-50px_#2b1e1688]">
            <DesktopProps />

            <div class="relative grid min-h-[34rem] gap-6 p-5 pt-36 pb-28 sm:p-8 sm:pt-36 sm:pb-28 md:grid-cols-[1.15fr_1fr] lg:pl-28">
                <!-- Cửa sổ đặt tên -->
                <div class="relative self-start">
                    <div class="absolute -top-[9.6rem] right-4 z-10">
                        <CatPortrait :name="shown" :kind="3" :size="1.05" />
                    </div>
                    <div class="overflow-hidden rounded-lg bg-paper shadow-[0_20px_40px_-20px_#2b1e1666] ring-1 ring-ink/10">
                        <WinTitleBar title="Tên mèo của bạn" />
                        <form class="p-5" @submit.prevent>
                            <label for="hero-name" class="text-sm text-muted">Gõ một cái tên, mèo đổi ngay theo tên đó</label>
                            <div class="mt-2 flex gap-2">
                                <input
                                    id="hero-name"
                                    :value="petName"
                                    maxlength="40"
                                    placeholder="Miu"
                                    autocomplete="off"
                                    class="min-w-0 flex-1 rounded-lg bg-cream px-3 py-2 font-display text-2xl font-bold ring-1 ring-line outline-none focus:ring-2 focus:ring-ginger"
                                    @input="setName(($event.target as HTMLInputElement).value)"
                                />
                                <button type="button" class="rounded-lg bg-ink px-4 text-sm font-semibold text-white hover:bg-ink/85" @click="roll">
                                    Tên khác
                                </button>
                            </div>
                            <p class="mt-3 min-h-10 text-sm leading-relaxed" aria-live="polite">{{ petDescription }}</p>
                            <div class="mt-4 flex flex-wrap gap-2 border-t border-line pt-4">
                                <button type="button" class="rounded-lg px-3 py-1.5 text-sm font-semibold ring-1 transition" :class="soundOn ? 'bg-ink text-white ring-ink' : 'ring-line hover:ring-ink/30'" :aria-pressed="soundOn" @click="toggleSound">
                                    {{ soundOn ? 'Đang bật tiếng mèo' : 'Bật tiếng mèo' }}
                                </button>
                                <button type="button" class="rounded-lg px-3 py-1.5 text-sm font-semibold ring-1 ring-line hover:ring-ink/30" @click="copyLink">
                                    {{ copied ? 'Đã chép liên kết' : 'Chép liên kết chia sẻ' }}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>

                <!-- Cửa sổ trạng thái -->
                <div class="hidden self-end overflow-hidden rounded-lg bg-paper/95 shadow-[0_20px_40px_-20px_#2b1e1666] ring-1 ring-ink/10 md:block">
                    <WinTitleBar title="Thử ngay trên trang này" />
                    <ul class="space-y-2.5 p-5 text-sm">
                        <li><strong>Rê chuột</strong> khắp trang, mèo chạy theo.</li>
                        <li><strong>Lắc lư chuột</strong> sát mèo để nó rình rồi vồ.</li>
                        <li><strong>Bấm trúng mèo</strong> để nó giật mình.</li>
                        <li><strong>Để yên nửa phút</strong>, mèo ngáp rồi ngủ.</li>
                    </ul>
                    <p class="flex items-center gap-2 border-t border-line px-5 py-3 text-sm" aria-live="polite">
                        <span class="size-2 rounded-full bg-leaf" />
                        <span class="text-muted">Mèo đang:</span> <strong>{{ status }}</strong>
                    </p>
                </div>
            </div>

            <!-- Mèo đi dạo trên mép thanh tác vụ -->
            <div class="pointer-events-none absolute inset-x-0 bottom-[2.6rem] [container-type:inline-size]" aria-hidden="true">
                <div class="stroll w-max [--stroll:calc(100cqw-15rem)]">
                    <CatPortrait name="Bơ" :kind="1" :size="0.8" />
                </div>
            </div>

            <!-- Thanh tác vụ kiểu Windows 11 -->
            <div class="absolute inset-x-0 bottom-0 flex h-12 items-center border-t border-white/40 bg-[#fbf3ea]/80 px-3 text-ink backdrop-blur-xl">
                <div class="mx-auto flex items-center gap-1.5">
                    <span class="grid size-9 place-items-center rounded-md hover:bg-black/5">
                        <svg viewBox="0 0 20 20" class="size-5"><circle cx="10" cy="10" r="7.5" fill="none" stroke="#c9651f" stroke-width="2" /><circle cx="10" cy="10" r="3" fill="#ef8f3c" /></svg>
                    </span>
                    <span class="hidden h-8 w-44 items-center gap-2 rounded-full bg-white/70 px-3 text-xs text-muted ring-1 ring-black/5 sm:flex">
                        <svg viewBox="0 0 16 16" class="size-3.5"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.5" /><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.5" /></svg>
                        Tìm kiếm
                    </span>
                    <span class="grid size-9 place-items-center rounded-md"><svg viewBox="0 0 48 40" class="h-5 w-6"><path d="M2 6a3 3 0 0 1 3-3h13l4 4h21a3 3 0 0 1 3 3v25a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3z" fill="#f4b73f" /></svg></span>
                    <span class="relative grid size-9 place-items-center rounded-md bg-white/60">
                        <img :src="`${base}favicon.svg`" alt="" class="size-5" />
                        <span class="absolute bottom-0.5 h-0.5 w-3 rounded-full bg-ginger-deep" />
                    </span>
                </div>
                <div class="absolute right-3 flex items-center gap-3 text-[11px]">
                    <span class="relative hidden sm:block">
                        <span class="absolute right-0 bottom-9 rounded-md bg-paper px-3 py-1.5 whitespace-nowrap shadow-lg ring-1 ring-line">{{ shown }}: {{ status.toLowerCase() }}</span>
                        <img :src="`${base}favicon.svg`" alt="MiuDesk ở khay hệ thống" class="size-4" />
                    </span>
                    <span>VIE</span>
                    <span class="text-right leading-tight tabular-nums">{{ clock }}<br />{{ today }}</span>
                </div>
            </div>
        </div>
    </section>
</template>
