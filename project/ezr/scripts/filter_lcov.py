import sys


def filter_lcov(src_path: str, out_path: str) -> None:
    keep_prefixes = (
        "/home/z/swarm-ezr2/project/ezr/src/",
        "/home/z/swarm-ezr2/project/ezr/libtorrent/src/",
        "/home/z/my-project/swarm-ezr2/project/ezr/src/",
        "/home/z/my-project/swarm-ezr2/project/ezr/libtorrent/src/",
    )
    out = []
    keep = False
    with open(src_path, "r", encoding="utf-8", errors="replace") as f:
        for line in f:
            if line.startswith("SF:"):
                sf = line[3:].strip()
                keep = sf.startswith(keep_prefixes) and "/src/tests/" not in sf and "property_tests" not in sf
            if keep:
                out.append(line)
                if line.startswith("end_of_record"):
                    keep = False
    with open(out_path, "w", encoding="utf-8") as f:
        f.writelines(out)


filter_lcov(sys.argv[1], sys.argv[2])
