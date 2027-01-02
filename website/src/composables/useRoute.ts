import { ref } from 'vue'

const base = import.meta.env.BASE_URL

function current(): string {
    const p = location.pathname
    return (p.startsWith(base) ? p.slice(base.length) : p.replace(/^\//, '')).replace(/\/$/, '')
}

/** Các trang riêng của trang web, ngoài tài liệu. */
export const PAGES = ['', 'characters', 'studio', 'download']

const path = ref(current())
window.addEventListener('popstate', () => (path.value = current()))

/** Bộ định tuyến nhỏ: các trang trong `PAGES` và /docs/<nhóm>/<trang>. */
export function useRoute() {
    function navigate(href: string) {
        const url = new URL(href, location.href)
        if (url.pathname === location.pathname && url.hash) {
            history.pushState(null, '', url)
            document.getElementById(decodeURIComponent(url.hash.slice(1)))?.scrollIntoView()
            return
        }
        history.pushState(null, '', url)
        path.value = current()
        requestAnimationFrame(() => {
            const el = url.hash && document.getElementById(decodeURIComponent(url.hash.slice(1)))
            if (el) el.scrollIntoView()
            else window.scrollTo(0, 0)
        })
    }

    /** Bắt cú bấm vào liên kết nội bộ để không tải lại trang. */
    function onLinkClick(e: MouseEvent) {
        if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return
        const a = (e.target as HTMLElement).closest('a')
        if (!a || a.target || a.origin !== location.origin || !a.pathname.startsWith(base)) return
        const inner = a.pathname.slice(base.length)
        if (!PAGES.includes(inner.replace(/\/$/, '')) && !inner.startsWith('docs')) return
        e.preventDefault()
        navigate(a.href)
    }

    return { path, navigate, onLinkClick }
}
