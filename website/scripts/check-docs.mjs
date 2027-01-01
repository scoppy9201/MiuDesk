// Kiểm tra docs/: mỗi trang có frontmatter title/order, tên tệp tiếng Anh dạng kebab-case,
// liên kết tương đối trỏ tới tệp có thật. Chạy: npm run docs:check
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const docs = join(root, 'docs')
const groups = ['guide', 'development']
const errors = []

function walk(dir) {
    return readdirSync(dir).flatMap((n) => {
        const p = join(dir, n)
        return statSync(p).isDirectory() ? walk(p) : [p]
    })
}

for (const dir of readdirSync(docs)) {
    if (dir === 'media') continue
    if (!groups.includes(dir)) errors.push(`docs/${dir}: nhóm lạ, chỉ dùng ${groups.join(', ')}`)
}

for (const file of walk(docs)) {
    const rel = relative(root, file).replaceAll('\\', '/')
    if (rel.startsWith('docs/media/')) {
        if (!/^docs\/media\/[a-z0-9]+(-[a-z0-9]+)*\.(png|webp|gif|jpg)$/.test(rel)) {
            errors.push(`${rel}: ảnh phải có tên tiếng Anh, chữ thường, nối bằng gạch ngang`)
        }
        continue
    }
    if (!/^docs\/[a-z]+\/[a-z0-9]+(-[a-z0-9]+)*\.md$/.test(rel)) {
        errors.push(`${rel}: tên tệp phải là tiếng Anh, chữ thường, nối bằng gạch ngang`)
        continue
    }
    const text = readFileSync(file, 'utf8')
    const fm = text.match(/^---\r?\n([\s\S]*?)\r?\n---/)
    if (!fm) errors.push(`${rel}: thiếu frontmatter`)
    else {
        if (!/^title: .+/m.test(fm[1])) errors.push(`${rel}: thiếu title`)
        if (!/^order: \d+/m.test(fm[1])) errors.push(`${rel}: thiếu order`)
    }
    const body = text.replace(/```[\s\S]*?```/g, '')
    for (const [, href] of body.matchAll(/\]\(([^)\s]+)\)/g)) {
        if (/^[a-z]+:|^#/.test(href)) continue
        const target = resolve(dirname(file), href.split('#')[0])
        if (!existsSync(target)) errors.push(`${rel}: liên kết hỏng ${href}`)
    }
}

if (errors.length) {
    console.error(errors.map((e) => `lỗi: ${e}`).join('\n'))
    process.exit(1)
}
console.log(`Tài liệu ổn: ${walk(docs).length} trang.`)
