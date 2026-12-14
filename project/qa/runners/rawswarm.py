#!/usr/bin/env python3
"""rawswarm.py — 原始 peer-wire fixture 族（09-bt-engine S 收编 BE-04/07/17/18/24）。

组成（全部本地回环，无外部依赖；线程驱动 + 命令队列可编程）：
- PayloadMap      metainfo 文件布局 → 全局偏移读块（fixture seeder 供块数据源）；
- ListenerPeer    监听型 fixture（ezr 从 tracker static peer 拨入）：可编程
                  bitfield/unchoke/choke、供块门控与块数预算、per-(piece,begin)
                  request 序日志（BE-17/24 对账面）、消息发送队列（BE-18 翻转驱动）；
- DialerPeer      拨入型 fixture（连 ezr listen_port，对 ezr 为入连 I）：可编程
                  interested/not_interested/choke/unchoke/request（BE-18 判定表臂）；
- MetaPuller      BEP 9 拉取侧（扩展握手 + ut_metadata 分片请求 + 拼接 SHA-1
                  对账，BE-07）。

时序纪律：门控（serve_budget/serve_gate 让被测系统停在稳定态）、消息日志留档
断言、命令队列发送在会话线程内串行化（避免跨线程 socket 竞写）。
"""

from __future__ import annotations

import collections
import hashlib
import socket
import struct
import threading
import time

import bencodepy

PROTO = b"BitTorrent protocol"
BLOCK = 16384
META_PIECE = 16 * 1024


def decode_torrent(path: str) -> dict:
    data = bencodepy.decode(open(path, "rb").read())
    info = data[b"info"]
    files = []
    if b"files" in info:
        for f in info[b"files"]:
            rel = b"/".join(f[b"path"]).decode()
            files.append((rel, f[b"length"]))
    else:
        files.append((info[b"name"].decode(), info[b"length"]))
    return {
        "info_bytes": bencodepy.encode(info),
        "infohash": hashlib.sha1(bencodepy.encode(info)).digest(),
        "piece_len": info[b"piece length"],
        "files": files,
        "name": info[b"name"].decode(),
        "pieces_count": len(info[b"pieces"]) // 20,
    }


class PayloadMap:
    def __init__(self, meta: dict, base_dir: str):
        self.meta = meta
        self.base = base_dir
        self._blob: bytes | None = None

    def _data(self) -> bytes:
        if self._blob is None:
            self._blob = b"".join(
                open(f"{self.base}/{rel}", "rb").read() for rel, _ln in self.meta["files"]
            )
        return self._blob

    def read_block(self, piece: int, begin: int, length: int) -> bytes:
        off = piece * self.meta["piece_len"] + begin
        return self._data()[off:off + length]

    def total(self) -> int:
        return sum(ln for _rel, ln in self.meta["files"])


def wait_until(fn, timeout: float, step: float = 0.15) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if fn():
            return True
        time.sleep(step)
    return fn()


class _Session:
    """单条连接的收发骨架：缓冲帧解析 + 日志留档 + 命令队列串行发送。"""

    def __init__(self, sock: socket.socket, label: str):
        self.sock = sock
        self.label = label
        self.buf = b""
        self.log: list[dict] = []
        self.requests: list[tuple[int, int, int]] = []
        self.sent_blocks: list[tuple[int, int, int]] = []
        self.cmds: collections.deque = collections.deque()
        self.alive = True

    def note(self, ev: str, **kv) -> None:
        row = {"t": round(time.time(), 3), "ev": ev, "peer": self.label}
        row.update(kv)
        self.log.append(row)

    def send_cmd(self, msg_id: int, payload: bytes = b"") -> None:
        self.cmds.append((msg_id, payload))

    def _send(self, msg_id: int, payload: bytes = b"") -> None:
        self.sock.sendall(struct.pack(">IB", 1 + len(payload), msg_id) + payload)

    def _send_raw(self, data: bytes) -> None:
        self.sock.sendall(data)

    def _feed(self, timeout: float) -> None:
        self.sock.settimeout(timeout)
        try:
            chunk = self.sock.recv(65536)
        except socket.timeout:
            return
        except OSError:
            self.alive = False
            return
        if not chunk:
            self.alive = False
            return
        self.buf += chunk

    def _drain_cmds(self) -> None:
        while self.cmds:
            mid, payload = self.cmds.popleft()
            try:
                self._send(mid, payload)
                self.note("sent", msg=mid)
            except OSError:
                self.alive = False
                return

    def pump_messages(self, on_msg) -> bool:
        """排水缓冲中的完整帧并分派；无帧返回 False。超时窗 0.05s。"""
        self._drain_cmds()
        self._feed(0.05)
        got = False
        while len(self.buf) >= 4:
            (n,) = struct.unpack(">I", self.buf[:4])
            if len(self.buf) < 4 + n:
                break
            body = self.buf[4:4 + n]
            self.buf = self.buf[4 + n:]
            got = True
            if n == 0:
                self.note("keepalive")
                continue
            mid = body[0]
            on_msg(mid, body[1:])
        if not self.alive:
            self.note("eof")
        return got


class ListenerPeer:
    """监听型 fixture：ezr 拨入；供块 + 可编程消息 + request 序日志。"""

    def __init__(self, port: int, infohash: bytes, peer_id: bytes,
                 payload: PayloadMap | None = None,
                 bitfield_all: bool = True,
                 start_choked: bool = False,
                 serve_budget: int | None = None):
        if len(peer_id) != 20:
            raise ValueError(f"peer_id 必须为 20 字节，实际 {len(peer_id)}: {peer_id!r}")
        self.port = port
        self.infohash = infohash
        self.peer_id = peer_id
        self.payload = payload
        self.bitfield_all = bitfield_all
        self.start_choked = start_choked
        self.serve_budget = serve_budget
        self.serve_gate = threading.Event()
        self.serve_gate.set()
        self.sessions: list[_Session] = []
        self.log: list[dict] = []
        self.requests: list[tuple[int, int, int]] = []
        self.sent_blocks: list[tuple[int, int, int]] = []
        self.mtx = threading.Lock()
        self.stop_flag = threading.Event()
        self.listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.listener.bind(("127.0.0.1", port))
        self.listener.listen(8)
        self.listener.settimeout(0.3)
        self.thread = threading.Thread(target=self._accept_loop, daemon=True)
        self.thread.start()

    def _accept_loop(self) -> None:
        while not self.stop_flag.is_set():
            try:
                s, addr = self.listener.accept()
            except socket.timeout:
                continue
            except OSError:
                return
            sess = _Session(s, f"{addr[0]}:{addr[1]}")
            with self.mtx:
                self.sessions.append(sess)
            threading.Thread(target=self._session, args=(sess,), daemon=True).start()

    def _session(self, sess: _Session) -> None:
        try:
            deadline = time.time() + 6.0
            while time.time() < deadline and len(sess.buf) < 68:
                sess._feed(0.2)
            if len(sess.buf) < 68 or sess.buf[1:20] != PROTO:
                sess.note("handshake-failed")
                return
            hs = sess.buf[:68]
            sess.buf = sess.buf[68:]
            theirs = hs[28:48]
            sess.note("handshake", infohash=theirs.hex()[:16])
            if theirs != self.infohash:
                sess.note("infohash-mismatch")
                return
            out_hs = struct.pack(">B", 19) + PROTO + b"\x00" * 8 \
                + self.infohash + self.peer_id
            sess._send_raw(out_hs)
            if self.bitfield_all and self.payload is not None:
                nb = (self.payload.meta["pieces_count"] + 7) // 8
                sess._send(5, b"\xff" * nb)
            if not self.start_choked:
                sess._send(1)
            while sess.alive and not self.stop_flag.is_set():
                sess.pump_messages(lambda mid, body: self._on_msg(sess, mid, body))
        except OSError as e:
            sess.note("oserr", detail=str(e))
        finally:
            try:
                sess.sock.close()
            except Exception:
                pass

    def _on_msg(self, sess: _Session, mid: int, body: bytes) -> None:
        if mid == 6 and len(body) >= 12:
            piece, begin, length = struct.unpack(">III", body[:12])
            sess.requests.append((piece, begin, length))
            with self.mtx:
                self.requests.append((piece, begin, length))
            sess.note("req", piece=piece, begin=begin, length=length)
            self._serve(sess, piece, begin, length)
        elif mid == 2:
            sess.note("interested")
        elif mid == 3:
            sess.note("not-interested")
        elif mid == 0:
            sess.note("choke")
        elif mid == 1:
            sess.note("unchoke")
        elif mid == 4 and len(body) >= 4:
            sess.note("have", piece=struct.unpack(">I", body[:4])[0])
        elif mid == 7:
            sess.note("piece-in", length=len(body))
        elif mid == 8:
            sess.note("cancel")
        elif mid == 20:
            sess.note("extended", length=len(body))

    def _serve(self, sess: _Session, piece: int, begin: int, length: int) -> None:
        if not self.serve_gate.is_set():
            sess.note("serve-gated")
            return
        with self.mtx:
            served = len(self.sent_blocks)
        if self.serve_budget is not None and served >= self.serve_budget:
            sess.note("serve-budget-exhausted")
            return
        data = self.payload.read_block(piece, begin, length)
        try:
            sess._send(7, struct.pack(">II", piece, begin) + data)
            with self.mtx:
                self.sent_blocks.append((piece, begin, length))
            sess.note("piece-out", piece=piece, begin=begin, length=length)
        except OSError:
            sess.alive = False

    def send_to_first(self, msg_id: int, payload: bytes = b"") -> None:
        """对第一条活会话发消息（BE-18 翻转驱动；无会话时静默丢弃）。"""
        for sess in self.sessions:
            if sess.alive:
                sess.send_cmd(msg_id, payload)
                return

    def snapshot(self) -> tuple[list[tuple[int, int, int]], list[tuple[int, int, int]]]:
        with self.mtx:
            return list(self.requests), list(self.sent_blocks)

    def session_log(self) -> list[dict]:
        with self.mtx:
            rows = []
            for sess in self.sessions:
                rows.extend(sess.log)
            return rows

    def stop(self) -> None:
        self.stop_flag.set()
        try:
            self.listener.close()
        except Exception:
            pass


class DialerPeer:
    """拨入型 fixture：连 ezr listen_port（ezr 视角入连）；可编程消息驱动。"""

    def __init__(self, host: str, port: int, infohash: bytes, peer_id: bytes,
                 bitfield_bytes: bytes = b""):
        if len(peer_id) != 20:
            raise ValueError(f"peer_id 必须为 20 字节，实际 {len(peer_id)}: {peer_id!r}")
        self.infohash = infohash
        self.peer_id = peer_id
        self.bitfield_bytes = bitfield_bytes
        self.sess: _Session | None = None
        self.src_port: int | None = None
        self.log: list[dict] = []
        self.requests: list[tuple[int, int, int]] = []
        self.received_blocks: list[tuple[int, int, int]] = []
        self.stop_flag = threading.Event()
        self.thread = threading.Thread(target=self._run, args=(host, port), daemon=True)
        self.thread.start()

    def _run(self, host: str, port: int) -> None:
        s = None
        for _ in range(50):
            try:
                s = socket.create_connection((host, port), timeout=2)
                break
            except OSError:
                if self.stop_flag.is_set():
                    return
                time.sleep(0.2)
        if s is None:
            return
        self.src_port = s.getsockname()[1]
        sess = _Session(s, f"to-{host}:{port}")
        self.sess = sess
        try:
            hs = struct.pack(">B", 19) + PROTO + b"\x00" * 8 \
                + self.infohash + self.peer_id
            sess._send_raw(hs)
            deadline = time.time() + 6.0
            while time.time() < deadline and len(sess.buf) < 68:
                sess._feed(0.2)
            if len(sess.buf) < 68 or sess.buf[1:20] != PROTO:
                sess.note("handshake-failed")
                return
            sess.buf = sess.buf[68:]
            sess.note("handshake-ok")
            if self.bitfield_bytes:
                sess._send(5, self.bitfield_bytes)
            while sess.alive and not self.stop_flag.is_set():
                sess.pump_messages(lambda mid, body: self._on_msg(sess, mid, body))
        except OSError as e:
            sess.note("oserr", detail=str(e))
        finally:
            try:
                sess.sock.close()
            except Exception:
                pass

    def _on_msg(self, sess: _Session, mid: int, body: bytes) -> None:
        if mid == 7 and len(body) >= 9:
            piece, begin = struct.unpack(">II", body[:8])
            self.received_blocks.append((piece, begin, len(body) - 8))
            sess.note("piece-in", piece=piece, begin=begin, length=len(body) - 8)
        elif mid == 0:
            sess.note("choke")
        elif mid == 1:
            sess.note("unchoke")
        elif mid == 6 and len(body) >= 12:
            piece, begin, length = struct.unpack(">III", body[:12])
            self.requests.append((piece, begin, length))
            sess.note("req", piece=piece, begin=begin, length=length)
        else:
            sess.note("msg", msg=mid, length=len(body))

    def send_cmd(self, msg_id: int, payload: bytes = b"") -> None:
        if self.sess is not None:
            self.sess.send_cmd(msg_id, payload)

    def interested(self) -> None:
        self.send_cmd(2)

    def not_interested(self) -> None:
        self.send_cmd(3)

    def choke(self) -> None:
        self.send_cmd(0)

    def unchoke(self) -> None:
        self.send_cmd(1)

    def request(self, piece: int, begin: int, length: int = BLOCK) -> None:
        self.send_cmd(6, struct.pack(">III", piece, begin, length))

    def stop(self) -> None:
        self.stop_flag.set()
        if self.sess is not None:
            self.sess.alive = False


class MetaPuller:
    """BEP 9 拉取侧：扩展握手 → ut_metadata 分片请求 → 拼接对账（BE-07）。"""

    def __init__(self, host: str, port: int, infohash: bytes, peer_id: bytes):
        if len(peer_id) != 20:
            raise ValueError(f"peer_id 必须为 20 字节，实际 {len(peer_id)}: {peer_id!r}")
        self.host = host
        self.port = port
        self.infohash = infohash
        self.peer_id = peer_id
        self.events: list[dict] = []
        self.metadata: bytes | None = None
        self.metadata_size: int | None = None
        self.error: str | None = None
        self.reply_peer_id: bytes | None = None

    def pull(self, pieces: "list[int]", timeout: float = 15.0) -> None:
        s = socket.create_connection((self.host, self.port), timeout=timeout)
        s.settimeout(timeout)
        try:
            reserved = b"\x00" * 5 + b"\x10" + b"\x00" * 2
            s.sendall(struct.pack(">B", 19) + PROTO + reserved
                      + self.infohash + self.peer_id)
            reply = self._recv_exact(s, 68)
            if reply is None or reply[1:20] != PROTO:
                self.error = "handshake"
                return
            self.reply_peer_id = reply[48:68]
            hs_payload = None
            deadline = time.time() + timeout
            while time.time() < deadline:
                payload = self._recv_msg(s, 3.0)
                if payload is None:
                    break
                if payload[0] == 20:
                    hs_payload = payload
                    break
            if hs_payload is None:
                self.error = "no-extended-handshake"
                return
            try:
                ext = bencodepy.decode(hs_payload[2:])
            except Exception:
                self.error = "bad-extended-handshake"
                return
            m = ext.get(b"m", {})
            ut_id = m.get(b"ut_metadata")
            meta_size = ext.get(b"metadata_size")
            self.events.append({"ev": "ext-handshake", "ut_metadata": ut_id,
                                "metadata_size": meta_size})
            if not isinstance(ut_id, int):
                self.error = "no-ut-metadata-id"
                return
            if isinstance(meta_size, int):
                self.metadata_size = meta_size
            got: dict[int, bytes] = {}
            rejects: set[int] = set()
            for p in pieces:
                req = bencodepy.encode({b"msg_type": 0, b"piece": p})
                s.sendall(struct.pack(">IB", 2 + len(req), 20)
                          + bytes([ut_id]) + req)
            deadline = time.time() + timeout
            pending = set(pieces)
            while time.time() < deadline and pending:
                payload = self._recv_msg(s, 3.0)
                if payload is None:
                    break
                if len(payload) < 2 or payload[0] != 20 or payload[1] != ut_id:
                    continue
                try:
                    d = bencodepy.decode(payload[2:])
                except Exception:
                    continue
                msg_type = d.get(b"msg_type")
                piece = d.get(b"piece")
                if msg_type == 1:
                    dict_len = len(bencodepy.encode(d))
                    got[piece] = payload[2 + dict_len:]
                    self.events.append({"ev": "data", "piece": piece,
                                        "bytes": len(got[piece]),
                                        "total_size": d.get(b"total_size")})
                    if piece == 0 and isinstance(d.get(b"total_size"), int):
                        self.metadata_size = d[b"total_size"]
                    pending.discard(piece)
                elif msg_type == 2:
                    rejects.add(piece)
                    self.events.append({"ev": "reject", "piece": piece})
                    pending.discard(piece)
            self.rejects = rejects
            self.got = got
            total = self.metadata_size
            if total is not None and all(
                    p in got for p in pieces
                    if p <= max(0, (total - 1)) // META_PIECE):
                blob = b"".join(got[p] for p in sorted(got))
                self.metadata = blob[:total] if total else blob
        finally:
            s.close()

    def _recv_exact(self, s: socket.socket, n: int) -> bytes | None:
        buf = b""
        while len(buf) < n:
            try:
                chunk = s.recv(n - len(buf))
            except (socket.timeout, OSError):
                return None
            if not chunk:
                return None
            buf += chunk
        return buf

    def _recv_msg(self, s: socket.socket, timeout: float) -> bytes | None:
        head = self._recv_exact(s, 4)
        if head is None:
            return None
        (n,) = struct.unpack(">I", head)
        if n == 0:
            return b"\x00"
        return self._recv_exact(s, n)

    def assembled_sha1(self) -> bytes | None:
        if self.metadata is None:
            return None
        return hashlib.sha1(self.metadata).digest()
