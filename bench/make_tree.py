"""Build, list and remove a generated test tree: 50 folders, 10,000 files.

    py make_tree.py build  [--out FOLDER] [--seed N]
    py make_tree.py list   [--out FOLDER] [--to FILE]
    py make_tree.py remove [--out FOLDER]

The same seed gives the same names, contents and file times. `build` writes a manifest
beside the tree; `remove` deletes only what the manifest lists and only if it is unchanged.
"""
import argparse
import hashlib
import json
import os
import random
import sys
from collections import namedtuple
from pathlib import Path

DEFAULT_OUT = Path(os.environ.get("LOCALAPPDATA", Path.home())) / "project-desk-bench" / "Тестови данни"
FIRST_FILE_TIME = 1_767_225_600  # 2026-01-01 00:00 UTC; each file is one minute later

Plan = namedtuple("Plan", "dirs files cases")  # folders, {path: bytes}, {case: path}

ARCHIVE = "Архив статии"
SPECIAL = "Особени случаи"
PROJECTS = ["Проект Алфа", "Проект Бета", "Проект Гама", "Проект Делта"]
SUBFOLDERS = ["Документи", "Бележки и идеи", "Чернови", "Преводи", "Данни за внос", "Срещи", "Готови текстове"]
LONG_PART = "Много дълго име на папка с интервали и кирилица за проверка на пътища"
WORDS = ("водород наука проект статия анализ енергия бъдеще център данни преглед решение среща план "
         "изследване резултат въпрос отговор бележка описание история природа космос климат ускорител "
         "музей архив език книга учен опит измерване модел система мрежа град море планина").split()


class Refused(Exception):
    """The command would touch something it did not make."""


def plan_tree(seed, file_count=10_000, large_bytes=25 * 2**20):
    rng = random.Random(seed)
    dirs = [ARCHIVE] + [f"{ARCHIVE}/{year}" for year in range(2015, 2027)]
    for project in PROJECTS:
        dirs += [project] + [f"{project}/{sub}" for sub in SUBFOLDERS]
    dirs.append(SPECIAL)
    normal_dirs = list(dirs[:-1])
    deep = SPECIAL
    for i in range(1, 5):
        deep = f"{deep}/{LONG_PART} {i}"
        dirs.append(deep)

    sentences = [" ".join(rng.choices(WORDS, k=rng.randint(6, 16))).capitalize() + "." for _ in range(400)]
    paragraphs = [" ".join(rng.choices(sentences, k=rng.randint(2, 6))) for _ in range(400)]

    def markdown(title, parts):
        out = [f"# {title}", ""]
        for n in range(parts):
            if n % 3 == 0:
                out += [f"## {rng.choice(WORDS).capitalize()} {n // 3 + 1}", ""]
            out += [rng.choice(paragraphs), ""]
        out += ["- [Пример](https://example.com/)", "- [ ] " + rng.choice(sentences), ""]
        return "\n".join(out)

    text = markdown("Особен случай", 6)
    cases = {
        "utf8_bom": f"{SPECIAL}/С BOM.md",
        "crlf": f"{SPECIAL}/Редове CRLF.md",
        "lf": f"{SPECIAL}/Редове LF.md",
        "cp1251": f"{SPECIAL}/Стара кодировка windows-1251.txt",
        "large": f"{SPECIAL}/Необичайно голям файл.md",
        "long_path": f"{deep}/Файл в края на дълъг път.md",
    }
    block = ("\n".join(paragraphs) + "\n").encode("utf-8")
    special = {
        cases["utf8_bom"]: b"\xef\xbb\xbf" + text.encode("utf-8"),
        cases["crlf"]: text.replace("\n", "\r\n").encode("utf-8"),
        cases["lf"]: text.encode("utf-8"),
        cases["cp1251"]: text.encode("cp1251"),
        cases["large"]: block * (large_bytes // len(block) + 1),
        cases["long_path"]: text.encode("utf-8"),
    }

    files = {}
    for i in range(1, file_count - len(special) + 1):
        # Three files in ten sit in one flat folder: a long list in a single level.
        folder = ARCHIVE if rng.random() < 0.3 else rng.choice(normal_dirs)
        title = " ".join(rng.choices(WORDS, k=rng.randint(2, 4))).capitalize()
        kind = rng.choices(["md", "txt", "csv", "json"], weights=[92, 3, 3, 2])[0]
        if kind == "csv":
            body = "име;стойност\n" + "".join(f"{rng.choice(WORDS)};{rng.randint(1, 999)}\n" for _ in range(40))
        elif kind == "json":
            body = json.dumps({"заглавие": title, "текст": rng.choices(sentences, k=5)}, ensure_ascii=False, indent=2)
        else:
            body = markdown(title, rng.randint(2, 14))
        if rng.random() < 0.1:
            body = body.replace("\n", "\r\n")
        bom = b"\xef\xbb\xbf" if kind == "md" and rng.random() < 0.01 else b""
        files[f"{folder}/{title} {i:05d}.{kind}"] = bom + body.encode("utf-8")
    files.update(special)
    return Plan(dirs, files, cases)


def _ext(path):
    """The form of an absolute path that Windows accepts past 260 characters."""
    path = os.path.abspath(path)
    return path if path.startswith("\\\\") else "\\\\?\\" + path


def _is_link(path):
    return os.path.islink(path) or os.path.isjunction(path)


def _sha(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def manifest_path(root):
    root = Path(root)
    return root.with_name(root.name + ".manifest.json")


def _write_manifest(root, data):
    manifest_path(root).write_text(json.dumps(data, ensure_ascii=False, indent=1), encoding="utf-8")


def build(root, seed, **sizes):
    root = Path(os.path.abspath(root))
    if os.path.lexists(root) or manifest_path(root).exists():
        raise Refused(f"{root} or its manifest already exists. Run remove first, or choose another --out.")
    plan = plan_tree(seed, **sizes)
    parents = []
    parent = root.parent
    while not parent.exists():
        parents.append(str(parent))
        parent = parent.parent
    root.parent.mkdir(parents=True, exist_ok=True)
    # The manifest goes first, so that an interrupted build can still be removed.
    _write_manifest(root, {
        "seed": seed, "python": sys.version.split()[0], "cases": plan.cases, "made_parents": parents,
        "dirs": plan.dirs, "files": {rel: hashlib.sha256(data).hexdigest() for rel, data in plan.files.items()},
    })
    base = _ext(root)
    os.mkdir(base)
    for rel in plan.dirs:
        os.mkdir(os.path.join(base, *rel.split("/")))
    for i, (rel, data) in enumerate(plan.files.items()):
        path = os.path.join(base, *rel.split("/"))
        with open(path, "xb") as f:
            f.write(data)
        os.utime(path, (FIRST_FILE_TIME + i * 60,) * 2)
    return plan


def listing(root):
    """One line per folder and file, read from the disk: path, size, time, SHA-256."""
    base = _ext(root)
    lines = []

    def walk(folder, prefix):
        with os.scandir(folder) as entries:
            for e in entries:
                rel = prefix + e.name
                if e.is_junction() or e.is_symlink():
                    lines.append(f"{rel}\tlink")
                elif e.is_dir():
                    lines.append(f"{rel}/")
                    walk(e.path, rel + "/")
                else:
                    st = e.stat()
                    lines.append(f"{rel}\t{st.st_size}\t{int(st.st_mtime)}\t{_sha(e.path)}")

    walk(base, "")
    return sorted(lines)


def _checked(rel):
    parts = rel.split("/")
    if any(p in ("", ".", "..") or "\\" in p or ":" in p for p in parts):
        raise Refused(f"The manifest names a path outside the tree: {rel}")
    return parts


def remove(root):
    """Delete what build made. Returns the files left in place because they were changed."""
    root = Path(os.path.abspath(root))
    manifest = manifest_path(root)
    if not manifest.exists():
        raise Refused(f"No manifest beside {root}: this script did not make it, so it removes nothing.")
    data = json.loads(manifest.read_text(encoding="utf-8"))
    files = {rel: _checked(rel) for rel in data["files"]}
    dirs = {rel: _checked(rel) for rel in data["dirs"]}
    base = _ext(root)
    # A folder replaced by a link leads somewhere else: nothing below it is touched.
    links = {rel for rel, parts in dirs.items() if _is_link(os.path.join(base, *parts))}

    def behind_link(parts):
        return _is_link(base) or any("/".join(parts[:n]) in links for n in range(1, len(parts) + 1))

    kept = []
    for rel, parts in files.items():
        path = os.path.join(base, *parts)
        if behind_link(parts):
            kept.append(rel)
        elif os.path.lexists(path):
            if not os.path.islink(path) and os.path.isfile(path) and _sha(path) == data["files"][rel]:
                os.remove(path)
            else:
                kept.append(rel)
    dirs_left = []
    for rel, parts in sorted(dirs.items(), key=lambda d: -len(d[1])):
        path = os.path.join(base, *parts)
        if behind_link(parts):
            dirs_left.append(rel)
        elif os.path.isdir(path) and not _rmdir_if_empty(path):
            dirs_left.append(rel)
    root_left = os.path.lexists(base) and (_is_link(base) or not _rmdir_if_empty(base))
    if kept or dirs_left or root_left:
        data["files"] = {rel: data["files"][rel] for rel in kept}
        data["dirs"] = [rel for rel in data["dirs"] if rel in dirs_left]
        _write_manifest(root, data)
    else:
        manifest.unlink()
        for parent in data["made_parents"]:
            if root.is_relative_to(parent) and os.path.isdir(parent):
                _rmdir_if_empty(parent)
    return kept


def _rmdir_if_empty(path):
    with os.scandir(path) as entries:
        if next(entries, None) is not None:
            return False
    os.rmdir(path)
    return True


def main(argv=None):
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["build", "list", "remove"])
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT, help=f"the tree (default: {DEFAULT_OUT})")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--to", type=Path, help="list: write to this UTF-8 file instead of the screen")
    args = parser.parse_args(argv)
    try:
        if args.command == "build":
            plan = build(args.out, args.seed)
            size = sum(map(len, plan.files.values())) / 2**20
            print(f"Built {len(plan.dirs)} folders, {len(plan.files)} files, {size:.0f} MB, seed {args.seed}: {args.out}")
        elif args.command == "list":
            if not args.out.is_dir():
                raise Refused(f"There is no folder {args.out}")
            text = "\n".join(listing(args.out)) + "\n"
            if args.to:
                args.to.write_text(text, encoding="utf-8", newline="\n")
                print(f"{text.count(chr(10))} lines: {args.to}")
            else:
                print(text, end="")
        else:
            kept = remove(args.out)
            for rel in kept:
                print(f"kept, changed since it was built: {rel}")
            if os.path.lexists(args.out):
                print(f"Removed what was built. What was changed or added by others is still in {args.out}")
                return 1
            print(f"Removed: {args.out}")
    except Refused as e:
        print(f"Refused: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
