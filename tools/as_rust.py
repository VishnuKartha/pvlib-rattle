"""Writes src/*.rt as plain Rust to the folder given, so that rustc can test the numbers.

It leaves out the contracts and reads `MaybeNan<f64>` as `f64`, whose operators
round in the same way. It proves nothing: `cargo-rattle prove` does.
"""
import re
import sys
from pathlib import Path


def without_contracts(text):
    kept, at = [], 0
    for clause in re.finditer(r"^    (?:ensures|requires)\b[^{]*\{", text, re.M):
        kept.append(text[at:clause.start()])
        at, depth = clause.end(), 1
        while depth:
            depth += {"{": 1, "}": -1}.get(text[at], 0)
            at += 1
        at += 1  # the end of the line
    return "".join(kept) + text[at:]


out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for source in sorted((Path(__file__).resolve().parent.parent / "src").glob("*.rt")):
    text = without_contracts(source.read_text())
    text = text.replace("#[total]\n", "").replace("use std::num::MaybeNan;\n", "")
    text = text.replace("MaybeNan::new(", "(").replace("MaybeNan<f64>", "f64")
    if source.stem == "lib":
        text = re.sub(r"^((?:pub )?mod )", r"#[allow(unused_parens)]\n\1", text, flags=re.M)
    (out / f"{source.stem}.rs").write_text(text)
