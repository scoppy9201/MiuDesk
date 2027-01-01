#!/usr/bin/env python3
"""Review chất lượng phần mã Rust mới thêm so với một commit gốc.

Dùng:  python3 scripts/review.py [gốc]
  gốc mặc định là điểm rẽ nhánh với origin/dev (hoặc origin/main).
  Trong CI: python3 scripts/review.py HEAD^1

Chỉ soát các dòng mới thêm, nên mã cũ không làm PR bị chặn.
Lỗi (chặn PR):  dbg!, todo!, unimplemented!; `unsafe` thiếu chú thích `// AN TOÀN:`;
                `#[allow(...)]` thiếu lý do.
Nhắc nhở:        unwrap() ngoài kiểm thử và ví dụ; println!/eprintln! trong crate thư viện;
                hàm có dòng mới dài quá 120 dòng.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
from dataclasses import dataclass, field

MAX_FN_LINES = 120
LIBRARY_PREFIXES = ("crates/miu-core/", "crates/miu-render/", "crates/miu-audio/", "crates/miu-config/", "crates/miu-platform/")
IN_CI = bool(os.environ.get("GITHUB_ACTIONS"))


@dataclass
class Report:
    errors: int = 0
    warnings: int = 0
    lines: list[str] = field(default_factory=list)

    def add(self, level: str, path: str, line: int, msg: str) -> None:
        if level == "error":
            self.errors += 1
        else:
            self.warnings += 1
        if IN_CI:
            self.lines.append(f"::{level} file={path},line={line}::{msg}")
        else:
            tag = "LỖI" if level == "error" else "nhắc"
            self.lines.append(f"{tag}: {path}:{line}: {msg}")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True, encoding="utf-8").stdout


def default_base() -> str:
    for ref in ("origin/dev", "origin/main"):
        try:
            return git("merge-base", ref, "HEAD").strip()
        except subprocess.CalledProcessError:
            continue
    return "HEAD~1"


def added_lines(base: str) -> dict[str, set[int]]:
    """Số dòng (trong bản hiện tại) được thêm hoặc sửa, theo từng tệp .rs."""
    diff = git("diff", "-U0", "--no-color", "--no-renames", "--diff-filter=AM", base, "--", "*.rs")
    result: dict[str, set[int]] = {}
    path = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
            if path:
                result.setdefault(path, set())
        elif line.startswith("@@") and path:
            m = re.search(r"\+(\d+)(?:,(\d+))?", line)
            if m:
                start, count = int(m.group(1)), int(m.group(2) or "1")
                result[path].update(range(start, start + count))
    return result


def strip_strings(code: str) -> str:
    """Bỏ nội dung chuỗi và chú thích để không bắt nhầm."""
    code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
    return code.split("//", 1)[0]


def test_start(lines: list[str]) -> int:
    for i, line in enumerate(lines, 1):
        if line.strip().startswith("#[cfg(test)]"):
            return i
    return len(lines) + 1


def functions(lines: list[str]) -> list[tuple[str, int, int]]:
    """(tên, dòng đầu, dòng cuối) của các hàm, đếm ngoặc nhọn đơn giản."""
    found = []
    i = 0
    while i < len(lines):
        m = re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|async\s+|unsafe\s+|extern\s+\"C\"\s+)*fn\s+(\w+)", lines[i])
        if not m:
            i += 1
            continue
        depth, started, j = 0, False, i
        while j < len(lines):
            code = strip_strings(lines[j])
            depth += code.count("{") - code.count("}")
            started = started or "{" in code
            if started and depth <= 0:
                break
            if not started and code.rstrip().endswith(";"):
                break  # khai báo hàm không có thân
            j += 1
        if started:
            found.append((m.group(1), i + 1, j + 1))
        i += 1
    return found


def review_file(path: str, changed: set[int], report: Report) -> None:
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except OSError:
        return
    tests_from = test_start(lines)
    in_tests_or_examples = "/tests/" in path or "/examples/" in path or "/benches/" in path
    is_library = path.startswith(LIBRARY_PREFIXES)

    for n in sorted(changed):
        if n > len(lines):
            continue
        raw = lines[n - 1]
        code = strip_strings(raw)
        prev = lines[n - 2] if n >= 2 else ""
        test_code = in_tests_or_examples or n >= tests_from

        for mac in ("dbg!", "todo!", "unimplemented!"):
            if re.search(rf"\b{re.escape(mac)}\s*\(", code):
                report.add("error", path, n, f"Còn `{mac}`: xoá trước khi gộp.")
        # `#[unsafe(no_mangle)]` là thuộc tính, không phải khối unsafe.
        unsafe_code = re.sub(r"#\[unsafe\(", "", code)
        if re.search(r"\bunsafe\b", unsafe_code) and "AN TOÀN" not in raw and "AN TOÀN" not in prev:
            report.add("error", path, n, "Khối `unsafe` cần chú thích `// AN TOÀN:` ngay phía trên, giải thích vì sao đúng.")
        if re.match(r"\s*#!?\[allow\(", raw) and "//" not in raw and not prev.strip().startswith("//"):
            report.add("error", path, n, "`#[allow(...)]` cần chú thích lý do (cùng dòng hoặc dòng trên).")
        if not test_code and re.search(r"\.unwrap\(\)", code):
            report.add("warning", path, n, "`unwrap()` có thể làm ứng dụng sập: xử lý lỗi hoặc dùng `expect` kèm lý do.")
        if is_library and not test_code and re.search(r"\b(e?println)!\s*\(", code):
            report.add("warning", path, n, "Crate thư viện không nên in ra console: trả lỗi để nơi gọi quyết định.")

    for name, start, end in functions(lines):
        length = end - start + 1
        if length > MAX_FN_LINES and changed & set(range(start, end + 1)) and start < tests_from:
            report.add("warning", path, start, f"Hàm `{name}` dài {length} dòng (> {MAX_FN_LINES}): cân nhắc tách nhỏ.")


def main() -> int:
    # Console Windows mặc định không phải UTF-8.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    base = sys.argv[1] if len(sys.argv) > 1 and sys.argv[1] else default_base()
    changes = added_lines(base)
    report = Report()
    for path, changed in sorted(changes.items()):
        review_file(path, changed, report)
    for line in report.lines:
        print(line)
    files = len(changes)
    print(f"Review {files} tệp Rust so với {base[:12]}: {report.errors} lỗi, {report.warnings} nhắc nhở.")
    return 1 if report.errors else 0


if __name__ == "__main__":
    sys.exit(main())
