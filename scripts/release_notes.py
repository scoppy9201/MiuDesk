#!/usr/bin/env python3
"""In phần nhật ký của một phiên bản trong CHANGELOG.md, dùng làm nội dung GitHub Release.

    python3 scripts/release_notes.py v0.2.0 notes.md

Không có tệp đích thì in ra màn hình.

Không thấy mục `## 0.2.0` thì báo lỗi, để không phát hành một bản thiếu ghi chú.
"""

import sys
from pathlib import Path


def section(text: str, version: str) -> str | None:
    want = version.removeprefix("v").strip()
    lines, found = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            if found:
                break
            found = line[3:].strip() == want
            continue
        if found:
            lines.append(line)
    if not found:
        return None
    return "\n".join(lines).strip() + "\n"


def main() -> int:
    sys.stderr.reconfigure(encoding="utf-8")
    if len(sys.argv) not in (2, 3):
        print("Cách dùng: release_notes.py <phiên bản> [tệp đích]", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent.parent
    notes = section((root / "CHANGELOG.md").read_text(encoding="utf-8"), sys.argv[1])
    if not notes or not notes.strip():
        print(f"CHANGELOG.md không có mục cho {sys.argv[1]}", file=sys.stderr)
        return 1
    if len(sys.argv) == 3:
        # Ghi thẳng ra tệp UTF-8: chuyển hướng qua PowerShell có thể làm hỏng dấu tiếng Việt.
        Path(sys.argv[2]).write_text(notes, encoding="utf-8")
    else:
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stdout.write(notes)
    return 0


if __name__ == "__main__":
    sys.exit(main())
