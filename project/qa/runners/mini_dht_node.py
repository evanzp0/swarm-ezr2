#!/usr/bin/env python3
"""mini_dht_node.py — 14-dht-qa 登记的 KRPC fixture 本体（runner 臂专项轮 20261222 落地）。

qa/14-dht-qa.md 环境前置口径：本地 UDP KRPC 响应器（默认端口 17907，夹具专用段
17901–17909 顺延位）；可编程响应（ping/find_node/get_peers/announce_peer/
sample_infohashes）；记录全部入站查询（t/y/q/a/r 逐帧）与出站响应；支持
values/nodes/nodes6/values6/token/samples 注入、静默模式（超时模拟）与超大载荷
模式（65 KiB）。

suite_magnet_task.MiniDhtNode 是本 fixture 的子集先例（MG-04/05 使用中，不动）；
本文件按 qa/14 环境前置扩展为全量形态，suite_dht 使用。

对外能力：
- MiniDhtNode(port, **prog)          监听 + 响应器线程（responses 可运行时改）
- node.queries(q=None)               入站查询帧列表 [(ts, q, ih_hex, addr, raw_dict)]
- node.rpc(addr, msg, timeout)       主动向 ezr DHT 端口发查询并收响应（DH-02 臂）
- node.send_raw(addr, data)          非法/超大载荷臂
- node.set_response(**kw)            运行时改注入面（values/token/samples/interval…）
- node.set_silent(True)              静默模式（对一切查询不响应——DH-02 超时臂）
"""

from __future__ import annotations

import socket
import struct
import threading
import time

from suite_magnet_task import _bdecode, _bencode  # noqa: F401  共享 bencode 单源


class MiniDhtNode:
    """可编程 KRPC 响应器 + 主动查询客户端（127.0.0.1 段）。"""

    MAX_UDP = 65536

    def __init__(self, port: int, values: "list[tuple[str, int]] | None" = None,
                 values6: "list[tuple[str, int]] | None" = None,
                 nodes: bytes = b"", nodes6: bytes = b"",
                 token: bytes = b"qa17token12345678",
                 samples: "list[bytes] | None" = None,
                 sample_interval: int | None = None,
                 node_id: bytes | None = None,
                 family: int = socket.AF_INET,
                 bind_host: "str | None" = None):
        self.port = port
        self.values = list(values or [])
        self.values6 = list(values6 or [])
        self.nodes = nodes
        self.nodes6 = nodes6
        self.token = token
        self.samples = list(samples or [])
        self.sample_interval = sample_interval
        self.nid = node_id or (b"QA14DHTNODE0000" + b"\x00" * 5)[:20]
        self.silent = False
        self.drop_oversize = True
        self.log: "list[tuple]" = []
        self.replies: "list[tuple]" = []
        self.stop_flag = threading.Event()
        self.family = family
        self.bind_host = bind_host or ("127.0.0.1" if family == socket.AF_INET
                                       else "::1")
        self.sock = socket.socket(family, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind((self.bind_host, port))
        self.sock.settimeout(0.2)
        threading.Thread(target=self._loop, daemon=True).start()

    # -- 记账视图 -------------------------------------------------------------

    def queries(self, q: "str | None" = None,
                ih_hex: "str | None" = None) -> "list[tuple]":
        return [e for e in self.log
                if (q is None or e[1] == q) and (ih_hex is None or e[2] == ih_hex)]

    def queries_since(self, ts: float, q: "str | None" = None) -> "list[tuple]":
        return [e for e in self.queries(q) if e[0] >= ts]

    def announce_count(self, ih_hex: str) -> int:
        return sum(1 for e in self.queries("announce_peer") if e[2] == ih_hex)

    def get_peers_count(self, ih_hex: str) -> int:
        return sum(1 for e in self.queries("get_peers") if e[2] == ih_hex)

    # -- 运行时注入面 ----------------------------------------------------------

    def set_response(self, **kw) -> None:
        for k, v in kw.items():
            setattr(self, k, v)

    def set_silent(self, silent: bool = True) -> None:
        self.silent = silent

    def stop(self) -> None:
        self.stop_flag.set()
        try:
            self.sock.close()
        except OSError:
            pass

    # -- 响应器循环 ------------------------------------------------------------

    def _loop(self) -> None:
        while not self.stop_flag.is_set():
            try:
                data, addr = self.sock.recvfrom(self.MAX_UDP + 8192)
            except socket.timeout:
                continue
            except OSError:
                return
            ts = time.time()
            if len(data) > self.MAX_UDP:
                self.log.append((ts, "<oversize>", "", addr, {"len": len(data)}))
                continue
            try:
                msg, _ = _bdecode(data)
            except Exception:
                self.log.append((ts, "<non-bencode>", "", addr, {"len": len(data)}))
                continue
            if not isinstance(msg, dict) or msg.get(b"y") != b"q":
                continue
            q = msg.get(b"q", b"").decode(errors="replace")
            a = msg.get(b"a") if isinstance(msg.get(b"a"), dict) else {}
            ih_hex = ""
            ih = a.get(b"info_hash")
            if isinstance(ih, bytes):
                ih_hex = ih.hex()
            self.log.append((ts, q, ih_hex, addr, msg))
            if self.silent:
                continue
            rid = a.get(b"id", b"\x00" * 20)
            t = msg.get(b"t", b"")
            resp = self._respond(q, t, rid, ih_hex, msg)
            if resp is not None:
                try:
                    self.sock.sendto(resp, addr)
                    self.replies.append((ts, addr, resp))
                except OSError:
                    return

    def _respond(self, q: str, t: bytes, rid: bytes, ih_hex: str,
                 msg: dict) -> "bytes | None":
        if q == "ping":
            r = {b"id": self.nid}
        elif q == "find_node":
            r = {b"id": self.nid, b"nodes": self.nodes}
        elif q == "get_peers":
            vals = [socket.inet_aton(ip) + struct.pack(">H", port)
                    for ip, port in self.values]
            vals6 = [socket.inet_pton(socket.AF_INET6, ip)
                     + struct.pack(">H", port)
                     for ip, port in self.values6]
            r = {b"id": self.nid, b"token": self.token}
            if vals:
                r[b"values"] = vals
            elif self.nodes:
                r[b"nodes"] = self.nodes
            if vals6:
                r[b"values6"] = vals6
            if self.nodes6:
                r[b"nodes6"] = self.nodes6
        elif q == "announce_peer":
            r = {b"id": self.nid}
        elif q == "sample_infohashes":
            r = {b"id": self.nid, b"nodes": self.nodes,
                 b"samples": self.samples,
                 b"interval": self.sample_interval}
            if self.sample_interval is None:
                r.pop(b"interval")
        else:
            return None
        return _bencode({b"t": t, b"y": b"r", b"r": r})

    # -- 主动查询客户端（DH-02 八臂：fixture 与 ezr DHT 端口交互） --------------

    def rpc(self, addr: "tuple[str, int]", msg: dict,
            timeout: float = 2.0) -> "tuple[object, int] | None":
        """发送 KRPC 查询并等待首个响应；超时/异常返回 None。

        专用临时客户端 socket：响应器主循环同时 recvfrom 同端口，若复用
        self.sock 会与响应循环抢收 rpc 应答——独立 socket 隔离两路收包。"""
        payload = _bencode(msg)
        want_t = msg.get(b"t", msg.get("t"))
        c = socket.socket(self.family, socket.SOCK_DGRAM)
        if self.family == socket.AF_INET:
            c.bind(("127.0.0.1", 0))
        else:
            c.bind(("::1", 0))
        c.settimeout(timeout)
        try:
            c.sendto(payload, addr)
            while True:
                data, src = c.recvfrom(self.MAX_UDP + 8192)
                if src != addr:
                    continue
                try:
                    out, _ = _bdecode(data)
                except Exception:
                    continue
                if isinstance(out, dict) and out.get(b"t") == want_t:
                    return out, len(data)
        except (socket.timeout, OSError):
            return None
        finally:
            c.close()

    def send_raw(self, addr: "tuple[str, int]", data: bytes) -> None:
        try:
            self.sock.sendto(data, addr)
        except OSError as e:
            if e.errno != 90:
                raise


def compact_v4(ip: str, port: int) -> bytes:
    return socket.inet_aton(ip) + struct.pack(">H", port)
