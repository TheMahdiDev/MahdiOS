#!/usr/bin/env python3
"""Rename the OS: replace `vibeOS` branding and `vibe-*` / `vibe_*` crate names.

Usage (run from anywhere; operates on the cloned repo next to this script's parent):
  python3 rename_os.py NEWNAME            # from current brand -> NEWNAME
  python3 rename_os.py NEWNAME --from OLD # explicit source brand (stem, e.g. vibe)

Rules applied to all text files:
  vibeOS -> MahdiOS      (all case spellings of the display name)
  vibe-gfx -> mahdi-gfx  (crate names in Cargo.toml / deps)
  vibe_gfx -> mahdi_gfx  (crate identifiers in Rust `use` statements)
"""
import sys, os

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "vibeOS")
EXTS = {".rs", ".toml", ".md", ".lock", ".conf", ".sh", ".yml", ".yaml", ".json",
        ".txt", ".gitignore", ".toolchain", ".py", ".c", ".h", ".xml", ".svg"}
NAMES = {"rust-toolchain.toml", ".gitignore", "LICENSE"}

def iter_files():
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in (".git", "target")]
        for fn in filenames:
            ext = os.path.splitext(fn)[1].lower()
            if ext in EXTS or fn in NAMES:
                yield os.path.join(dirpath, fn)

def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)
    new = sys.argv[1].strip()
    old = "vibe"
    if "--from" in sys.argv:
        old = sys.argv[sys.argv.index("--from") + 1].strip().lower()
    if not new.isalnum():
        print("error: the new name must be alphanumeric (letters/digits), e.g. MahdiOS")
        sys.exit(2)

    stem = new.lower()  # mahdi
    display = new[0].upper() + new[1:]  # MahdiOS display stem

    # Order matters: longest / most specific first.
    rules = [
        (old + "OS", display + "OS"),                    # vibeOS  -> MahdiOS
        (old[0].upper() + old[1:] + "OS", display + "OS"),  # VibeOS -> MahdiOS
        (old.upper() + "OS", display.upper() + "OS"),    # VIBEOS  -> MAHDIOS
        (old.lower() + "os", stem + "os"),               # vibeos  -> mahdios
        (old + "-", stem + "-"),                         # vibe-gfx -> mahdi-gfx
        (old + "_", stem + "_"),                         # vibe_gfx -> mahdi_gfx
    ]

    changed = 0
    for path in iter_files():
        try:
            with open(path, "r", encoding="utf-8", newline="") as f:
                src = f.read()
        except (UnicodeDecodeError, PermissionError):
            continue
        out = src
        for a, b in rules:
            out = out.replace(a, b)
        if out != src:
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(out)
            changed += 1
            print(f"  updated {os.path.relpath(path, ROOT)}")
    print(f"done: {changed} files updated ({old}* -> {display}*)")

if __name__ == "__main__":
    main()
