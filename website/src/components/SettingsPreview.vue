<script setup lang="ts">
import { DOCS } from '../data/content'
const base = import.meta.env.BASE_URL

const points = [
    { title: 'Không có nút Lưu', body: 'Kéo thanh trượt là mèo to lên, chạy nhanh hơn ngay trên màn hình.' },
    { title: 'Một tệp JSON', body: 'Mọi thứ nằm ở %APPDATA%\\MiuDesk\\config.json, sửa tay cũng được.' },
    { title: 'Chạy cùng Windows', body: 'Tick một ô là mèo có mặt mỗi lần bạn mở máy, không cần quyền quản trị.' },
]
</script>

<template>
    <section class="mx-auto grid max-w-7xl items-center gap-14 px-4 py-28 sm:px-6 lg:grid-cols-[1fr_auto]">
        <div class="max-w-xl">
            <h2 class="text-4xl leading-tight md:text-6xl">Cài đặt gọn trong một cửa sổ</h2>
            <p class="mt-4 text-lg leading-relaxed text-muted">
                Bấm chuột phải vào biểu tượng mèo ở khay hệ thống, chọn Cài đặt. Đây là ảnh chụp thật của cửa sổ đó trên Windows 11.
            </p>
            <dl class="mt-10 space-y-6">
                <div v-for="p in points" :key="p.title" class="grid gap-1 sm:grid-cols-[11rem_1fr]">
                    <dt class="font-display text-lg font-extrabold">{{ p.title }}</dt>
                    <dd class="leading-relaxed text-muted">{{ p.body }}</dd>
                </div>
            </dl>
            <a :href="`${DOCS}/guide/configuration`" class="mt-8 inline-block text-sm font-semibold text-ginger-deep underline decoration-2 underline-offset-4">
                Xem đầy đủ các tuỳ chọn
            </a>
        </div>

        <figure class="mx-auto">
            <img
                :src="`${base}screenshots/settings.png`"
                alt="Cửa sổ Cài đặt MiuDesk: tên mèo, kích thước, tốc độ, âm lượng, chạy cùng Windows"
                width="421"
                height="636"
                loading="lazy"
                class="w-[24rem] rounded-lg shadow-[0_40px_80px_-30px_#2b1e1699] ring-1 ring-black/10"
            />
            <figcaption class="mt-3 text-center text-sm text-muted">Ảnh chụp từ bản 0.1 trên Windows 11</figcaption>
        </figure>
    </section>
</template>
