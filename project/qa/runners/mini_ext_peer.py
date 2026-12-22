#!/usr/bin/env python3
"""mini_ext_peer.py — 16-bep10-fast-qa 登记的 BT 对端 fixture 本体（runner 臂专项轮 20261222）。

qa/16-bep10-fast-qa.md 环境前置口径（端口 17909）：可编程 BT 对端——reserved 8 字节
逐位可控（byte5&0x10 扩展位 / byte7&0x04 fast 位）、extended handshake m 字典可配
（含未知扩展名）、消息序列脚本化（ut_metadata request/data/reject、ut_pex、fast
五消息、choke/unchoke/request/piece/cancel 任意编排）、逐帧记录收发。

在 mini_pex_peer.MiniPeer 基类上扩展：fast 五消息与 BEP-52 hash 消息族编解码
构造/解析助手、choke 期在飞记账（Reject 断言载体）、BEP-6 Allowed Fast 复算器。
"""

from __future__ import annotations

import hashlib
import socket
import struct
import time

from mini_pex_peer import (
    CHUNK, MiniPeer, M_CHOKE, M_UNCHOKE, M_REQUEST, M_PIECE, M_CANCEL,
    F_SUGGEST, F_HAVE_ALL, F_HAVE_NONE, F_REJECT, F_ALLOWED_FAST,
    H_HASH_REQUEST, H_HASHES, H_HASH_REJECT, recv_exact, reserved_bytes,
)


def fast_suggest(piece: int) -> bytes:
    return struct.pack(">I", piece)


def fast_allowed(piece: int) -> bytes:
    return struct.pack(">I", piece)


def fast_reject(requests: "list[tuple[int, int, int]]") -> bytes:
    return b"".join(struct.pack(">III", i, b, l) for i, b, l in requests)


def parse_reject(payload: bytes) -> "list[tuple[int, int, int]]":
    return [struct.unpack(">III", payload[i:i + 12])
            for i in range(0, len(payload) - 11, 12)]


def hash_request(root: bytes, base: int, index: int, length: int,
                 proof: int) -> bytes:
    assert len(root) == 32
    return root + struct.pack(">IIII", base, index, length, proof)


def parse_hash_header(payload: bytes) -> "tuple[bytes, int, int, int, int] | None":
    if len(payload) < 48:
        return None
    root = payload[:32]
    base, index, length, proof = struct.unpack(">IIII", payload[32:48])
    return root, base, index, length, proof


def hashes_msg(root: bytes, base: int, index: int, length: int, proof: int,
               hashes: "list[bytes]") -> bytes:
    return hash_request(root, base, index, length, proof) + b"".join(hashes)


def allowed_fast_set(ip: str, infohash: bytes, n_pieces: int,
                     k: int = 10) -> "list[int]":
    """Allowed Fast 集复算（qa/16 EF-05 判据口径：x=0xFFFFFF00&ip 拼接
    infohash 后 SHA-1 迭代取模去重，cap=min(k, n_pieces)——与产品
    libtorrent/src/peer.rs allowed_fast_set 同构）。

    buf = x(4B BE) || infohash；循环：digest=SHA1(buf)、buf=digest，digest
    按 4B 大端分块 y % n_pieces 入集（去重），集满 cap 即止。仅 IPv4。"""
    x = struct.unpack(">I", socket.inet_aton(ip))[0] & 0xFFFFFF00
    cap = min(k, n_pieces)
    buf = x.to_bytes(4, "big") + infohash
    out: "list[int]" = []
    while len(out) < cap:
        d = hashlib.sha1(buf).digest()
        buf = d
        for i in range(0, len(d) - 3, 4):
            if len(out) >= cap:
                break
            idx = int.from_bytes(d[i:i + 4], "big") % n_pieces
            if idx not in out:
                out.append(idx)
    return out


class ExtPeer(MiniPeer):
    """qa/16 可编程对端：fast/hash 消息脚本化 + choke 在飞记账。

    choke_ezr(on)：发 CHOKE 并开始把后续 Request 记入 inflight（Reject 断言载体）；
    unchoke_ezr()：发 UNCHOKE 清账；serve 沿基类真实数据服务。
    """

    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.inflight: "list[tuple[int, int, int]]" = []
        self._choking = False
        self.hash_mode: "str | None" = None
        self.piece_hashes: "dict[bytes, list[bytes]]" = {}
        self._hash_rejected: set = set()

    def enable_hash_service(self, mode: str,
                            piece_hashes: "dict[bytes, list[bytes]]") -> None:
        """BEP-52 hash request 应答服务。

        mode="hashes"：一律回 hashes（piece 层复算切片）；
        mode="reject_first"：同 root 首次回 hash reject，其后回 hashes
        （note_refused 转候选/重拨连接承载臂）。"""
        self.hash_mode = mode
        self.piece_hashes = piece_hashes

    def choke_ezr(self) -> None:
        self._choking = True
        self.inflight = list(self.requests())
        self.send_msg(M_CHOKE)

    def unchoke_ezr(self) -> None:
        self._choking = False
        self.send_msg(M_UNCHOKE)

    def rejects_seen(self) -> "list[tuple[int, int, int]]":
        out = []
        for e in self.log:
            if e[0] == "msg-in" and e[1] == F_REJECT:
                out.extend(parse_reject(e[2]))
        return out

    def on_msg(self, conn: socket.socket, mid: int, body: bytes) -> None:
        if mid == H_HASH_REQUEST and self.hash_mode:
            head = parse_hash_header(body)
            if head is None:
                return
            root, base, index, length, proof = head
            self.log.append(("hash-req", root.hex()[:16], index, length))
            if self.hash_mode == "reject_first" and root not in self._hash_rejected:
                self._hash_rejected.add(root)
                self.send_msg(H_HASH_REJECT, hash_request(*head))
                return
            hashes = self.piece_hashes.get(root, [])[index:index + max(1, length)]
            if not hashes:
                return
            self.send_msg(H_HASHES, hashes_msg(root, base, index, length,
                                               proof, hashes))
            return
        if mid == M_REQUEST and self._choking:
            if len(body) >= 12:
                self.inflight.append(struct.unpack(">III", body[:12]))
            return
        if mid == M_CANCEL:
            if len(body) >= 12:
                req = struct.unpack(">III", body[:12])
                if req in self.inflight:
                    self.inflight.remove(req)
            return
        super().on_msg(conn, mid, body)

    def wait_rejects(self, count: int, timeout: float = 30.0) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            if len(self.rejects_seen()) >= count:
                return True
            time.sleep(0.2)
        return False

    def wait_hash_request(self, timeout: float = 30.0) -> "bytes | None":
        deadline = time.time() + timeout
        while time.time() < deadline:
            for e in self.log:
                if e[0] == "msg-in" and e[1] == H_HASH_REQUEST:
                    return e[2]
            time.sleep(0.2)
        return None
