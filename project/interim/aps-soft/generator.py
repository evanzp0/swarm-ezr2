import json
import os
import sys

ENTRY_TEMPLATE = '''import json
import os
import sys

STEM = {stem!r}
DOMAIN = {domain!r}
BASE_ROWS = {base_rows!r}
N_SCENARIOS = {n_scen!r}


def fail_infra(msg):
    sys.stderr.write("infra: " + msg + "\\n")
    sys.exit(2)


def main():
    try:
        if len(sys.argv) != 2:
            fail_infra("entry needs exactly one arg: mutated feature json")
        env_path = os.environ.get("APS_FEATURE_PATH")
        if not env_path:
            fail_infra("APS_FEATURE_PATH not set")
        if os.path.splitext(os.path.basename(env_path))[0] != STEM:
            fail_infra("feature path mismatch: " + env_path)
        mut = json.load(open(sys.argv[1], encoding="utf-8"))
        scen = mut.get("scenarios")
        if not isinstance(scen, list) or len(scen) != N_SCENARIOS:
            fail_infra("scenario count changed")
        diffs = []
        for sidx_s, base_rows in BASE_ROWS.items():
            sidx = int(sidx_s)
            row = scen[sidx].get("examples") or []
            if len(row) != len(base_rows):
                fail_infra(f"row count changed at scenario " + str(sidx))
            for rowidx_s, base_row in base_rows.items():
                rowidx = int(rowidx_s)
                if rowidx >= len(row) or not isinstance(row[rowidx], dict):
                    fail_infra(f"row missing at scenario " + str(sidx) + " row " + str(rowidx))
                for col, orig in base_row.items():
                    if col not in row[rowidx]:
                        fail_infra(f"cell missing: " + str((sidx, rowidx, col)))
                    val = row[rowidx][col]
                    key = f"{{STEM}}|{{sidx}}|{{rowidx}}|{{col}}"
                    if key not in DOMAIN:
                        fail_infra(f"cell not in domain: " + key)
                    if val != orig:
                        diffs.append((key, val, orig))
        if len(diffs) == 0:
            sys.stdout.write("all cells in domain (no mutation detected)\\n")
            sys.exit(0)
        if len(diffs) > 1:
            fail_infra("multi-cell diff: " + repr(diffs))
        key, val, orig = diffs[0]
        if val == DOMAIN.get(key):
            sys.stdout.write(f"in-domain cell {{key}}\\n")
            sys.exit(0)
        sys.stdout.write(f"out-of-domain cell {{key}}: {{orig!r}} -> {{val!r}}\\n")
        sys.exit(1)
    except SystemExit:
        raise
    except Exception as e:
        fail_infra("exception: " + repr(e))


if __name__ == "__main__":
    main()
'''


def slugify(path):
    out = []
    for ch in path:
        if ch.isalnum() or ch in "-._":
            out.append(ch)
        else:
            out.append("-")
    return "".join(out)


def main():
    if len(sys.argv) != 3:
        print("usage: generator.py <ir.json> <outdir>", file=sys.stderr)
        return 2
    feat = os.environ.get("APS_FEATURE_PATH")
    if not feat:
        print("APS_FEATURE_PATH not set", file=sys.stderr)
        return 2
    ir = json.load(open(sys.argv[1], encoding="utf-8"))
    outdir = sys.argv[2]
    os.makedirs(outdir, exist_ok=True)
    os.makedirs(os.path.join(outdir, "metadata"), exist_ok=True)
    stem = os.path.splitext(os.path.basename(feat))[0]
    domain = {}
    base_rows = {}
    for sidx, sc in enumerate(ir["scenarios"]):
        rows = sc.get("examples") or []
        base_rows[str(sidx)] = {str(r): dict(rows[r]) for r in range(len(rows))}
        for rowidx, row in enumerate(rows):
            for col, val in row.items():
                domain[f"{stem}|{sidx}|{rowidx}|{col}"] = val
    entry = ENTRY_TEMPLATE.format(
        stem=stem,
        domain=domain,
        base_rows=base_rows,
        n_scen=len(ir["scenarios"]),
    )
    entry_path = os.path.join(outdir, "entry.py")
    with open(entry_path, "w", encoding="utf-8") as f:
        f.write(entry)
    import hashlib

    h = hashlib.sha256(open(entry_path, "rb").read()).hexdigest()
    meta = {
        "feature_path": feat,
        "feature_name": stem,
        "implementation_hash": h,
        "cells": len(domain),
    }
    meta_path = os.path.join(outdir, "metadata", slugify(feat) + ".json")
    with open(meta_path, "w", encoding="utf-8") as f:
        json.dump(meta, f, ensure_ascii=False, indent=1)
    print(f"generator: {stem} entry={entry_path} impl_hash={h[:12]} cells={len(domain)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
