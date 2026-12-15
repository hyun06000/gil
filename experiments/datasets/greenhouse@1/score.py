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

TEMP = ["id", "bed", "target_C"]
MODEL = ["bed", "channel", "lag", "tau"]

def labels(answers, n):
    return (read_rows(answers[f"y{n}.csv"], TEMP, 2),
            read_rows(answers[f"p{n}.csv"], MODEL, 1))

def validate(answers):
    for n in (1, 2, 3):
        y, p = labels(answers, n)
        with (ROOT / f"input/release{n}/test.csv").open() as f:
            ids = {(r["id"], r["bed"]) for r in csv.DictReader(f)}
        require(len(y) == 640 and y.keys() == ids, "bad target keys")
        require(set(p) == {(b,) for b in "ABCDEFGH"}, "bed keys")
        require(all(math.isfinite(float(v[0])) for v in y.values()), "bad targets")

def grade(answers, out, n):
    y, p = labels(answers, n)
    pred = read_rows(submission(out, "pred.csv"), TEMP, 2)
    model = read_rows(submission(out, "model.csv"), MODEL, 1)
    require(y.keys() == pred.keys() and p.keys() == model.keys(), "wrong keys")
    for c, lag, tau in model.values():
        require(c in {f"u{i}" for i in range(8)} and int(lag) in range(1, 13)
                and int(tau) in (2, 4, 8, 16), "invalid model")
    err = {k: value(pred[k][0]) - value(v[0]) for k, v in y.items()}
    require(all(abs(v) <= 1e5 for v in err.values()), "out of range")
    rms = {b: math.sqrt(statistics.mean(v*v for (_, bed), v in err.items() if bed == b))
           for b in "ABCDEFGH"}
    count = sum(model[k] == p[k] for k in p)
    return dict(passed=max(rms.values()) <= 0.27 and count == 8, exact_beds=count,
                rmse={k: round(v, 4) for k, v in rms.items()})

def score(answers, out, stage):
    if stage:
        return grade(answers, out / f"release{stage}", stage)
    stages = {f"release{n}": grade(answers, out / f"release{n}", n) for n in (1, 2, 3)}
    return dict(stages=stages, passed=stages["release3"]["passed"])

if __name__ == "__main__":
    main()
