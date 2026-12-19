#!/usr/bin/env python3

import os
import struct
import sys
from pathlib import Path


def check_qml_delimiters(text: str) -> list[str]:
    pairs = {")": "(", "]": "[", "}": "{"}
    stack: list[tuple[str, int, int]] = []
    errors: list[str] = []
    quote = ""
    escaped = False
    line_comment = False
    block_comment = False
    line = 1
    column = 0
    index = 0

    while index < len(text):
        char = text[index]
        next_char = text[index + 1] if index + 1 < len(text) else ""
        column += 1

        if char == "\n":
            line += 1
            column = 0
            line_comment = False
            if quote and quote != "`":
                errors.append(f"line {line - 1}: unterminated string")
                quote = ""
            index += 1
            continue

        if line_comment:
            index += 1
            continue
        if block_comment:
            if char == "*" and next_char == "/":
                block_comment = False
                index += 2
                column += 1
            else:
                index += 1
            continue
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = ""
            index += 1
            continue
        if char == "/" and next_char == "/":
            line_comment = True
            index += 2
            column += 1
            continue
        if char == "/" and next_char == "*":
            block_comment = True
            index += 2
            column += 1
            continue
        if char in ('"', "'", "`"):
            quote = char
        elif char in "([{":
            stack.append((char, line, column))
        elif char in ")]}":
            if not stack or stack[-1][0] != pairs[char]:
                errors.append(f"line {line}, column {column}: unexpected {char}")
            else:
                stack.pop()
        index += 1

    if quote:
        errors.append(f"line {line}: unterminated string")
    if block_comment:
        errors.append(f"line {line}: unterminated block comment")
    for delimiter, open_line, open_column in stack:
        errors.append(f"line {open_line}, column {open_column}: unclosed {delimiter}")
    return errors


def validate_project(root: Path) -> list[str]:
    errors: list[str] = []
    required = [
        "shell/shell.qml",
        "shell/AeroBar.qml",
        "shell/StartMenu.qml",
        "hyprland/aero.conf",
        "assets/aero-wallpaper.png",
        "scripts/run.sh",
        "scripts/install.sh",
    ]
    for relative in required:
        if not (root / relative).is_file():
            errors.append(f"missing file: {relative}")

    qml_files = sorted((root / "shell").glob("*.qml"))
    for path in qml_files:
        text = path.read_text(encoding="utf-8")
        for error in check_qml_delimiters(text):
            errors.append(f"{path.relative_to(root)}: {error}")
        for line_number, line in enumerate(text.splitlines(), 1):
            if line != line.rstrip():
                errors.append(f"{path.relative_to(root)}:{line_number}: trailing whitespace")

    for relative in ("scripts/run.sh", "scripts/install.sh"):
        path = root / relative
        if path.is_file() and not os.access(path, os.X_OK):
            errors.append(f"not executable: {relative}")

    wallpaper = root / "assets/aero-wallpaper.png"
    if wallpaper.is_file():
        data = wallpaper.read_bytes()
        if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
            errors.append("assets/aero-wallpaper.png: invalid PNG header")
        else:
            width, height = struct.unpack(">II", data[16:24])
            if width < 1 or height < 1:
                errors.append("assets/aero-wallpaper.png: invalid dimensions")

    return errors


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    errors = validate_project(root)
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    count = len(list((root / "shell").glob("*.qml")))
    print(f"Validated {count} QML files, project files, and wallpaper")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
