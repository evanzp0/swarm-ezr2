#!/usr/bin/env python3
"""mini_lsd_member.py — 15-pex-lsd-qa 登记的 LSD fixture 本体（runner 臂专项轮 20261222）。

qa/15-pex-lsd-qa.md 环境前置口径：多播组 239.192.152.143:6771 成员——加入多播组
收 BT-SEARCH、可编程回 BT-MSG（Infohash/Port 注入）、记录全部多播/单播帧。

本沙箱实测（20261222 探针，suite 运行时复核）：本地组播 loopback 不可达——
发送端 IP_MULTICAST_LOOP=1 经 127.0.0.1 发往 239.192.152.143:6771 的数据报，
同机已 JOIN 组成员收不到（mcast_rx=False；单播同端口可达 unicast_rx=True）。
故 ezr（lsd.rs bind((UNSPECIFIED,0)) + join_multicast_v4）与 fixture 双向多播
帧在本沙箱互相不可见——QA-PL-04 / QA-DW-03 的 LSD 网络面臂记 S（内嵌本探针
证据）；本 fixture 保留组播收发能力与逐帧记账，多播能力可用的环境直接复用。
"""

from __future__ import annotations

import re
import socket
import struct
import threading
import time

LSD_GROUP = "239.192.152.143"
LSD_PORT = 6771


def bt_search(port: int, infohashes: "list[str]") -> str:
    pkt = "BT-SEARCH * HTTP/1.1\r\n"
    pkt += f"Host: {LSD_GROUP}:{LSD_PORT}\r\n"
    pkt += f"Port: {port}\r\n"
    for ih in infohashes:
        pkt += f"Infohash: {ih.upper()}\r\n"
    pkt += "\r\n"
    return pkt


def bt_msg(port: int, infohash: str) -> str:
    return (f"BT-MSG * HTTP/1.1\r\n"
            f"Port: {port}\r\n"
            f"Infohash: {infohash.upper()}\r\n"
            f"\r\n")


def parse_bt_packet(data: bytes) -> "dict | None":
    try:
        text = data.decode("ascii", errors="replace")
    except Exception:
        return None
    if not text.startswith(("BT-SEARCH", "BT-MSG")):
        return None
    kind = text.split(" ", 1)[0]
    port = None
    m = re.search(r"Port: (\d+)", text)
    if m:
        port = int(m.group(1))
    ihs = re.findall(r"Infohash: ([0-9A-Fa-f]{40})", text)
    return {"kind": kind, "port": port, "infohashes": ihs, "raw": text}


class LsdMember:
    """多播组成员 + BT-SEARCH/BT-MSG 收发记账（沙箱多播不可达时仅出站可用）。"""

    def __init__(self, bind_port: int = 0, join: bool = True):
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("0.0.0.0", bind_port))
        self.joined = False
        if join:
            try:
                mreq = socket.inet_aton(LSD_GROUP) + socket.inet_aton("0.0.0.0")
                self.sock.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP,
                                     mreq)
                self.joined = True
            except OSError:
                pass
        self.sock.settimeout(0.3)
        self.frames: "list[dict]" = []
        self.stop_flag = threading.Event()
        threading.Thread(target=self._loop, daemon=True).start()

    def local_port(self) -> int:
        return self.sock.getsockname()[1]

    def send_search(self, announce_port: int, infohashes: "list[str]",
                    copies: int = 3, gap: float = 0.3) -> None:
        pkt = bt_search(announce_port, infohashes)
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        try:
            s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF,
                         socket.inet_aton("127.0.0.1"))
            s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_LOOP, 1)
            s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_TTL, 1)
            for _ in range(copies):
                s.sendto(pkt.encode(), (LSD_GROUP, LSD_PORT))
                time.sleep(gap)
        finally:
            s.close()

    def send_unicast(self, target: "tuple[str, int]", announce_port: int,
                     infohashes: "list[str]") -> None:
        pkt = bt_search(announce_port, infohashes)
        try:
            self.sock.sendto(pkt.encode(), target)
        except OSError:
            pass

    def wait_frame(self, kind: "str | None" = None,
                   timeout: float = 10.0) -> "dict | None":
        deadline = time.time() + timeout
        while time.time() < deadline:
            for f in reversed(self.frames):
                if kind is None or f["kind"] == kind:
                    return f
            time.sleep(0.2)
        return None

    def stop(self) -> None:
        self.stop_flag.set()
        try:
            self.sock.close()
        except OSError:
            pass

    def _loop(self) -> None:
        while not self.stop_flag.is_set():
            try:
                data, addr = self.sock.recvfrom(65536)
            except socket.timeout:
                continue
            except OSError:
                return
            d = parse_bt_packet(data)
            if d:
                d["src"] = addr
                d["ts"] = time.time()
                self.frames.append(d)
