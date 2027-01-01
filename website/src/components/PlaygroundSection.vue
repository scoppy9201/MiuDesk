<script setup lang="ts">
import { ref } from 'vue'
import { suggestedNames, stateLabels } from '../data/content'
import { petDescription, petName, petState, petVisible, setName, soundOn, toggleSound } from '../composables/usePet'

const copied = ref(false)
function randomName() {
    const pick = suggestedNames[Math.floor(Math.random() * suggestedNames.length)]
    setName(`${pick} ${Math.floor(Math.random() * 100)}`)
}
async function copyLink() {
    await navigator.clipboard.writeText(location.href)
    copied.value = true
    setTimeout(() => (copied.value = false), 1600)
}
</script>

<template>
    <section id="playground" class="mx-auto max-w-7xl px-6 py-24">
        <div class="grid gap-12 md:grid-cols-2">
            <div>
                <h2 class="text-3xl font-extrabold tracking-tight md:text-4xl">Sân chơi</h2>
                <p class="mt-4 max-w-md text-muted">
                    Mỗi cái tên là một chú mèo riêng: màu lông, kiểu lông, màu mắt, dáng người và phụ kiện. Cùng tên thì luôn ra cùng một con, nên bạn có thể gửi mèo của mình cho bạn bè.
                </p>
                <ul class="mt-6 space-y-2 text-sm text-muted">
                    <li><strong class="text-ink">Rê chuột lắc lư sát mèo</strong> để nó phục xuống rình rồi vồ.</li>
                    <li><strong class="text-ink">Bấm trúng mèo</strong> để làm nó giật mình.</li>
                    <li><strong class="text-ink">Để yên một lúc</strong>: mèo ngồi, ngáp, liếm chân, rồi cuộn tròn ngủ.</li>
                </ul>
            </div>
            <div class="rounded-3xl bg-paper p-6 ring-1 ring-line">
                <label for="cat-name" class="text-sm font-semibold">Đặt tên cho mèo</label>
                <div class="mt-3 flex gap-2">
                    <input
                        id="cat-name"
                        :value="petName"
                        maxlength="40"
                        placeholder="Ví dụ: Miu"
                        class="min-w-0 flex-1 rounded-full bg-cream px-4 py-2 ring-1 ring-line outline-none focus:ring-2 focus:ring-ginger"
                        @input="setName(($event.target as HTMLInputElement).value)"
                    />
                    <button type="button" class="rounded-full px-4 py-2 text-sm font-semibold ring-1 ring-line hover:ring-ink/30" @click="randomName">
                        Ngẫu nhiên
                    </button>
                </div>
                <p class="mt-3 min-h-6 text-sm text-muted" aria-live="polite">{{ petDescription }}</p>
                <div class="mt-2 flex flex-wrap gap-2">
                    <button
                        v-for="n in suggestedNames.slice(0, 6)"
                        :key="n"
                        type="button"
                        class="rounded-full px-3 py-1 text-xs ring-1 transition"
                        :class="petName === n ? 'bg-ink text-cream ring-ink' : 'ring-line hover:ring-ink/30'"
                        @click="setName(n)"
                    >
                        {{ n }}
                    </button>
                    <button type="button" class="ml-auto text-xs font-semibold text-ginger-deep hover:underline" @click="copyLink">
                        {{ copied ? 'Đã sao chép!' : 'Sao chép liên kết' }}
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
