"""What the starter of Project Harness writes, by its sums: `python -I make.py`, only when the copy in
`project-harness/` was changed for another version. The tests read what stands here and need no Python.

It runs the copy of `init.py` with a made-up name, owner and date in an empty folder and writes one file for
each level beside itself: the SHA-256 and the path of every file, in the order of the starter.
"""
import contextlib
import datetime
import hashlib
import importlib.util
import io
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
STARTER = HERE.parents[1] / "project-harness" / "scripts" / "init.py"

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("starter", STARTER)
starter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(starter)


class Day(datetime.date):
    @classmethod
    def today(cls):
        return cls(2027, 1, 2)


class Clock:
    date = Day
    timedelta = datetime.timedelta


starter.datetime = Clock
for level in (1, 2, 3):
    with tempfile.TemporaryDirectory() as folder:
        sys.argv = ["init.py", folder, "--level", str(level), "--project", "Магазин & „Лято“", "--owner", "Собственик"]
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            if starter.main():
                sys.exit(said.getvalue())
        names = [line[5:] for line in said.getvalue().splitlines() if line.startswith("  +  ")]
        assert len(names) == sum(1 for one in Path(folder).rglob("*") if one.is_file())
        rows = [f"{hashlib.sha256((Path(folder) / name).read_bytes()).hexdigest()}  {name}\n" for name in names]
        (HERE / f"level-{level}.txt").write_text("".join(rows), encoding="utf-8", newline="\n")
        print(level, len(rows))
