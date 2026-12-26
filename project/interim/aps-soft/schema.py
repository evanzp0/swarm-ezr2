import json
import os
import sys


def build_domain(ir):
    stem = os.path.splitext(os.path.basename(os.environ["APS_FEATURE_PATH"]))[0]
    domain = {}
    scenarios = ir["scenarios"]
    for sidx, sc in enumerate(scenarios):
        examples = sc.get("examples") or []
        if examples and isinstance(examples[0], dict) and isinstance(examples[0].get("rows"), list):
            raise SystemExit(f"rows-form examples unsupported in this corpus: scenario {sidx}")
        for rowidx, row in enumerate(examples):
            if not isinstance(row, dict):
                raise SystemExit(f"non-dict example row at scenario {sidx} row {rowidx}")
            for col, val in row.items():
                domain[f"{stem}|{sidx}|{rowidx}|{col}"] = val
    return stem, domain


def main():
    if len(sys.argv) != 3:
        print("usage: schema.py <ir.json> <out.json>", file=sys.stderr)
        return 2
    if not os.environ.get("APS_FEATURE_PATH"):
        print("APS_FEATURE_PATH not set", file=sys.stderr)
        return 2
    ir = json.load(open(sys.argv[1], encoding="utf-8"))
    stem, domain = build_domain(ir)
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        json.dump({"stem": stem, "domain": domain}, f, ensure_ascii=False, indent=0)
    print(f"schema: {stem} cells={len(domain)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
