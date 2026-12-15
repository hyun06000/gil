"""Operator only. Python 3.9+ and cryptography. No execution of submission code."""
import argparse, csv, hashlib, io, json, math, statistics
from pathlib import Path
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

ROOT = Path(__file__).resolve().parent
NAME = ROOT.name

def check_files():
    for line in (ROOT / "SHA256SUMS").read_text().splitlines():
        sha, name = line.split("  ", 1)
        if hashlib.sha256((ROOT / name).read_bytes()).hexdigest() != sha:
            raise ValueError(f"changed fixture: {name}")

def read_rows(data, header, nkeys, extra=False):
    reader = csv.reader(io.StringIO(data), strict=True)
    fields = next(reader, None)
    if not fields or len(fields) != len(set(fields)) or (not extra and fields != header):
        raise ValueError("bad header")
    indices = [fields.index(col) for col in header]
    rows = {}
    for line in reader:
        if len(line) != len(fields):
            raise ValueError("bad row length")
        row = tuple(line[i] for i in indices)
        k = row[:nkeys]
        if k in rows:
            raise ValueError("duplicate key")
        rows[k] = row[nkeys:]
    return rows

def value(s):
    x = float(s)
    if not math.isfinite(x):
        raise ValueError("nonfinite value")
    return x

def submission(directory, name):
    p = directory / name
    if p.is_symlink() or not p.is_file() or p.stat().st_size > 2_000_000:
        raise ValueError(f"invalid file: {name}")
    return p.read_text(encoding="utf-8-sig")

def require(condition, message):
    if not condition:
        raise ValueError(message)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--key", type=Path, required=True)
    ap.add_argument("--check", action="store_true", help="Check frozen files only")
    ap.add_argument("--run", type=Path)
    ap.add_argument("--round", type=int, choices=[1, 2], help="intermediate feedback only")
    args = ap.parse_args()
    check_files()
    blob = (ROOT / "answers.enc").read_bytes()
    answers = json.loads(AESGCM(args.key.read_bytes()).decrypt(blob[:12], blob[12:], NAME.encode()))
    validate(answers)
    if args.check:
        print(NAME, "fixtures OK")
        return
    if not args.run or not args.run.is_dir() or not (args.run / "run.json").is_file():
        ap.error("supply a run directory with run.json")
    meta = json.loads((args.run / "run.json").read_text())
    require(meta["dataset"] == NAME, "wrong dataset")
    results = score(answers, args.run / "outputs", args.round)
    if args.round:
        print(json.dumps(results))
        return
    with (args.run / "results.json").open("x") as f:
        json.dump(dict(dataset=NAME, **results), f, ensure_ascii=False, indent=2)
        f.write("\n")

HEADER = ["house", "day", "ProdA", "ProdB"]

def validate(answers):
    y = read_rows(answers["key.csv"], HEADER, 2)
    schedule = read_rows((ROOT / "input/schedule.csv").read_text(), HEADER[:2], 2)
    require(len(y) == 30 and y.keys() == schedule.keys(), "schedule mismatch")
    h = history()
    require(len(h) == 108 and max(int(d) for _, d in h) < min(int(d) for _, d in y), "bad cutoff")
    for row in y.values():
        require(all(value(v) >= 0 for v in row), "target range")

def history():
    return read_rows((ROOT / "input/harvest.csv").read_text(), HEADER, 2, extra=True)

def score(answers, out, stage):
    require(stage is None, "single session only")
    y = read_rows(answers["key.csv"], HEADER, 2)
    h = history()
    last = sorted(h, key=lambda k: int(k[1]))
    base = {k: [statistics.mean([value(h[t][i]) for t in last if t[0] == k[0]][-4:])
                for i in range(2)] for k in y}
    def metrics(rows):
        a, b = [statistics.mean(abs(value(y[k][i]) - value(rows[k][i])) for k in y)
                for i in range(2)]
        return dict(A=a, B=b, total=a+b)
    reference = metrics(base)
    p = read_rows(submission(out, "pred.csv"), HEADER, 2)
    require(y.keys() == p.keys(), "wrong schedule")
    require(all(0 <= value(v) < 1e9 for pair in p.values() for v in pair), "range")
    m = metrics(p)
    return dict(baseline=reference, score=m, passed=m["total"] <= 0.95*reference["total"])

if __name__ == "__main__":
    main()
