<script setup lang="ts">
import SectionHead from './SectionHead.vue'
import { DOCS, speciesList } from '../data/content'

const base = import.meta.env.BASE_URL
const points = [
    { title: `${speciesList.length} loài để bắt đầu`, body: 'Chọn loài, rồi đổi kiểu lông, màu lông, màu viền và màu mắt. Có cả mắt hai màu.' },
    { title: 'Xem ngay trên sân khấu', body: 'Mỗi lần đổi, bạn nhỏ cập nhật tức thì. Bấm các nút động tác để xem nó ngồi, ngủ, lăn hay ăn.' },
    { title: 'Phụ kiện và dáng người', body: 'Khăn, chuông, mũ Noel, áo choàng, mặt nạ. Kéo thanh trượt cho tròn hơn, tai to hơn, đuôi dài hơn.' },
    { title: 'Hoàn tác thoải mái', body: 'Lỡ tay thì Hoàn tác. Ưng rồi thì đặt tên và lưu; nhân vật của bạn nằm cạnh các nhân vật dựng sẵn.' },
]
</script>

<template>
    <section id="studio" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <SectionHead
            title="Tự tạo bạn nhỏ của riêng bạn"
            body="Trong phần cài đặt có một xưởng nhỏ. Cửa sổ tự mở rộng khi bạn vào, sân khấu bên trái, bảng chỉnh bên phải."
        />

        <div class="mt-10 grid items-start gap-8 lg:grid-cols-[1.6fr_1fr]">
            <figure class="overflow-hidden rounded-xl border border-black/10 bg-paper shadow-[0_12px_40px_#2b1e1626]">
                <img
                    :src="`${base}studio.png`"
                    width="1040"
                    height="780"
                    loading="lazy"
                    alt="Trình tạo nhân vật của MiuDesk: sân khấu có chú mèo cam bên trái, lưới chọn loài bên phải"
                    class="block h-auto w-full"
                />
            </figure>

            <div>
                <ol class="grid gap-5">
                    <li v-for="(p, i) in points" :key="p.title" class="flex gap-4">
                        <span class="flex size-8 flex-none items-center justify-center rounded-full bg-sky text-sm font-semibold text-ginger-deep">{{ i + 1 }}</span>
                        <span>
                            <span class="block text-[16px] font-semibold">{{ p.title }}</span>
                            <span class="mt-1 block text-[14.5px] leading-relaxed text-muted">{{ p.body }}</span>
                        </span>
                    </li>
                </ol>
                <a :href="`${DOCS}/guide/usage`" class="mt-8 inline-block rounded-md border border-line bg-paper px-4 py-2 text-sm font-semibold hover:bg-sky">Xem hướng dẫn cài đặt</a>
            </div>
        </div>
    </section>
</template>
