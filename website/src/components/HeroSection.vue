<script setup lang="ts">
import { computed } from 'vue'
import CatPortrait from './CatPortrait.vue'
import { DOCS, RELEASES, stateLabels, stats, suggestedNames } from '../data/content'
import { petDescription, petFailed, petName, petReady, petState, setName } from '../composables/usePet'

const status = computed(() =>
    petFailed.value ? 'Trình duyệt chưa chạy được WebAssembly' : petReady.value ? stateLabels[petState.value] : 'Đang gọi mèo…',
)
const shown = computed(() => petName.value.trim() || 'Miu')

function roll() {
    let next = petName.value
    while (next === petName.value) next = suggestedNames[Math.floor(Math.random() * suggestedNames.length)]
    setName(`${next} ${Math.floor(Math.random() * 90) + 10}`)
}
</script>

<template>
    <section class="relative overflow-hidden">
        <div class="pointer-events-none absolute -top-40 right-[-10%] size-[38rem] rounded-full bg-ginger/15 blur-3xl" />
        <div class="relative mx-auto grid max-w-7xl items-center gap-14 px-6 pt-16 pb-24 lg:grid-cols-[1.1fr_1fr] lg:pt-24">
            <div>
                <p class="mb-6 inline-flex items-center gap-2 rounded-full bg-paper px-3 py-1 text-xs font-semibold text-ginger-deep ring-1 ring-line">
                    Mã nguồn mở · Viết bằng Rust · Tiếng Việt
                </p>
                <h1 class="text-5xl leading-[1.05] font-extrabold tracking-tight md:text-6xl xl:text-[4.25rem]">
                    Gõ một cái tên,<br />
                    <span class="text-ginger-deep">đón một chú mèo.</span>
                </h1>
                <p class="mt-6 max-w-xl text-lg leading-relaxed text-muted">
                    MiuDesk là chú mèo nhỏ sống trên màn hình: chạy theo con trỏ, ngồi chờ khi bạn dừng tay, rình vồ khi bạn
                    trêu và cuộn tròn ngủ khi bạn đi vắng. Nhẹ, không cản việc.
                </p>

                <form class="mt-9 flex max-w-lg gap-2 rounded-full bg-paper p-1.5 ring-1 ring-line focus-within:ring-2 focus-within:ring-ginger" @submit.prevent>
                    <label for="hero-name" class="sr-only">Tên mèo</label>
                    <span class="hidden items-center pl-4 text-sm font-semibold text-muted sm:flex">Tên mèo</span>
                    <input
                        id="hero-name"
                        :value="petName"
                        maxlength="40"
                        placeholder="Miu"
                        autocomplete="off"
                        class="min-w-0 flex-1 bg-transparent px-3 text-lg font-semibold outline-none"
                        @input="setName(($event.target as HTMLInputElement).value)"
                    />
                    <button type="button" class="rounded-full bg-ink px-5 py-2.5 text-sm font-semibold text-cream transition hover:-translate-y-0.5" @click="roll">
                        Đổi tên ngẫu nhiên
                    </button>
                </form>

                <div class="mt-6 flex flex-wrap gap-3">
                    <a :href="RELEASES" class="rounded-full bg-ginger px-6 py-3 font-semibold text-ink shadow-[0_6px_0_#c9651f55] transition hover:-translate-y-0.5">
                        Tải cho Windows
                    </a>
                    <a :href="`${DOCS}/guide/introduction`" class="rounded-full px-6 py-3 font-semibold ring-1 ring-line hover:bg-paper">Bắt đầu</a>
                </div>

                <dl class="mt-12 flex flex-wrap gap-x-10 gap-y-4">
                    <div v-for="s in stats" :key="s.label">
                        <dt class="sr-only">{{ s.label }}</dt>
                        <dd class="text-3xl font-extrabold">{{ s.value }}</dd>
                        <dd class="text-sm text-muted">{{ s.label }}</dd>
                    </div>
                </dl>
            </div>

            <div class="relative">
                <div class="relative rounded-[2rem] bg-paper p-6 ring-1 ring-line shadow-[0_40px_80px_-40px_#7a4a2a66]">
                    <div class="flex items-center justify-between">
                        <div class="flex gap-1.5">
                            <span class="size-3 rounded-full bg-[#f2b8a8]" />
                            <span class="size-3 rounded-full bg-[#f4d79a]" />
                            <span class="size-3 rounded-full bg-[#b9d9a6]" />
                        </div>
                        <span class="rounded-full bg-cream px-3 py-1 text-xs font-semibold ring-1 ring-line">{{ shown }}</span>
                    </div>
                    <div class="mt-2 flex h-72 items-center justify-center overflow-hidden rounded-3xl bg-[radial-gradient(circle_at_50%_80%,#f6dcc0,transparent_60%)]">
                        <CatPortrait :name="shown" :kind="3" :size="2.2" />
                    </div>
                    <p class="min-h-12 text-center text-sm text-muted" aria-live="polite">{{ petDescription }}</p>
                    <div class="mt-4 flex items-center gap-3 rounded-2xl bg-cream px-4 py-3 ring-1 ring-line" aria-live="polite">
                        <span class="relative flex size-2.5">
                            <span class="absolute inline-flex size-full animate-ping rounded-full bg-leaf opacity-60" />
                            <span class="relative inline-flex size-2.5 rounded-full bg-leaf" />
                        </span>
                        <span class="text-sm"><span class="text-muted">Mèo trên trang:</span> <strong>{{ status }}</strong></span>
                    </div>
                </div>
                <p class="mt-4 text-center text-sm text-muted">Rê chuột khắp trang, mèo đang theo bạn đấy.</p>
            </div>
        </div>
    </section>
</template>
