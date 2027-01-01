"""The room that the builds take, and the way to get it back.

    py project-desk/build_room.py                  shows it, removes nothing
    py project-desk/build_room.py --clear          empties the shared place of the compiler, both halves
    py project-desk/build_room.py --clear debug    only the half of the tests; "release" is the other one

All parts share one place for what the compiler makes on the way, `project-desk/target/`, named in
`.cargo/config.toml`. `--clear` removes its `debug` and `release` and nothing else: the next build of
each part makes them again, from nothing. The finished programs stay in the `target` of each part, and
so does `target/tmp`, where the tests write.

It removes nothing while a build works in a half or a program runs from it. Meanwhile it holds the
locks of cargo itself, so a build that begins then waits, as it waits for another build.
Do not use a plain `cargo clean` in one part: it empties the shared place for all of them.
"""
import argparse
import ctypes
import msvcrt
import os
import shutil
import sys
import time
from contextlib import contextmanager
from ctypes import wintypes
from pathlib import Path

DESK = Path(__file__).resolve().parent
SHARED = DESK / "target"
SETTINGS = DESK / ".cargo" / "config.toml"
HALVES = ("debug", "release")
# What cargo keeps on the way to a program. In the folder of a part nothing uses it any more.
ON_THE_WAY = ("build", "incremental", "deps", ".fingerprint")
GOING = "going-"


def size(folder):
    total, todo = 0, ["\\\\?\\" + str(folder)]
    while todo:
        try:
            with os.scandir(todo.pop()) as inside:
                for e in inside:
                    if e.is_junction() or e.is_symlink():
                        continue
                    if e.is_dir(follow_symlinks=False):
                        todo.append(e.path)
                    else:
                        total += e.stat(follow_symlinks=False).st_size
        except FileNotFoundError:
            pass  # A build is working beside this.
    return total / 1048576


def parts():
    """The `target` of every part, but not the shared place."""
    for here, folders, files in os.walk(DESK):
        if "Cargo.toml" in files and "target" in folders and Path(here) != DESK:
            yield Path(here) / "target"
        folders[:] = [f for f in folders if f not in ("node_modules", "target", "dist", ".git")]


def show():
    print(f"{'':44}{'MB':>10}")
    whole = 0
    for name in sorted(e.name for e in os.scandir(SHARED) if e.is_dir()) if SHARED.is_dir() else ():
        n = size(SHARED / name)
        whole += n
        print(f"{'shared: target/' + name:44}{n:10,.0f}")
    switched = SETTINGS.is_file() and "build-dir" in SETTINGS.read_text(encoding="utf-8")
    unused = 0
    for target in sorted(parts()):
        old = sum(size(target / h / w) for h in HALVES for w in ON_THE_WAY)
        n = size(target) - old
        whole += n + old
        unused += old
        print(f"{'programs: ' + target.relative_to(DESK).as_posix():44}{n:10,.0f}" + (f"  and {old:,.0f} {'unused' if switched else 'of the compiler'}" if old >= 0.5 else ""))
    print(f"{'unused, from before the shared place' if switched else 'of the compiler; there is no shared place yet':44}{unused:10,.0f}")
    print(f"{'together':44}{whole:10,.0f}")


def running(folders):
    """The programs that run from one of the folders, among those that this user may ask about."""
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.OpenProcess.restype = wintypes.HANDLE
    k.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]
    k.CloseHandle.argtypes = [wintypes.HANDLE]
    ids, got = (wintypes.DWORD * 65536)(), wintypes.DWORD()
    if not k.K32EnumProcesses(ids, ctypes.sizeof(ids), ctypes.byref(got)):
        raise ctypes.WinError(ctypes.get_last_error())
    inside = tuple(os.path.normcase(str(f)) + os.sep for f in folders)
    found = []
    for one in ids[:got.value // ctypes.sizeof(wintypes.DWORD)]:
        h = k.OpenProcess(0x1000, False, one)  # PROCESS_QUERY_LIMITED_INFORMATION
        if h:
            name, n = ctypes.create_unicode_buffer(32768), wintypes.DWORD(32768)
            if k.QueryFullProcessImageNameW(h, 0, name, ctypes.byref(n)) and os.path.normcase(name.value).startswith(inside):
                found.append(f"{name.value} ({one})")
            k.CloseHandle(h)
    return found


@contextmanager
def held(halves):
    """Holds the locks of cargo in these folders, or ends the script when a build has them."""
    files = []
    try:
        for half in halves:
            for lock in sorted(half.glob(".cargo*lock")):
                f = open(lock, "r+b")
                files.append(f)
                try:
                    msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
                except OSError:
                    sys.exit(f"Nothing was removed: a build works in {half}.")
        yield
    finally:
        for f in files:
            f.close()


def take(folders):
    """Renames each folder, all or none, and gives the new names: a removal that is cut leaves no half-emptied `build`."""
    moved = []
    for folder in folders:
        to = folder.with_name(f"{GOING}{folder.name.strip('.')}-{os.getpid()}")
        for again in range(20, -1, -1):
            try:
                os.rename(folder, to)
                break
            except OSError as e:
                if again:  # A program that has just ended, or a scanner of viruses, lets go in a moment.
                    time.sleep(0.5)
                    continue
                for old, new in moved:
                    os.rename(new, old)
                sys.exit(f"Nothing was removed: something in {folder} is open ({e.strerror}).")
        moved.append((folder, to))
    return [new for _, new in moved]


def remove(folders):
    """Removes these folders, which lie directly in one half or more."""
    with held(sorted({f.parent for f in folders})):
        if programs := running(folders):
            sys.exit("Nothing was removed: a program runs from there: " + ", ".join(programs))
        for folder in take([f for f in folders if not f.name.startswith(GOING)]) + [f for f in folders if f.name.startswith(GOING)]:
            # The long form of the path: some of what cargo makes is deeper than 260 letters.
            try:
                shutil.rmtree("\\\\?\\" + str(folder))
            except OSError as e:
                sys.exit(f"Not all is removed: {e.filename} is held ({e.strerror}). The same command again takes the rest.")


def clear(halves):
    there = [Path(e.path) for h in halves if (SHARED / h).is_dir() for e in os.scandir(SHARED / h) if e.is_dir()]
    if not there:
        print("There is nothing to remove.")
        return
    room = sum(size(f) for f in there)
    remove(there)
    print(f"Removed {room:,.0f} MB from {SHARED}. The next build of each part begins from nothing.")


if __name__ == "__main__":
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--clear", nargs="?", const="both", choices=("both", *HALVES), help="removes; without it the script only shows")
    a = a.parse_args()
    if a.clear:
        clear(HALVES if a.clear == "both" else (a.clear,))
    else:
        show()
