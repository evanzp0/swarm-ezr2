#!/usr/bin/env python3
"""真实 rasterbar (libtorrent 2.x) seeder 会话：给 #[ignore] live 互操作测试供种。

用法：python3 rasterbar_seeder.py <ready_file> <data_file> <mode> <port>
mode ∈ {v2only, hybrid}；落盘 ready JSON：{"port", "info_b64", "v1_hex", "v2_hex"}。
无 tracker、无 DHT/LSD/UPnP：候选由 Rust 侧 SeedPeers 命令直喂（点对点闭环）。
"""
import base64
import json
import os
import sys
import time

import libtorrent as lt


def main() -> int:
    ready_file, data_file, mode, port = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
    if mode == "hybrid":
        flags = lt.create_torrent.v1_only | lt.create_torrent.v2_only
    else:
        flags = lt.create_torrent.v2_only
    ses = lt.session(
        {
            "listen_interfaces": f"127.0.0.1:{port}",
            "enable_upnp": False,
            "enable_natpmp": False,
            "enable_lsd": False,
            "enable_dht": False,
            "alert_mask": lt.alert.category_t.error_notification,
        }
    )
    fs = lt.file_storage()
    lt.add_files(fs, data_file)
    t = lt.create_torrent(fs, flags=flags)
    lt.set_piece_hashes(t, os.path.dirname(os.path.abspath(data_file)))
    t.add_tracker("udp://127.0.0.1:1/announce")
    t.set_creator("rasterbar-live")
    torrent = lt.bencode(t.generate())
    dec = lt.bdecode(torrent)
    info_bytes = lt.bencode(dec[b"info"])

    params = lt.add_torrent_params()
    params.ti = lt.torrent_info(torrent)
    params.save_path = os.path.dirname(os.path.abspath(data_file))
    h = ses.add_torrent(params)
    h.set_flags(lt.torrent_flags.seed_mode)
    ih = h.info_hashes()
    v1_hex = ih.v1.to_bytes().hex()
    v2_hex = ih.v2.to_bytes().hex() if ih.has_v2() else ""
    deadline = time.time() + 20
    while time.time() < deadline and h.status().state != lt.torrent_status.seeding:
        time.sleep(0.1)
    meta = {
        "port": port,
        "info_b64": base64.b64encode(info_bytes).decode(),
        "v1_hex": v1_hex,
        "v2_hex": v2_hex,
        "mode": mode,
    }
    with open(ready_file, "w") as f:
        json.dump(meta, f)
    deadline = time.time() + 900
    while time.time() < deadline:
        time.sleep(0.5)
    return 0


if __name__ == "__main__":
    sys.exit(main())
