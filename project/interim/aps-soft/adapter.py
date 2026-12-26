import json
import os
import subprocess
import sys
import time

OUTCOME_BY_EXIT = {0: "test_success", 1: "test_failure", 2: "infrastructure_error"}


def handle(req):
    t0 = time.time()
    fid = req.get("id")
    fj = req.get("feature_json")
    gdir = req.get("generated_dir")
    env = dict(os.environ)
    try:
        entry = os.path.join(gdir, "entry.py")
        if not os.path.isfile(entry):
            resp = {
                "id": fid,
                "outcome": "infrastructure_error",
                "output": "",
                "error": "entry.py missing under generated_dir",
                "duration": int((time.time() - t0) * 1000),
            }
            return resp
        p = subprocess.run(
            [sys.executable, entry, fj],
            capture_output=True,
            timeout=60,
            env=env,
        )
        code = p.returncode
        outcome = OUTCOME_BY_EXIT.get(code, "infrastructure_error")
        resp = {
            "id": fid,
            "outcome": outcome,
            "output": (p.stdout or b"").decode("utf-8", "replace")[-2000:],
            "error": (p.stderr or b"").decode("utf-8", "replace")[-2000:],
            "duration": int((time.time() - t0) * 1000),
        }
    except Exception as e:
        resp = {
            "id": fid,
            "outcome": "infrastructure_error",
            "output": "",
            "error": repr(e)[-2000:],
            "duration": int((time.time() - t0) * 1000),
        }
    return resp


def main():
    if not os.environ.get("APS_FEATURE_PATH"):
        sys.stderr.write("adapter: APS_FEATURE_PATH not set, failing loud\n")
        sys.exit(3)
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
            resp = handle(req)
        except Exception as e:
            resp = {
                "id": None,
                "outcome": "infrastructure_error",
                "output": "",
                "error": repr(e)[-2000:],
                "duration": 0,
            }
        sys.stdout.write(json.dumps(resp) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
