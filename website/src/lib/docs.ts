import MarkdownIt from 'markdown-it'

// Tài liệu lấy thẳng từ thư mục docs/ của repository, nên trang web và GitHub luôn khớp nhau.
const sources = import.meta.glob('../../../docs/**/*.md', {
    query: '?raw',
    import: 'default',
    eager: true,
}) as Record<string, string>

export const groups = [
    { id: 'guide', label: 'Hướng dẫn' },
    { id: 'development', label: 'Phát triển' },
] as const

export interface Heading {
    id: string
    text: string
    level: number
}

export interface DocPage {
    group: string
    slug: string
    title: string
    order: number
    body: string
}

/** Chuyển tiêu đề tiếng Việt thành mã neo: "Cài đặt nhanh" → "cai-dat-nhanh". */
export function slugify(text: string): string {
    return text
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .replace(/đ/g, 'd')
        .replace(/Đ/g, 'D')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-|-$/g, '')
}

function parse(path: string, raw: string): DocPage {
    const [, group, slug] = path.match(/docs\/([^/]+)\/([^/]+)\.md$/) ?? []
    const meta: Record<string, string> = {}
    let body = raw
    const fm = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n/)
    if (fm) {
        for (const line of fm[1].split(/\r?\n/)) {
            const i = line.indexOf(':')
            if (i > 0) meta[line.slice(0, i).trim()] = line.slice(i + 1).trim()
        }
        body = raw.slice(fm[0].length)
    }
    return { group, slug, title: meta.title ?? slug, order: Number(meta.order ?? 99), body }
}

export const pages: DocPage[] = Object.entries(sources)
    .map(([path, raw]) => parse(path, raw))
    .sort((a, b) => a.order - b.order)

export function findPage(group: string, slug: string): DocPage | undefined {
    return pages.find((p) => p.group === group && p.slug === slug)
}

export function pageHref(p: { group: string; slug: string }): string {
    return `${import.meta.env.BASE_URL}docs/${p.group}/${p.slug}`
}

const REPO_BLOB = 'https://github.com/scoppy9201/MiuDesk/blob/main/'

export function render(page: DocPage): { html: string; headings: Heading[] } {
    const md = new MarkdownIt({ html: false, linkify: true, typographer: false })
    const headings: Heading[] = []

    md.core.ruler.push('anchors', (state) => {
        const used = new Set<string>()
        state.tokens.forEach((tok, i) => {
            if (tok.type !== 'heading_open') return
            const text = state.tokens[i + 1].content
            let id = slugify(text) || 'muc'
            while (used.has(id)) id += '-1'
            used.add(id)
            tok.attrSet('id', id)
            const level = Number(tok.tag.slice(1))
            if (level === 2 || level === 3) headings.push({ id, text, level })
        })
    })

    // Liên kết .md tương đối → đường dẫn trang tài liệu; tệp khác trong repo → GitHub.
    const defaultLink = md.renderer.rules.link_open
    md.renderer.rules.link_open = (tokens, idx, options, env, self) => {
        const tok = tokens[idx]
        const href = String(tok.attrGet('href') ?? '')
        if (!/^[a-z]+:|^#/.test(href)) {
            const [file, hash] = href.split('#')
            const url = new URL(file, `https://x/docs/${page.group}/`)
            const doc = url.pathname.match(/^\/docs\/([^/]+)\/([^/]+)\.md$/)
            if (doc) tok.attrSet('href', pageHref({ group: doc[1], slug: doc[2] }) + (hash ? `#${hash}` : ''))
            else tok.attrSet('href', REPO_BLOB + url.pathname.slice(1))
        } else if (/^https?:/.test(href)) {
            tok.attrSet('target', '_blank')
            tok.attrSet('rel', 'noopener')
        }
        return defaultLink ? defaultLink(tokens, idx, options, env, self) : self.renderToken(tokens, idx, options)
    }

    const html = md.render(page.body)
    return { html, headings }
}
