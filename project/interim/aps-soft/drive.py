import json
import os
import subprocess
import sys

SW = "/home/z/my-project/swarm-ezr2"
APS = os.path.join(SW, ".tools", "Acceptance-Pipeline-Specification")
SOFT = os.path.join(SW, ".work", "tmp", "aps-soft")
FILTER = os.path.join(SW, "project", "qa", "equivalence-filter.json")
BB = os.path.join(SW, ".tools", "bin", "bb")


def run(cmd, cwd=None, env=None, timeout=600):
    return subprocess.run(
        cmd, cwd=cwd, env=env, timeout=timeout,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    )


def main():
    if len(sys.argv) != 3:
        print("usage: drive.py <feature-path> <work-dir>", file=sys.stderr)
        return 2
    feat = os.path.abspath(sys.argv[1])
    work = os.path.abspath(sys.argv[2])
    if not feat.startswith("/home/z/swarm-ezr2/"):
        print(f"feature path must use /home/z/swarm-ezr2/... form for stamp reuse, got {feat}", file=sys.stderr)
        return 2
    os.makedirs(work, exist_ok=True)
    os.makedirs(os.path.join(work, "gen"), exist_ok=True)
    ir = os.path.join(work, "ir.json")
    env = dict(os.environ)
    env["APS_FEATURE_PATH"] = feat
    env["PATH"] = os.path.dirname(BB) + os.pathsep + env.get("PATH", "")

    p = run([BB, "gherkin-parser", feat, ir], cwd=APS, env=env)
    if p.returncode != 0:
        print(f"parser failed rc={p.returncode}: {p.stderr.decode()[-500:]}", file=sys.stderr)
        return 2
    p = run([sys.executable, os.path.join(SOFT, "schema.py"), ir, os.path.join(work, "domain.json")], env=env)
    if p.returncode != 0:
        print(f"schema failed: {p.stderr.decode()[-500:]}", file=sys.stderr)
        return 2
    gen = os.path.join(work, "gen")
    p = run([sys.executable, os.path.join(SOFT, "generator.py"), ir, gen], env=env)
    if p.returncode != 0:
        print(f"generator failed: {p.stderr.decode()[-500:]}", file=sys.stderr)
        return 2

    entry = os.path.join(gen, "entry.py")
    base_check = run([sys.executable, entry, ir], env=env)
    if base_check.returncode != 0:
        print(
            f"baseline self-check FAILED rc={base_check.returncode} "
            f"out={base_check.stdout.decode()[-300:]} err={base_check.stderr.decode()[-300:]}",
            file=sys.stderr,
        )
        return 2

    mut_dir = os.path.join(work, "mut")
    report_path = os.path.join(work, "report.json")
    cmd = [
        BB, "gherkin-mutator",
        "--feature", feat,
        "--work-dir", mut_dir,
        "--generated-dir", gen,
        "--workers", "1",
        "--timeout", "60s",
        "--status-interval", "30s",
        "--level", "soft",
        "--equivalence-filter", FILTER,
        "--json",
        "--runner-worker", f"{sys.executable} {os.path.join(SOFT, 'adapter.py')}",
    ]
    with open(report_path, "wb") as rp:
        p = run(cmd, cwd=APS, env=env, timeout=1800)
        rp.write(p.stdout)
    if p.returncode not in (0, 1):
        print(f"mutator rc={p.returncode}: {p.stderr.decode()[-800:]}", file=sys.stderr)
        return 2
    report = json.load(open(report_path, encoding="utf-8"))
    s = report.get("summary") or {}
    stem = os.path.splitext(os.path.basename(feat))[0]
    print(
        f"{stem}: Total={s.get('Total')} Killed={s.get('Killed')} Survived={s.get('Survived')} "
        f"Errors={s.get('Errors')} SkippedScen={s.get('SkippedScenarios', 0)} SkippedMut={s.get('SkippedMutations', 0)} rc={p.returncode}"
    )
    if s.get("Survived", 0) != 0 or s.get("Errors", 0) != 0:
        for r in report.get("results", []):
            st = r.get("Status")
            if st != "killed":
                print(f"  NONKILL {st} {r['Mutation']['Path']}: {r.get('Error', '')[:200]}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
