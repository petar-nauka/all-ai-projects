"""Makes a description of Codex short enough for the tests: only the files that `src/known.rs` reads, without the
words for people and without the messages that the library does not use.
Usage: py -I shorten.py <folder that generate-json-schema wrote> <new file>"""
import json, re, sys
from pathlib import Path

folder, new = map(Path, sys.argv[1:3])
source = (Path(__file__).parents[2] / "src/known.rs").read_text(encoding="utf8").split("#[cfg(test)]")[0]
named = {n for n in re.findall(r'"((?:v[12]/)?[A-Z][A-Za-z]+(?:Response|Request|Notification))"', source)}
used = set(re.findall(r'"([a-z][A-Za-z]*(?:/[A-Za-z]+)*)"', source)) | {"item/commandExecution/requestApproval", "item/fileChange/requestApproval", "item/permissions/requestApproval", "item/tool/requestUserInput", "mcpServer/elicitation/request"}


def plain(schema, names=False):
    """`names`: its keys are names of the protocol and no words of JSON Schema."""
    if isinstance(schema, list): return [plain(one) for one in schema]
    if not isinstance(schema, dict): return schema
    return {k: plain(v, k in ("properties", "definitions") and not names) for k, v in schema.items() if names or k not in ("description", "title", "default", "$schema", "format", "minimum")}


def referred(schema):
    return set(re.findall(r'"#/definitions/([^"]+)"', json.dumps(schema)))


all_ = {}
for name in sorted(named):
    whole = plain(json.loads((folder / f"{name}.json").read_text(encoding="utf8")))
    definitions = whole.pop("definitions", {})
    if name.endswith(("Request", "Notification")):
        whole["oneOf"] = [one for one in whole["oneOf"] if one["properties"]["method"]["enum"][0] in used]
    keep, more = {}, referred(whole)
    while more:
        keep |= {one: definitions[one] for one in more}
        more = {two for one in more for two in referred(definitions[one])} - set(keep)
    all_[name] = {**whole, "definitions": {k: keep[k] for k in sorted(keep)}}
new.write_text(json.dumps(all_, separators=(",", ":")) + "\n", encoding="utf8", newline="\n")
print(len(all_), "files,", new.stat().st_size, "bytes")
