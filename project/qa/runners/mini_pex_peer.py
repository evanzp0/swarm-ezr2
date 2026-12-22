#!/usr/bin/env python3
"""mini_pex_peer.py — 15-pex-lsd-qa 登记的 BT peer fixture 本体（runner 臂专项轮 20261222）。

qa/15-pex-lsd-qa.md 环境前置口径（端口 17908）：可编程 BT peer——扩展握手
（reserved 逐位可控、m 字典可配 ut_metadata/ut_pex/未知名）、可发送/解析 ut_pex
消息（added/added.f/dropped/added6/added6.f 注入）、记录全部收发扩展消息逐帧。

本文件同时承载 qa/15 与 qa/16 共用的 peer-wire 基类 MiniPeer（listen/dial 双模式、
数据服务位、逐帧记账、fast/hash 消息编解码），mini_ext_peer 在其上扩 qa/16 面。

对外能力（MiniPeer）：
- MiniPeer.listen(name, port, hs_infohash, **kw)   监听入连（ezr 拨候选）
- MiniPeer.dial(name, port, target, ...)           出连 ezr listen_port
- p.wait_handshake / p.wait_peer_eh / p.wait_pex   有界正探针
- p.send_eh(dict) / p.send_pex(dict) / p.send_msg(mid, payload)
- p.msgs(mid) / p.eh_seen / p.close_conn / p.wait_close
- serve_dir + piece_len + files → 真实 piece 服务（Request→Piece，SHA-1 可过）
"""

from __future__ import annotations

import os
import socket
import struct
import threading
import time

from suite_magnet_task import _bdecode, _bencode

PROTO = b"BitTorrent protocol"
CHUNK = 16384

RES_EXT = 0x10
RES_FAST = 0x04
RES_DHT = 0x01

M_CHOKE = 0
M_UNCHOKE = 1
M_INTERESTED = 2
M_NOT_INTERESTED = 3
M_HAVE = 4
M_BITFIELD = 5
M_REQUEST = 6
M_PIECE = 7
M_CANCEL = 8
M_PORT = 9
M_EXTENDED = 20
F_SUGGEST = 0x0D
F_HAVE_ALL = 0x0E
F_HAVE_NONE = 0x0F
F_REJECT = 0x10
F_ALLOWED_FAST = 0x11
H_HASH_REQUEST = 0x15
H_HASHES = 0x16
H_HASH_REJECT = 0x17


def reserved_bytes(ext: bool = True, fast: bool = False, dht: bool = False) -> bytes:
    r = bytearray(8)
    if ext:
        r[5] |= RES_EXT
    if fast:
        r[7] |= RES_FAST
    if dht:
        r[7] |= RES_DHT
    return bytes(r)


def recv_exact(sock: socket.socket, n: int, timeout: float = 5.0) -> "bytes | None":
    buf = b""
    sock.settimeout(timeout)
    while len(buf) < n:
        try:
            chunk = sock.recv(n - len(buf))
        except (socket.timeout, OSError):
            return None
        if not chunk:
            return None
        buf += chunk
    return buf


class MiniPeer:
    """可编程 BT peer（一实例一连接）。

    serve 布局：serve_root 下 files 序（v1 拼接布局，ezr-mktorrent 同构），
    piece i = concat(files)[i*piece_len : (i+1)*piece_len]。
    """

    def __init__(self, name: str, port: int, hs_infohash: bytes,
                 *, reserved: bytes | None = None, m: "dict | None" = None,
                 peer_id: bytes | None = None, serve_root: str | None = None,
                 files: "tuple[str, ...]" = (), piece_len: int = 262144,
                 have_all: bool = True, send_bitfield: bool = True,
                 unchoke: bool = True, metadata_size: "int | None" = None,
                 extra_eh: "dict | None" = None, v_str: str = "mini-peer/1.0",
                 bind_host: str = "127.0.0.1"):
        self.name = name
        self.port = port
        self.hs_infohash = hs_infohash
        self.reserved = reserved if reserved is not None else reserved_bytes()
        self.m = dict(m or {})
        self.peer_id = peer_id or f"-QA1500-{name[:12].ljust(12, '0')}".encode()
        self.serve_root = serve_root
        self.files = files
        self.piece_len = piece_len
        self.have_all = have_all
        self.send_bitfield = send_bitfield
        self.unchoke = unchoke
        self.metadata_size = metadata_size
        self.extra_eh = dict(extra_eh or {})
        self.v_str = v_str
        self.bind_host = bind_host
        self.log: "list[tuple]" = []
        self.stop_flag = threading.Event()
        self.conn: "socket.socket | None" = None
        self._conn_lock = threading.Lock()
        self._eh_seen = threading.Event()
        self._hs_seen = threading.Event()
        self._closed = threading.Event()
        self.reject_new = False
        self.pex_out_id = int(self.m.get("ut_pex", 2))
        self._srv: "socket.socket | None" = None
        self._start()

    # -- 生命周期 -------------------------------------------------------------

    def _start(self) -> None:
        fam = socket.AF_INET6 if ":" in self.bind_host else socket.AF_INET
        self._srv = socket.socket(fam, socket.SOCK_STREAM)
        self._srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self._srv.bind((self.bind_host, self.port))
        self._srv.listen(8)
        self._srv.settimeout(0.3)
        threading.Thread(target=self._accept_loop, daemon=True).start()

    def stop(self) -> None:
        self.stop_flag.set()
        self.close_conn()
        if self._srv is not None:
            try:
                self._srv.close()
            except OSError:
                pass

    def close_conn(self) -> None:
        with self._conn_lock:
            if self.conn is not None:
                try:
                    self.conn.close()
                except OSError:
                    pass
                self.conn = None

    def wait_handshake(self, timeout: float = 30.0) -> bool:
        return self._hs_seen.wait(timeout)

    def wait_peer_eh(self, timeout: float = 30.0) -> "dict | None":
        if not self._eh_seen.wait(timeout):
            return None
        for e in reversed(self.log):
            if e[0] == "eh-in":
                return e[1]
        return None

    def wait_close(self, timeout: float = 10.0) -> bool:
        return self._closed.wait(timeout)

    def wait_pex(self, direction: str = "in", timeout: float = 30.0) -> "dict | None":
        deadline = time.time() + timeout
        while time.time() < deadline:
            for e in reversed(self.log):
                if e[0] == f"pex-{direction}":
                    return e[1]
            time.sleep(0.2)
        return None

    # -- 发送面 ----------------------------------------------------------------

    def send_eh(self, extra: "dict | None" = None) -> None:
        body = {"m": {k: v for k, v in self.m.items()}, "p": self.port,
                "v": self.v_str, "reqq": 255}
        if self.metadata_size:
            body["metadata_size"] = self.metadata_size
        body.update(self.extra_eh)
        if extra:
            body.update(extra)
        self.send_ext(0, _bencode(body))

    def send_ext(self, ext_id: int, payload: bytes) -> None:
        self.send_raw_msg(M_EXTENDED, bytes([ext_id]) + payload)

    def send_pex(self, d: dict) -> None:
        self.send_ext(self.pex_out_id, _bencode(d))
        self.log.append(("pex-out", d))

    def send_msg(self, mid: int, payload: bytes = b"") -> None:
        self.send_raw_msg(mid, payload)

    def send_raw_msg(self, mid: int, payload: bytes) -> None:
        with self._conn_lock:
            if self.conn is None:
                return
            try:
                self.conn.sendall(struct.pack(">IB", 1 + len(payload), mid) + payload)
            except OSError:
                return
        self.log.append(("msg-out", mid, payload[:64]))

    # -- 消息记账视图 -----------------------------------------------------------

    def msgs(self, mid: int) -> "list[bytes]":
        return [e[2] for e in self.log if e[0] == "msg-in" and e[1] == mid]

    def pex_in(self) -> "list[dict]":
        return [e[1] for e in self.log if e[0] == "pex-in"]

    def pex_out(self) -> "list[dict]":
        return [e[1] for e in self.log if e[0] == "pex-out"]

    def requests(self) -> "list[tuple[int, int, int]]":
        out = []
        for e in self.log:
            if e[0] == "msg-in" and e[1] == M_REQUEST and len(e[2]) >= 12:
                idx, begin, length = struct.unpack(">III", e[2][:12])
                out.append((idx, begin, length))
        return out

    # -- 内部：监听 + 连接 + 消息泵 ----------------------------------------------

    def _accept_loop(self) -> None:
        while not self.stop_flag.is_set():
            try:
                conn, addr = self._srv.accept()
            except socket.timeout:
                continue
            except OSError:
                return
            if self.conn is not None or self.reject_new:
                try:
                    conn.close()
                except OSError:
                    pass
                continue
            with self._conn_lock:
                self.conn = conn
            threading.Thread(target=self._pump_inbound, daemon=True).start()

    def dial(self, target: "tuple[str, int]",
             timeout: float = 10.0) -> bool:
        try:
            conn = socket.create_connection(target, timeout=timeout)
        except OSError:
            return False
        with self._conn_lock:
            self.conn = conn
        threading.Thread(target=self._pump_dial, daemon=True).start()
        return True

    def _pump_dial(self) -> None:
        conn = self.conn
        if conn is None:
            return
        try:
            conn.sendall(struct.pack(">B", 19) + PROTO + self.reserved
                         + self.hs_infohash + self.peer_id)
            hs = recv_exact(conn, 68)
            if hs is None:
                self.log.append(("hs-timeout",))
                return
            self.log.append(("hs-in", hs[28:48].hex(),
                             hs[8:28], hs[48:68], hs[20:28]))
            self.ezr_reserved = hs[20:28]
            self._hs_seen.set()
            self._after_handshake(conn)
        finally:
            pass

    def _pump_inbound(self) -> None:
        conn = self.conn
        if conn is None:
            return
        hs = recv_exact(conn, 68)
        if hs is None:
            return
        self.log.append(("hs-in", hs[28:48].hex(), hs[8:28], hs[48:68],
                         hs[20:28]))
        self.ezr_reserved = hs[20:28]
        self._hs_seen.set()
        try:
            conn.sendall(struct.pack(">B", 19) + PROTO + self.reserved
                         + self.hs_infohash + self.peer_id)
        except OSError:
            return
        self._after_handshake(conn)

    def _after_handshake(self, conn: socket.socket) -> None:
        self.pex_out_id = int(self.m.get("ut_pex", 2))
        if self.m:
            self.send_eh()
        peer_fast = bool(getattr(self, "ezr_reserved", b"\x00" * 8)[7] & 0x04)
        negotiated_fast = bool(self.reserved[7] & RES_FAST) and peer_fast
        if self.send_bitfield:
            if self.have_all:
                if negotiated_fast:
                    self.send_msg(F_HAVE_ALL)
                else:
                    n = max(1, self._n_pieces())
                    self.send_msg(M_BITFIELD, b"\xff" * ((n + 7) // 8))
            elif negotiated_fast:
                self.send_msg(F_HAVE_NONE)
        if self.unchoke:
            self.send_msg(M_UNCHOKE)
        self._msg_loop(conn)

    def _n_pieces(self) -> int:
        if not self.serve_root:
            return 1
        total = 0
        for f in self.files:
            total += os.path.getsize(os.path.join(self.serve_root, f))
        return max(1, (total + self.piece_len - 1) // self.piece_len)

    def _msg_loop(self, conn: socket.socket) -> None:
        buf = b""
        try:
            conn.settimeout(0.3)
            while not self.stop_flag.is_set():
                try:
                    chunk = conn.recv(65536)
                except socket.timeout:
                    continue
                except OSError:
                    break
                if not chunk:
                    self.log.append(("eof",))
                    break
                buf += chunk
                while len(buf) >= 4:
                    n = struct.unpack(">I", buf[:4])[0]
                    if n == 0:
                        buf = buf[4:]
                        continue
                    if len(buf) < 4 + n:
                        break
                    msg, buf = buf[4:4 + n], buf[4 + n:]
                    self._dispatch(conn, msg)
        finally:
            self._closed.set()
            with self._conn_lock:
                if self.conn is conn:
                    self.conn = None

    def _dispatch(self, conn: socket.socket, msg: bytes) -> None:
        if not msg:
            return
        mid = msg[0]
        body = msg[1:]
        if mid == M_EXTENDED:
            ext_id = body[0]
            payload = body[1:]
            if ext_id == 0:
                try:
                    d, _ = _bdecode(payload)
                    self.log.append(("eh-in", d, payload[:64]))
                except Exception:
                    self.log.append(("eh-bad", payload[:32]))
                self._eh_seen.set()
                return
            if ext_id == self.pex_out_id:
                try:
                    d, _ = _bdecode(payload)
                    self.log.append(("pex-in", d, payload[:96]))
                except Exception:
                    self.log.append(("pex-bad", payload[:32]))
                return
            try:
                d, _ = _bdecode(payload)
            except Exception:
                d = None
            self.log.append(("ext-in", ext_id, d if isinstance(d, dict) else payload[:64]))
            self.on_ext(conn, ext_id, payload, d)
            return
        self.log.append(("msg-in", mid, body))
        self.on_msg(conn, mid, body)

    # -- 可覆写行为面 -----------------------------------------------------------

    def on_ext(self, conn: socket.socket, ext_id: int,
               payload: bytes, decoded) -> None:
        pass

    def on_msg(self, conn: socket.socket, mid: int, body: bytes) -> None:
        if mid == M_REQUEST and self.serve_root:
            if len(body) >= 12:
                idx, begin, length = struct.unpack(">III", body[:12])
                data = self.read_span(idx, begin, length)
                if data is not None:
                    self.send_msg(M_PIECE,
                                  struct.pack(">II", idx, begin) + data)

    def read_span(self, idx: int, begin: int, length: int) -> "bytes | None":
        if not self.serve_root:
            return None
        pos = idx * self.piece_len + begin
        out = bytearray()
        for f in self.files:
            p = os.path.join(self.serve_root, f)
            sz = os.path.getsize(p)
            if pos < sz:
                take = min(length - len(out), sz - pos)
                with open(p, "rb") as fh:
                    fh.seek(pos)
                    out.extend(fh.read(take))
                pos = sz
            else:
                pos -= sz
            if len(out) >= length:
                break
        if len(out) < length:
            out.extend(b"\x00" * (length - len(out)))
        return bytes(out)
