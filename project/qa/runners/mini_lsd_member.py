#!/usr/bin/env python3
"""mini_lsd_member.py — 15-pex-lsd-qa 登记的 LSD fixture 本体（runner 臂专项轮 20261222；多播接口面修正轮 20261222 二轮）。

qa/15-pex-lsd-qa.md 环境前置口径：多播组 239.192.152.143:6771 成员——加入多播组
收 BT-SEARCH、可编程回 BT-MSG（Infohash/Port 注入）、记录全部多播/单播帧。

多播接口面（20261222 二轮修正，与产品 lsd.rs lt RC_1_2 lsd.cpp 同源口径对齐）：
本沙箱实测 join/send 须钉定同一具体接口才可达（默认路由/ANY 形态零收包——
scripts/multicast_probe.py 六形态探针），本 fixture 改为：
- JOIN：SIOCGIFADDR 枚举本机全部 IPv4 接口地址（lo 127.0.0.1 与默认路由接口
  21.x 均含）逐接口 IP_ADD_MEMBERSHIP（产品侧同款逐接口 join）；
- SEND：逐接口 IP_MULTICAST_IF 钉定 + IP_MULTICAST_LOOP=1 + TTL=32 轮发
  （lt lsd.cpp enable_loopback(true)/hops(32)/outbound_interface 同源）；
- 探针可达的环境全量 LSD 网络臂可执行（BT-SEARCH 收帧/BT-MSG 应答/拨号 e2e）。
"""

from __future__ import annotations

import fcntl
import re
import socket
import struct
import threading
import time

LSD_GROUP = "239.192.152.143"
LSD_PORT = 6771
LSD_MULTICAST_TTL = 32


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


def ipv4_iface_addrs() -> "list[str]":
    """SIOCGIFADDR 枚举本机全部 IPv4 接口地址（未指定地址剔除、去重、保序）。"""
    addrs: "list[str]" = []
    try:
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    except OSError:
        return addrs
    try:
        for _idx, name in socket.if_nameindex():
            try:
                packed = struct.pack("256s", name.encode()[:255])
                info = fcntl.ioctl(s.fileno(), 0x8915, packed)
                addr = socket.inet_ntoa(info[20:24])
                if addr != "0.0.0.0" and addr not in addrs:
                    addrs.append(addr)
            except (OSError, struct.error):
                continue
    finally:
        s.close()
    return addrs


class LsdMember:
    """多播组成员 + BT-SEARCH/BT-MSG 收发记账（逐接口 join/send）。"""

    def __init__(self, bind_port: int = LSD_PORT, join: bool = True):
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("0.0.0.0", bind_port))
        self.ifaces = ipv4_iface_addrs()
        self.joined = False
        if join:
            self.joined = self.join_ifaces(self.sock, self.ifaces)
        self.sock.settimeout(0.3)
        self.tx = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.tx.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_LOOP, 1)
        self.tx.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_TTL,
                           LSD_MULTICAST_TTL)
        self.frames: "list[dict]" = []
        self.stop_flag = threading.Event()
        threading.Thread(target=self._loop, daemon=True).start()
        threading.Thread(target=self._tx_loop, daemon=True).start()

    @staticmethod
    def join_ifaces(sock: socket.socket, ifaces: "list[str]") -> bool:
        ok = False
        for addr in ifaces:
            try:
                mreq = socket.inet_aton(LSD_GROUP) + socket.inet_aton(addr)
                sock.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, mreq)
                ok = True
            except OSError:
                continue
        return ok

    def local_port(self) -> int:
        return self.sock.getsockname()[1]

    def send_search(self, announce_port: int, infohashes: "list[str]",
                    copies: int = 3, gap: float = 0.3) -> None:
        pkt = bt_search(announce_port, infohashes)
        try:
            for _ in range(copies):
                for addr in self.ifaces:
                    self.tx.setsockopt(socket.IPPROTO_IP,
                                       socket.IP_MULTICAST_IF,
                                       socket.inet_aton(addr))
                    self.tx.sendto(pkt.encode(), (LSD_GROUP, LSD_PORT))
                time.sleep(gap)
        except OSError:
            pass

    def send_msg(self, target: "tuple[str, int]", announce_port: int,
                 infohashes: "list[str]") -> None:
        """BT-MSG 多播宣告（候选入池触发载体；target 参数保留兼容不使用）。

        多播承载规避同机 6771 单播的「最后绑定者得」投递歧义（fixture 与
        ezr 共享 6771，单播 BT-MSG 落点随绑定顺序漂移）；BEP-14 语义面
        （Port/Infohash 解析→候选入池）不变。
        """
        pkt = bt_msg(announce_port, infohashes[0])
        try:
            for addr in self.ifaces:
                self.tx.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF,
                                   socket.inet_aton(addr))
                self.tx.sendto(pkt.encode(), (LSD_GROUP, LSD_PORT))
        except OSError:
            pass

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
        for sk in (self.sock, self.tx):
            try:
                sk.close()
            except OSError:
                pass

    def _loop(self) -> None:
        self._drain(self.sock)

    def _tx_loop(self) -> None:
        self._drain(self.tx)

    def _drain(self, sk: socket.socket) -> None:
        while not self.stop_flag.is_set():
            try:
                data, addr = sk.recvfrom(65536)
            except socket.timeout:
                continue
            except OSError:
                return
            d = parse_bt_packet(data)
            if d:
                d["src"] = addr
                d["ts"] = time.time()
                self.frames.append(d)
