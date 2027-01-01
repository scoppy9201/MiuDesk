<script setup lang="ts">
import { palettes, stateLabels } from '../data/content'
import { petPalette, petState, petVisible, setPalette, soundOn, toggleSound } from '../composables/usePet'
</script>

<template>
    <section id="san-choi" class="mx-auto max-w-6xl px-6 py-24">
        <div class="grid gap-12 md:grid-cols-2">
            <div>
                <h2 class="text-3xl font-extrabold tracking-tight md:text-4xl">Sân chơi</h2>
                <p class="mt-4 max-w-md text-muted">
                    Đổi màu lông ngay trên trang. Trong ứng dụng, bạn sẽ chọn được cả phụ kiện, kích thước và tốc độ.
                </p>
                <ul class="mt-6 space-y-2 text-sm text-muted">
                    <li><strong class="text-ink">Rê chuột lắc lư sát mèo</strong> để nó phục xuống rình rồi vồ.</li>
                    <li><strong class="text-ink">Bấm trúng mèo</strong> để làm nó giật mình.</li>
                    <li><strong class="text-ink">Để yên một lúc</strong>: mèo ngồi, ngáp, liếm chân, rồi cuộn tròn ngủ.</li>
                </ul>
            </div>
            <div class="rounded-3xl bg-paper p-6 ring-1 ring-line">
                <p class="text-sm font-semibold">Màu lông</p>
                <div class="mt-3 flex flex-wrap gap-3">
                    <button
                        v-for="(p, i) in palettes"
                        :key="p.name"
                        type="button"
                        class="flex items-center gap-2.5 rounded-full py-1.5 pr-4 pl-1.5 text-sm ring-1 transition"
                        :class="petPalette === i ? 'bg-ink text-cream ring-ink' : 'ring-line hover:ring-ink/30'"
                        :aria-pressed="petPalette === i"
                        @click="setPalette(i)"
                    >
                        <span class="size-6 rounded-full ring-2 ring-white/70" :style="{ background: p.swatch }" />
                        {{ p.name }}
                    </button>
                </div>
                <div class="mt-6 flex items-center justify-between">
                    <p class="text-sm font-semibold">Âm thanh</p>
                    <button
                        type="button"
                        class="rounded-full px-4 py-1.5 text-sm font-semibold ring-1 transition"
                        :class="soundOn ? 'bg-ink text-cream ring-ink' : 'ring-line hover:ring-ink/30'"
                        :aria-pressed="soundOn"
                        @click="toggleSound"
                    >
                        {{ soundOn ? 'Đang bật tiếng' : 'Bật tiếng mèo' }}
                    </button>
                </div>
                <div class="mt-4 flex items-center justify-between rounded-2xl bg-cream px-4 py-3 ring-1 ring-line">
                    <span class="text-sm">
                        Trạng thái: <strong>{{ petVisible ? stateLabels[petState] : 'Đang tạm ẩn' }}</strong>
                    </span>
                    <button type="button" class="text-sm font-semibold text-ginger-deep hover:underline" @click="petVisible = !petVisible">
                        {{ petVisible ? 'Tạm ẩn mèo' : 'Gọi mèo về' }}
                    </button>
                </div>
            </div>
        </div>
    </section>
</template>
