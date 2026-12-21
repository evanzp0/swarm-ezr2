#!/usr/bin/env python3
"""suite_magnet_task.py — 17-magnet-task QA 可执行套件（v1.0，QA 销项轮 20261220）。

对应 qa/17-magnet-task-qa.md v1.3（8 用例）+ features/17-magnet-task.feature（8 场景）。
fixture 三件：
- UtmPeer：原始 peer-wire 元数据 seeder（监听入连；BEP-10 扩展握手 m.ut_metadata=9 +
  metadata_size；BEP-9 request→data/reject/坏 data 可编程；ut_pex 注入臂；连接与分片
  帧全量记账 log）。
- MiniDhtNode：本地 UDP KRPC 响应器（ping/find_node/get_peers(values)/announce_peer，
  查询帧时间戳记账——MG-05 30s 重试轮对账载体；14-dht-qa 登记的 mini_dht_node 本体）。
- lsd_announce：BEP-14 BT-SEARCH 组播发送（239.192.152.143:6771，loopback iface + loop on）。

元数据来源链：ezr-mktorrent 产真实 .torrent → 裸 info 字典字节切片（raw bencode 深度
扫描）→ btih = sha1(info)（v2: btv2 = sha256(info)、btih = 截断 20B）→ magnet 链。
下载阶段 = LtPeer（pip libtorrent）做种同一种子——UtmPeer 只承载元数据面（无 piece）。

端到端口径：只经用户可达入口（TUI 按键/画面/磁盘产物）验证，不进入项目内部 API。
"""

from __future__ import annotations

import hashlib
import os
import re
import socket
import struct
import subprocess
import sys
import threading
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import (  # noqa: E402
    EzrApp, Env, Suite, assert_in, assert_not_in, registry_tasks,
)
from suite_bt_engine import (  # noqa: E402
    FILES, FSIZE, PIECE, MKTORRENT, MiniTracker, LtPeer,
)

PROTO = b"BitTorrent protocol"
CHUNK = 16384
LSD_GROUP = "239.192.152.143"
LSD_PORT = 6771


# ---------------------------------------------------------------------------
# bencode 最小实现（BEP-9/KRPC 帧编解码；不依赖第三方库语义）
# ---------------------------------------------------------------------------

def _bdecode(buf: bytes) -> tuple[object, int]:
    c = buf[0:1]
    if c == b"d":
        out, i = {}, 1
        while buf[i:i + 1] != b"e":
            k, n = _bdecode(buf[i:])
            i += n
            v, n = _bdecode(buf[i:])
            i += n
            out[k] = v
        return out, i + 1
    if c == b"l":
        out, i = [], 1
        while buf[i:i + 1] != b"e":
            v, n = _bdecode(buf[i:])
            i += n
            out.append(v)
        return out, i + 1
    if c == b"i":
        j = buf.index(b"e", 1)
        return int(buf[1:j]), j + 1
    j = buf.index(b":")
    n = int(buf[:j])
    return buf[j + 1:j + 1 + n], j + 1 + n


def _benc_str(b: bytes) -> bytes:
    return str(len(b)).encode() + b":" + b


def _bencode(obj) -> bytes:
    if isinstance(obj, bool):
        return b"i" + str(int(obj)).encode() + b"e"
    if isinstance(obj, dict):
        out = b"d"
        for k in sorted(obj.keys()):
            kb = k if isinstance(k, bytes) else str(k).encode()
            out += _benc_str(kb) + _bencode(obj[k])
        return out + b"e"
    if isinstance(obj, (list, tuple)):
        return b"l" + b"".join(_bencode(v) for v in obj) + b"e"
    if isinstance(obj, int):
        return b"i" + str(obj).encode() + b"e"
    if isinstance(obj, str):
        return _benc_str(obj.encode())
    return _benc_str(obj)


def raw_info_bytes(torrent_path: str) -> bytes:
    """裸 info 字典字节切片（重编码会破坏 SHA-1 对账，必须按偏移切）。"""
    buf = open(torrent_path, "rb").read()
    i = buf.find(b"4:infod")
    assert i >= 0, "torrent 无 info 字典"
    start = i + len(b"4:info")
    depth, j = 0, start
    while j < len(buf):
        c = buf[j:j + 1]
        if c in (b"d", b"l"):
            depth += 1
            j += 1
        elif c == b"i":
            j = buf.index(b"e", j) + 1
        elif c == b"e":
            depth -= 1
            j += 1
            if depth == 0:
                break
        else:
            k = buf.index(b":", j)
            j = k + 1 + int(buf[j:k])
    return buf[start:j]


def magnet_v1(btih_hex: str, tr_port: int | None = None, dn: str | None = None) -> str:
    m = f"magnet:?xt=urn:btih:{btih_hex}"
    if dn:
        m += f"&dn={dn}"
    if tr_port is not None:
        m += f"&tr=http%3A%2F%2F127.0.0.1%3A{tr_port}%2Fannounce"
    return m


# ---------------------------------------------------------------------------
# UtmPeer：元数据 seeder（原始 peer-wire）
# ---------------------------------------------------------------------------

class UtmPeer:
    """监听入连的原始 BT peer：BEP-10 扩展握手 + BEP-9 元数据服务。

    mode/参数:
      serve        —— 正常逐片回 data（默认）
      reject_first —— 前 K 个 request 回 reject（其后正常；「本轮结束下轮重试」臂）
      corrupt_first —— 首片首回 data 用零字节填充（SHA-1 必败，丢弃重拉臂；同片
                        再次 request 回真数据使会话可完成）
      size_only    —— 只发扩展握手声明 metadata_size，不回任何 data（MG-05 稳态）
      pex_endpoint —— 握手后发 ut_pex（added=[endpoint]）注入 PEX 候选源
    log 记录帧级事实（hs/req/data/reject/pex/eh），供 fixture 侧对账。
    """

    def __init__(self, name: str, port: int, info_bytes: bytes, hs_infohash: bytes,
                 reject_first: int = 0, corrupt_first: bool = False,
                 size_only: bool = False, pex_endpoint: tuple[str, int] | None = None,
                 pex_flag: bytes = b"\x02"):
        self.name = name
        self.port = port
        self.info = info_bytes
        self.hs_infohash = hs_infohash
        self.reject_first = reject_first
        self.corrupt_first = corrupt_first
        self.size_only = size_only
        self.pex_endpoint = pex_endpoint
        self.pex_flag = pex_flag
        self.log: list[tuple] = []
        self.stop_flag = threading.Event()
        self.peer_id = f"-QA1700-{name[:12].ljust(12, '0')}".encode()
        self._corrupt_served: set[int] = set()
        self._srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self._srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self._srv.bind(("127.0.0.1", port))
        self._srv.listen(8)
        self._srv.settimeout(0.3)
        threading.Thread(target=self._accept_loop, daemon=True).start()

    def wait_handshake(self, timeout: float = 30.0) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            if any(e[0] == "hs" for e in self.log):
                return True
            time.sleep(0.2)
        return False

    def req_pieces(self) -> list[int]:
        return [e[1] for e in self.log if e[0] == "req"]

    def stop(self):
        self.stop_flag.set()
        try:
            self._srv.close()
        except OSError:
            pass

    def _accept_loop(self):
        while not self.stop_flag.is_set():
            try:
                conn, _ = self._srv.accept()
            except socket.timeout:
                continue
            except OSError:
                return
            threading.Thread(target=self._handle, args=(conn,), daemon=True).start()

    def _handle(self, conn: socket.socket):
        try:
            conn.settimeout(0.3)
            hs = self._recv_exact(conn, 68)
            if hs is None:
                return
            ih = hs[28:48]
            self.log.append(("hs", ih.hex()))
            conn.sendall(struct.pack(">B", 19) + PROTO
                         + b"\x00\x00\x00\x00\x00\x10\x00\x01"
                         + self.hs_infohash + self.peer_id)
            # BEP-10：扩展握手 ext_id = 0；回复/请求用「对端声明 id」。
            peer_ut_id = 1
            peer_pex_id = 2
            peer_eh_seen = threading.Event()
            pex_sent = threading.Event()

            def send_pex_when_ready():
                if self.pex_endpoint is None:
                    return
                peer_eh_seen.wait(10)
                ip, port = self.pex_endpoint
                compact = socket.inet_aton(ip) + struct.pack(">H", port)
                pex = _bencode({"added": compact, "added.f": self.pex_flag})
                try:
                    conn.sendall(struct.pack(">IB", 2 + len(pex), 20)
                                 + bytes([peer_pex_id]) + pex)
                    self.log.append(("pex", self.pex_endpoint))
                except OSError:
                    pass
                pex_sent.set()

            if self.pex_endpoint is not None:
                threading.Thread(target=send_pex_when_ready, daemon=True).start()
            eh = {"m": {"ut_metadata": 9}, "metadata_size": len(self.info),
                  "p": self.port, "v": "utm-peer/1.0", "reqq": 255}
            payload = _bencode(eh)
            conn.sendall(struct.pack(">IB", 2 + len(payload), 20)
                         + b"\x00" + payload)
            buf = b""
            while not self.stop_flag.is_set():
                try:
                    chunk = conn.recv(65536)
                except socket.timeout:
                    continue
                except OSError:
                    return
                if not chunk:
                    self.log.append(("eof",))
                    return
                buf += chunk
                while len(buf) >= 4:
                    n = struct.unpack(">I", buf[:4])[0]
                    if len(buf) < 4 + n:
                        break
                    msg, buf = buf[4:4 + n], buf[4 + n:]
                    if not msg:
                        continue
                    if msg[0] != 20:
                        continue
                    mid, body = msg[1], msg[2:]
                    if mid == 0:
                        try:
                            d, _ = _bdecode(body)
                            m = d.get(b"m", {})
                            peer_ut_id = int(m.get(b"ut_metadata", 1))
                            peer_pex_id = int(m.get(b"ut_pex", 2))
                        except Exception:
                            pass
                        peer_eh_seen.set()
                        self.log.append(("eh", body[:80]))
                    elif mid == 9:
                        try:
                            d, _ = _bdecode(body)
                        except Exception:
                            continue
                        if d.get(b"msg_type") == 0:
                            piece = int(d.get(b"piece", 0))
                            self.log.append(("req", piece))
                            self._serve(conn, piece, peer_ut_id)
        finally:
            try:
                conn.close()
            except OSError:
                pass

    def _serve(self, conn: socket.socket, piece: int, reply_id: int):
        if self.size_only:
            return
        if self.reject_first > 0:
            self.reject_first -= 1
            payload = _bencode({b"msg_type": 2, b"piece": piece})
            conn.sendall(struct.pack(">IB", 2 + len(payload), 20)
                         + bytes([reply_id]) + payload)
            self.log.append(("reject", piece))
            return
        begin = piece * CHUNK
        chunk = self.info[begin:begin + CHUNK]
        if self.corrupt_first and piece not in self._corrupt_served:
            self._corrupt_served.add(piece)
            chunk = b"\x00" * len(chunk)
            self.log.append(("bad", piece))
        payload = _bencode({b"msg_type": 1, b"piece": piece,
                            b"total_size": len(self.info)}) + chunk
        try:
            conn.sendall(struct.pack(">IB", 2 + len(payload), 20)
                         + bytes([reply_id]) + payload)
            self.log.append(("data", piece))
        except OSError:
            pass

    @staticmethod
    def _recv_exact(conn: socket.socket, n: int) -> bytes | None:
        buf = b""
        conn.settimeout(3)
        while len(buf) < n:
            try:
                chunk = conn.recv(n - len(buf))
            except (socket.timeout, OSError):
                return None
            if not chunk:
                return None
            buf += chunk
        return buf


# ---------------------------------------------------------------------------
# MiniDhtNode：本地 KRPC 响应器（mini_dht_node 本体，14-dht-qa 同款）
# ---------------------------------------------------------------------------

class MiniDhtNode:
    """UDP KRPC 响应器：ping/find_node/get_peers(values)/announce_peer。

    values 注入 seeder（get_peers 应答 values=[[compact ip:port]]）；全部查询帧
    按 (t, q, infohash_hex) 记账——MG-04 DHT 源对账与 MG-05 30s 重试轮对账载体。
    """

    def __init__(self, port: int, values: list[tuple[str, int]] | None = None):
        self.port = port
        self.values = values or []
        self.log: list[tuple] = []
        self.stop_flag = threading.Event()
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind(("127.0.0.1", port))
        self.sock.settimeout(0.3)
        self.nid = (b"QA1700DHTNODE00" + b"\x00" * 5)[:20]
        threading.Thread(target=self._loop, daemon=True).start()

    def wait_ready(self, timeout: float = 3.0) -> bool:
        return True

    def get_peers_count(self, infohash_hex: str) -> int:
        return sum(1 for e in self.log
                   if e[1] == "get_peers" and e[2] == infohash_hex)

    def stop(self):
        self.stop_flag.set()
        self.sock.close()

    def _loop(self):
        while not self.stop_flag.is_set():
            try:
                data, addr = self.sock.recvfrom(2048)
            except socket.timeout:
                continue
            except OSError:
                return
            try:
                msg, _ = _bdecode(data)
            except Exception:
                continue
            if not isinstance(msg, dict) or msg.get(b"y") != b"q":
                continue
            q = msg.get(b"q", b"").decode(errors="replace")
            ih_hex = ""
            if isinstance(msg.get(b"a"), dict):
                ih = msg[b"a"].get(b"info_hash")
                if isinstance(ih, bytes):
                    ih_hex = ih.hex()
            self.log.append((time.time(), q, ih_hex, addr))
            t = msg.get(b"t", b"")
            rid = msg[b"a"].get(b"id", b"\x00" * 20) if isinstance(msg.get(b"a"), dict) else b"\x00" * 20
            if q == "ping" or q == "announce_peer":
                resp = {b"t": t, b"y": b"r", b"r": {b"id": self.nid}}
            elif q == "find_node":
                resp = {b"t": t, b"y": b"r", b"r": {b"id": self.nid, b"nodes": b""}}
            elif q == "get_peers":
                vals = [socket.inet_aton(ip) + struct.pack(">H", port)
                        for ip, port in self.values]
                resp = {b"t": t, b"y": b"r",
                        b"r": {b"id": self.nid, b"token": b"qa17token12345678",
                               b"values": vals}}
            else:
                continue
            try:
                self.sock.sendto(_bencode(resp), addr)
            except OSError:
                return


def lsd_announce(infohash_hex: str, port: int) -> None:
    """BEP-14 BT-SEARCH 组播 announce（loopback iface 发送 + loop on）。"""
    pkt = (f"BT-SEARCH * HTTP/1.1\r\n"
           f"Host: {LSD_GROUP}:{LSD_PORT}\r\n"
           f"Port: {port}\r\n"
           f"Infohash: {infohash_hex.upper()}\r\n"
           f"\r\n")
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF,
                     socket.inet_aton("127.0.0.1"))
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_LOOP, 1)
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_TTL, 1)
        for _ in range(3):
            s.sendto(pkt.encode(), (LSD_GROUP, LSD_PORT))
            time.sleep(0.3)
    finally:
        s.close()


# ---------------------------------------------------------------------------
# payload / torrent / magnet 组装
# ---------------------------------------------------------------------------

def make_magnet_payload(fixture_root: str, tag: str = "payload",
                        announce: str | None = None, version: str | None = None,
                        names: "tuple[str, ...]" = FILES) -> dict:
    """铺 payload（BEP-3 语义：save_path/name/<rel 裸名>）+ mktorrent 产种 + 裸 info 切片。"""
    pay = os.path.join(fixture_root, tag)
    lay = os.path.join(pay, "root")
    os.makedirs(lay, exist_ok=True)
    for name in names:
        with open(os.path.join(lay, name), "wb") as f:
            f.write(os.urandom(FSIZE))
    torrent = os.path.join(pay, "m.torrent")
    cmd = [MKTORRENT, "--out", torrent, "--piece-len", str(PIECE)]
    if version:
        cmd += ["--version", version]
    if announce:
        cmd += ["--announce", announce]
    cmd += [os.path.join(lay, n) for n in names]
    r = subprocess.run(cmd, capture_output=True, text=True)
    assert r.returncode == 0, f"mktorrent 失败: {r.stderr.strip()}"
    info = raw_info_bytes(torrent)
    out = {"pay": pay, "torrent": torrent, "info": info,
           "btih": hashlib.sha1(info).hexdigest()}
    if version == "v2":
        out["btv2"] = hashlib.sha256(info).hexdigest()
        out["btih"] = hashlib.sha256(info).hexdigest()[:40]
    return out


def craft_big_info(total: int = 65536) -> bytes:
    """手工构 total 字节的 v1 单文件 info 字典（MG-05 n=⌈65536/16384⌉=4）。

    SHA-1(info) 即 btih——先构 info 再算 btih，无需 seeder（无 peers 稳态）。"""
    base = {"length": 0, "name": "pad.bin", "piece length": 16384,
            "pieces": bytes(20)}
    base_len = len(_bencode(base)) + len(b"5:notes")
    n = total - base_len - 6
    for _ in range(4):
        n = total - base_len - len(str(n)) - 1
    info = dict(base, notes=b"x" * n)
    enc = _bencode(info)
    assert len(enc) == total, f"info 构造长度漂移: {len(enc)} != {total}"
    return enc


# ---------------------------------------------------------------------------
# 套件（用例层）
# ---------------------------------------------------------------------------

from suite_modify_bt import (  # noqa: E402
    _cycle_to_visible, _disk_file, _tab_to_button,
)

DEFAULT_SLOTS = "0/5"



def _click(app: EzrApp, col0: int, row0: int) -> None:
    """SGR 鼠标按下+抬起（关闭钮两段式命中——仅 Down 只进按压态不触发关闭）。"""
    app.send(f"mclick:{col0 + 1}:{row0 + 1}", f"mup:{col0 + 1}:{row0 + 1}")


def _row_cells(app: EzrApp, row: int) -> list[str]:
    """显示列级单元格串（CJK 占 2 列——格级定位，字符串索引在宽字行必漂移）。"""
    import wcwidth
    line = app.screen.buffer[row]
    cells = []
    for x in range(app.cols):
        d = line[x].data
        cells.append(d if d else " ")
    return cells


def _cell_index(cells: list[str], needle: str) -> int:
    """needle 首格显示列号（格级拼接查找；缺失回 -1 由调用方断言）。"""
    joined = "".join(cells)
    pos = joined.find(needle)
    return pos

def _free_listen_port() -> int:
    for port in (43899, 43901, 43903, 43907, 43909):
        with socket.socket() as s:
            try:
                s.bind(("127.0.0.1", port))
                return port
            except OSError:
                continue
    raise AssertionError("listen_port 候选端口全部被占")


def _b64decode(text: str) -> bytes:
    import base64
    return base64.b64decode(text) if text else b""


class _LeechPull:
    """原始 leecher：入连 ezr 做种任务，磁力拉取元数据（MG-06 做种侧判据）。

    流程：握手（btih）→ 读 ezr 扩展握手（frame(20,[0x00],dict)：m.ut_metadata id
    与 metadata_size）→ 逐片 request（用 ezr 声明的 ut_metadata id）→ 在本端声明 id
    （9）上收 data → 组装 SHA-1==btih。err 记录失败点。"""

    MY_UT_METADATA_ID = 9

    def __init__(self, target_port: int, info_bytes: bytes):
        self.target = ("127.0.0.1", target_port)
        self.info = info_bytes
        self.btih = hashlib.sha1(info_bytes).digest()
        self.log: list[tuple] = []
        self.err = ""
        self.sock: socket.socket | None = None

    def run(self) -> bool:
        try:
            s = socket.create_connection(self.target, timeout=5)
        except OSError as e:
            self.err = f"connect: {e}"
            return False
        self.sock = s
        try:
            s.settimeout(5)
            s.sendall(struct.pack(">B", 19) + PROTO
                      + b"\x00\x00\x00\x00\x00\x10\x00\x01"
                      + self.btih + b"-QA1700-leechpull000")
            hs = self._recv_exact(68)
            if hs is None:
                self.err = "握手无回应"
                return False
            my_eh = _bencode({"m": {"ut_metadata": self.MY_UT_METADATA_ID},
                              "p": 0, "v": "leech-pull/1.0", "reqq": 255})
            s.sendall(struct.pack(">IB", 2 + len(my_eh), 20)
                      + b"\x00" + my_eh)
            buf = b""
            ext_map = {}
            metadata_size = None
            deadline = time.time() + 20
            requested: set[int] = set()
            got: dict[int, bytes] = {}
            while time.time() < deadline:
                try:
                    chunk = s.recv(65536)
                except socket.timeout:
                    chunk = b""
                except OSError as e:
                    self.err = f"recv: {e}"
                    return False
                buf += chunk
                while len(buf) >= 4:
                    n = struct.unpack(">I", buf[:4])[0]
                    if len(buf) < 4 + n:
                        break
                    msg, buf = buf[4:4 + n], buf[4 + n:]
                    if not msg or msg[0] != 20:
                        continue
                    ext_id, body = msg[1], msg[2:]
                    if ext_id == 0:
                        try:
                            d, _ = _bdecode(body)
                        except Exception:
                            self.err = "ezr 扩展握手不可解析"
                            return False
                        self.log.append(("eh", body[:80]))
                        m = d.get(b"m", {})
                        ext_map = {k: int(v) for k, v in m.items()}
                        ms = d.get(b"metadata_size")
                        metadata_size = int(ms) if ms else None
                        if metadata_size != len(self.info):
                            self.err = (f"metadata_size 不符: "
                                        f"{metadata_size} != {len(self.info)}")
                            return False
                    elif ext_id == self.MY_UT_METADATA_ID:
                        try:
                            d, _ = _bdecode(body)
                        except Exception:
                            continue
                        if d.get(b"msg_type") == 1:
                            piece = int(d[b"piece"])
                            got[piece] = bytes(d[b"data"])
                            self.log.append(("data", piece))
            if not ext_map:
                self.err = "未见 ezr 扩展握手（ut_metadata 未上报）"
                return False
            ezr_ut = ext_map.get(b"ut_metadata")
            if not ezr_ut:
                self.err = "ezr 未声明 ut_metadata"
                return False
            total_pieces = (len(self.info) + CHUNK - 1) // CHUNK
            for piece in range(total_pieces):
                req = _bencode({b"msg_type": 0, b"piece": piece})
                s.sendall(struct.pack(">IB", 2 + len(req), 20)
                          + bytes([ezr_ut]) + req)
                self.log.append(("req", piece))
            deadline = time.time() + 20
            while len(got) < total_pieces and time.time() < deadline:
                try:
                    chunk = s.recv(65536)
                except socket.timeout:
                    continue
                except OSError as e:
                    self.err = f"recv: {e}"
                    return False
                buf += chunk
                while len(buf) >= 4:
                    n = struct.unpack(">I", buf[:4])[0]
                    if len(buf) < 4 + n:
                        break
                    msg, buf = buf[4:4 + n], buf[4 + n:]
                    if not msg or msg[0] != 20 or msg[1] != self.MY_UT_METADATA_ID:
                        continue
                    try:
                        d, consumed = _bdecode(msg[2:])
                    except Exception:
                        continue
                    if d.get(b"msg_type") == 1:
                        piece = int(d[b"piece"])
                        total = int(d[b"total_size"])
                        begin = piece * CHUNK
                        take = min(CHUNK, total - begin)
                        data = msg[2:][consumed:consumed + take]
                        if len(data) != take:
                            continue
                        got[piece] = data
                        self.log.append(("data", piece))
            if len(got) < total_pieces:
                self.err = f"data 分片缺失: {len(got)}/{total_pieces}"
                return False
            assembled = b"".join(got[i] for i in range(total_pieces))
            if hashlib.sha1(assembled).digest() != self.btih:
                self.err = "组装 SHA-1 != btih"
                return False
            return True
        finally:
            self.close()

    def _recv_exact(self, n: int) -> bytes | None:
        buf = b""
        while len(buf) < n:
            try:
                chunk = self.sock.recv(n - len(buf))
            except (socket.timeout, OSError):
                return None
            if not chunk:
                return None
            buf += chunk
        return buf

    def close(self):
        if self.sock is not None:
            try:
                self.sock.close()
            except OSError:
                pass
            self.sock = None


def _registry(home: str) -> list:
    """注册表任务列表（零任务现场文件缺失 → 空表）。"""
    path = os.path.join(home, ".ezr", "state", "registry.json")
    if not os.path.exists(path):
        return []
    return registry_tasks(home)


def _cmd_magnet(app: EzrApp, magnet: str) -> None:
    """A → 命令窗口 → 输入磁力/任意链接 → Enter（QA-MG-01 分流注入唯一入口）。"""
    app.send("a")
    assert app.wait_for("请输入命令或链接", 5), "命令窗口未打开"
    app.type_text(magnet)
    app.send("enter")


def _write_cfg(env: Env, extra_bt: str = "") -> str:
    env.write_config(
        "[common]\n"
        f'download_dir = "{env.save_dir}"\n'
        "\n"
        "[bt]\n"
        "use_dht = false\n"
        "use_lsd = false\n"
        + extra_bt
    )
    return env.config_path()


def _meta_window_ready(app: EzrApp, timeout: float = 15.0) -> bool:
    """元数据窗口或（元数据秒就绪后的）BT 对话框任一出现即视为分流成功。"""
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.25)
        t = app.text()
        if "获取元数据" in t or "添加任务：BT" in t:
            return True
    return False


def _wait_dialog(app: EzrApp, timeout: float = 90.0) -> bool:
    """元数据就绪 → 「添加任务：BT」对话框出现（BEP-9 全链完成）。"""
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.3)
        if "添加任务：BT" in app.text():
            return True
    return False


class MagnetTaskSuite(Suite):
    def __init__(self):
        super().__init__("17-magnet-task", port_base=43600)

    def run(self) -> list:
        for name in ("mg_01", "mg_02", "mg_03", "mg_04", "mg_05",
                     "mg_06", "mg_07", "mg_08"):
            if hasattr(self, f"_case_{name}"):
                getattr(self, f"_case_{name}")()
        return self.results

    # -- QA-MG-01 -------------------------------------------------------------

    def _case_mg_01(self):
        """QA-MG-01（17-magnet-task-01）命令窗口磁力分流 10 臂 + 多行首行 + 判重。

        分流臂（feature Examples v1.3 全行）：magnet 完整/裸 40hex 大写/btmh 三臂
        → 元数据窗口（种子行所见即所输；裸 40hex = 补头后 magnet）；裸 64hex/ftp
        → `暂不支持该类型的链接`；btmh 短尾/multihash 前缀非 1220/无 xt/xt 非 btih/
        infohash 非 40hex → `无效的磁力链`；多行仅首行处理。
        判重：任务域（任务已建后同 btih 重输入）→ `该链接的任务已存在`。
        会话域判重臂：元数据窗口模态阻断命令窗口输入（'a' 无响应，模态实测），
        meta.rs 会话判重分支不经用户入口可达——登记 handoff 规格可达性分歧（待批）。
        """
        @self.case("QA-MG-01")
        def go(env: Env):
            _write_cfg(env)
            app = EzrApp(env.home, save_dir=None, rows=50)
            try:
                assert app.wait_for("EZR Downloader", 10), "启动"
                btih = "08ada5a7a6183aae1e09d831df6748d566095a10"

                def close_modal():
                    app.send("esc")
                    app.pump(0.3)
                    app.send("esc")
                    app.pump(0.3)

                # 臂 1：magnet 完整 → 元数据窗口（种子行原文）
                _cmd_magnet(app, magnet_v1(btih, dn="ubuntu.iso"))
                assert _meta_window_ready(app), "磁力臂应打开元数据窗口"
                assert_not_in("无效的磁力链", app.text(), "合法磁力不得报错")
                close_modal()
                # 臂 2：裸 40hex 大写 → 补头臂
                _cmd_magnet(app, btih.upper())
                assert _meta_window_ready(app), "裸 40hex 应进补头臂"
                raw = app.raw_text()
                assert_in(f"urn:btih:{btih.upper()}", raw,
                          "补头臂种子行应显示补头后 magnet（大写保留，D121②）")
                close_modal()
                # 臂 3：btmh 合法形态 → 元数据窗口
                fake_btv2 = "0e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90"
                _cmd_magnet(app, f"magnet:?xt=urn:btmh:1220{fake_btv2}&dn=v2.iso")
                assert _meta_window_ready(app), "btmh 合法形态应进磁力臂（v1.3）"
                close_modal()
                # 臂 4-10：非法臂 → 错误窗口，不开元数据窗口
                illegal = [
                    (btih.upper() + "EF", "暂不支持该类型的链接"),
                    ("magnet:?xt=urn:btmh:12200e8f", "无效的磁力链"),
                    ("magnet:?xt=urn:btmh:22000e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0"
                     "a1b2c3d4e5f60718293a4b5c6d7e8f90", "无效的磁力链"),
                    ("magnet:?dn=ubuntu.iso", "无效的磁力链"),
                    ("magnet:?xt=urn:sha1:0123456789012345678901234567890123456789",
                     "无效的磁力链"),
                    ("magnet:?xt=urn:btih:zzzz", "无效的磁力链"),
                    ("ftp://fixture.local/a.bin", "暂不支持该类型的链接"),
                ]
                for inp, expect in illegal:
                    _cmd_magnet(app, inp)
                    assert app.wait_for(expect, 5), \
                        f"{inp[:44]} 应报 `{expect}`"
                    app.pump(0.3)
                    assert "获取元数据" not in app.text(), \
                        f"{inp[:44]} 非法臂不得打开元数据窗口"
                    close_modal()
                # 多行：仅首行处理且磁力臂生效
                _cmd_magnet(app, magnet_v1(btih, dn="multi.iso") + "\nftp://x/y")
                assert _meta_window_ready(app), "多行应处理首行磁力臂"
                assert_not_in("暂不支持该类型的链接", app.text(),
                              "多行第二行不得抢先生效")
                close_modal()
                # 判重（任务域）由 QA-MG-03 建任务后承载；此处验证会话域模态事实：
                _cmd_magnet(app, magnet_v1(btih, dn="live.iso"))
                assert _meta_window_ready(app), "会话打开"
                app.send("a")
                app.pump(0.8)
                assert_not_in("请输入命令或链接", app.text(),
                              "元数据模态阻断命令窗口（会话域判重臂不可达的实测依据）")
                close_modal()
            finally:
                app.graceful_quit()

    # -- QA-MG-02 -------------------------------------------------------------

    def _case_mg_02(self):
        """QA-MG-02（17-magnet-task-02）元数据窗口全形态 + 三通道关闭 + 判重会话域。

        size_only UtmPeer（只声明 metadata_size=65536 不回分片）撑起长稳会话：
        69×9 几何/标题/[✗]/种子行 wrap 只读/状态行 `连接 peer 1 个 · 元数据 0/4 分片`
        （D123② v1.2 口径）/进度条/提示行/[ 取消 ]/任务列表无新任务（槽位不变 D123①）；
        Esc/[✗] 点/[ 取消 ] 点三通道关闭均终止会话（关闭后主界面恢复、注册表零条目）。
        """
        @self.case("QA-MG-02")
        def go(env: Env):
            tr_port = self._next_port()
            utm_port = self._next_port()
            big = craft_big_info()
            btih = hashlib.sha1(big).hexdigest()
            utm = UtmPeer("mg02", utm_port, big, bytes.fromhex(btih),
                          size_only=True)
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}"])
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n')
                app = EzrApp(env.home, save_dir=None)
                try:
                    assert app.wait_for("EZR Downloader", 10), "启动"
                    magnet = magnet_v1(btih, tr_port=tr_port, dn="mg02.iso")
                    _cmd_magnet(app, magnet)
                    assert app.wait_for("获取元数据", 10), "元数据窗口应打开"
                    # 几何：69×9 圆角模态（标题在顶边框行）
                    trow = app.find_row("获取元数据")
                    assert trow is not None, "标题行"
                    cells = _row_cells(app, trow)
                    joined = "".join(cells)
                    l = _cell_index(cells, "╭")
                    r = joined.index("╮", l)
                    assert r - l + 1 == 69, f"元数据窗口宽应 69（实测 {r-l+1}）"
                    bottom = app.display_rows()[trow + 8]
                    assert "╰" in bottom and "╯" in bottom, "9 行高度（trow+8 = 底边框）"
                    assert "[✗]" in joined, "顶边框右端 [✗]"
                    # 状态行：size_only peer 建立连接 → 连接 peer 1 个 · 元数据 0/4 分片
                    ok = False
                    deadline = time.time() + 20
                    while time.time() < deadline:
                        app.pump(0.3)
                        if "连接 peer 1 个" in app.text() and "元数据 0/4 分片" in app.text():
                            ok = True
                            break
                    assert ok, "状态行应显示 连接 peer 1 个 · 元数据 0/4 分片（D123②）"
                    assert_in("关闭窗口将终止本次任务创建", app.text(), "提示行 DIM")
                    assert_in("[ 取消 ]", app.text(), "取消按钮")
                    assert_in(DEFAULT_SLOTS, app.text(), "任务列表无新任务（槽位不变）")
                    # 种子行原文（break_links VS15 → 原始字节流口径）
                    assert_in("magnet:?xt=urn:btih:", app.raw_text(), "种子行 magnet 原文")
                    # 会话域判重：模态阻断（详见 QA-MG-01 披露）
                    app.send("a")
                    app.pump(0.8)
                    assert_not_in("请输入命令或链接", app.text(), "模态阻断命令窗口")
                    # 通道 1：Esc
                    app.send("esc")
                    assert app.wait_gone("获取元数据", 5), "Esc 关闭元数据窗口"
                    assert not _registry(env.home), "关闭后注册表零条目"
                    app.send("h")
                    assert app.wait_for("帮助", 4), "关闭后主界面恢复（H 帮助可达）"
                    app.send("esc")
                    app.pump(0.3)
                    # 通道 2：[✗] 点击
                    _cmd_magnet(app, magnet)
                    assert app.wait_for("获取元数据", 10), "窗口重开"
                    trow = app.find_row("获取元数据")
                    cells = _row_cells(app, trow)
                    col = _cell_index(cells, "✗")
                    _click(app, col, trow)
                    assert app.wait_gone("获取元数据", 5), "[✗] 关闭元数据窗口"
                    assert not _registry(env.home), "[✗] 关闭后注册表零条目"
                    # 通道 3：[ 取消 ] 点击
                    _cmd_magnet(app, magnet)
                    assert app.wait_for("获取元数据", 10), "窗口重开"
                    brow = app.find_row("[ 取消 ]")
                    assert brow is not None, "取消按钮行"
                    cells = _row_cells(app, brow)
                    col = _cell_index(cells, "[ 取")
                    assert col >= 0, f"取消按钮行格级定位失败: {''.join(cells)!r}"
                    _click(app, col + 2, brow)
                    assert app.wait_gone("获取元数据", 5), "[ 取消 ] 关闭元数据窗口"
                    assert not _registry(env.home), "[ 取消 ] 关闭后注册表零条目"
                finally:
                    app.graceful_quit()
            finally:
                utm.stop()
                tracker.stop()

    # -- QA-MG-06 -------------------------------------------------------------

    def _case_mg_06(self):
        """QA-MG-06（17-magnet-task-06）持久化与恢复不重拉 + 做种侧 ut_metadata 响应。

        ①会话期退出无痕：会话存活时优雅退出 → 重启注册表零条目、重添加可行（D124①）；
        ②任务恢复不重拉：仅添加暂停任务 → 退出重启 → 任务恢复 [已暂停] + 注册表
        magnet 原文/btih/info b64 字节核对（D124②）+ 空格恢复下载全程 UtmPeer 零新
        request 帧（info b64 重建不重拉）→ 完成转做种；③T trackers 窗口含 tr= 来源行；
        ④做种侧：原始 leecher 入连做种任务 → ezr 扩展握手上报 ut_metadata id 与
        metadata_size → request 分片回 data → 组装 SHA-1==btih（FR-02-18 既有口径，
        磁力任务与 .torrent 同构）。M/T/B/P/空格/Ctrl+R 全交互判据复用 QA-MB/QA-TW/
        QA-BE 既有用例（.torrent 任务同构承载），本用例不重复执行。
        """
        @self.case("QA-MG-06")
        def go(env: Env):
            listen_port = _free_listen_port()
            tr_port = self._next_port()
            utm_port = self._next_port()
            lt_port = self._next_port()
            p = make_magnet_payload(env.fixture_root, "payload")
            utm = UtmPeer("mg06", utm_port, p["info"], bytes.fromhex(p["btih"]))
            lt = LtPeer("mg06lt", lt_port, p["torrent"], p["pay"])
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}",
                                          f"127.0.0.1:{lt_port}"])
            try:
                assert tracker.wait_ready() and lt.wait_total_done(4 * FSIZE, 30)
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n"
                    "[bt]\n"
                    "use_dht = false\n"
                    "use_lsd = false\n"
                    f"listen_port = {listen_port}\n"
                    f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n'
                )
                # ① 会话期退出无痕
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p["btih"], tr_port=tr_port))
                    assert _meta_window_ready(app), "会话窗口（窗口或就绪对话框）"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise
                assert not _registry(env.home), "会话期退出零注册表痕迹（D124①）"
                reqs_after_session = len(utm.req_pieces())
                # ② 仅添加暂停任务 → 退出重启恢复不重拉
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10), "重启"
                    _cmd_magnet(app, magnet_v1(p["btih"], tr_port=tr_port))
                    assert _wait_dialog(app, 60), "元数据就绪"
                    _tab_to_button(app, "仅添加", max_tabs=16)
                    app.send("enter")
                    assert app.wait_for("已暂停，按空格开始", 6)
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise
                tasks = _registry(env.home)
                assert len(tasks) == 1, "任务落库"
                entry = tasks[0]
                bt = entry.get("bt", {})
                assert bt.get("magnet") == magnet_v1(p["btih"], tr_port=tr_port), \
                    "注册表 magnet 原文（D124②）"
                assert bt.get("btih_hex", "").lower() == p["btih"], \
                    "注册表 btih_hex 小写（D124②）"
                info_b64 = bt.get("info_bytes_b64") or ""
                assert info_b64 and _b64decode(info_b64) == p["info"], \
                    "注册表 info_bytes_b64 字节级核对（D124②）"
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10), "二次重启恢复"
                    assert app.wait_for("已暂停", 10), "磁力任务恢复 [已暂停]"
                    reqs_before_resume = len(utm.req_pieces())
                    app.send("space")
                    assert app.wait_for("下载中", 10), "空格恢复下载"
                    lay = os.path.join(p["pay"], "root")

                    def bt_done() -> bool:
                        for n in FILES:
                            f = _disk_file(env.save_dir, n)
                            if f is None:
                                return False
                            if open(f, "rb").read() != open(
                                    os.path.join(lay, n), "rb").read():
                                return False
                        return True

                    assert _poll_for(120, lambda: (app.pump(0.4), bt_done())[1]), \
                        "恢复后下载完成且字节一致"
                    assert len(utm.req_pieces()) == reqs_before_resume, \
                        "恢复下载不重拉元数据（ut_metadata 零新 request 帧，D124②）"
                    assert _cycle_to_visible(app, "做种", 20), "完成转做种"
                    # ③ T trackers 窗口 tr= 来源行（URL 行 break_links VS15 注入，
                    # 断言前剥离 ANSI 转义再匹配连续 URL）
                    app.send("t")
                    assert app.wait_for("Trackers", 5), "T 窗口"
                    raw = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", app.raw_text())
                    assert_in(f"http://127.0.0.1:{tr_port}/announce", raw,
                              "T 窗口含 tr= 来源行（四来源合并去重）")
                    app.send("esc")
                    app.pump(0.4)
                    # ④ 做种侧：原始 leecher 磁力拉取元数据（app 存活期内连接
                    # listen_port——退出后端口关闭）
                    leech = _LeechPull(listen_port, p["info"])
                    try:
                        ok = leech.run()
                        assert ok, f"做种侧 ut_metadata 拉取应完成: {leech.err}"
                    finally:
                        leech.close()
                finally:
                    app.graceful_quit()
            finally:
                utm.stop()
                lt.shutdown()
                tracker.stop()

    def _case_mg_07(self):
        """QA-MG-07（17-magnet-task-07）ezr-demo 演示臂——S（判据内嵌）。

        S 判据：demo 元数据窗口结构断言由 demo 守卫单测承载（ezr-demo 守卫测试族
        内含元数据窗口标题/种子行/状态行/进度条/取消钮断言，cargo test 全绿为
        交叉对账证据）；demo 永久豁免 six-pack 各角色处理（操作者 20261109 裁决）
        + demo PTY verify 家族为版本级脚本、无元数据窗口条目（20261110 裁决沿袭
        不修）——本套件不再为豁免产物新建 PTY 驱动，产品侧同构结构已由
        QA-MG-02 全形态断言承载。
        """
        self.skip("QA-MG-07",
                  "S：demo 元数据窗口结构 = demo 守卫单测承载（全绿交叉对账）+ "
                  "demo 豁免裁决（20261109）+ 产品侧 QA-MG-02 同构断言已覆盖；"
                  "demo PTY 演示臂不新建驱动")

    # -- QA-MG-08 -------------------------------------------------------------

    def _case_mg_08(self):
        """QA-MG-08（17-magnet-task-08）v2-only 磁力 urn:btmh 全链 + 同链判重。

        fixture = ezr-mktorrent --version v2 产 v2-only 种子（info dict 含 file tree
        与 piece layers）+ UtmPeer（hs = sha256 截断 20B）+ LtPeer v2 做种：btmh 链
        → 元数据窗口（种子行 btmh 原文）→ sha256 双对账就绪 → BT 对话框（种子行
        btmh 只读、真实树全选）→ 确认下载完成转做种（产物逐字节一致）→ 同链判重
        （btih = sha256 截断小写，任务域）。非法 btmh 变体/裸 64hex 臂已随 QA-MG-01
        扩面执行（对账不重复）。
        """
        @self.case("QA-MG-08")
        def go(env: Env):
            tr_port = self._next_port()
            utm_port = self._next_port()
            lt_port = self._next_port()
            p = make_magnet_payload(env.fixture_root, "payload", version="v2")
            btv2 = p["btv2"]
            btih = p["btih"]
            utm = UtmPeer("mg08", utm_port, p["info"], bytes.fromhex(btih))
            lt = LtPeer("mg08lt", lt_port, p["torrent"], p["pay"])
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}",
                                          f"127.0.0.1:{lt_port}"])
            try:
                assert tracker.wait_ready() and lt.wait_total_done(4 * FSIZE, 40), \
                    "v2 seeder 校验"
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n')
                app = EzrApp(env.home, save_dir=None, rows=50)
                magnet = f"magnet:?xt=urn:btmh:1220{btv2}&dn=mg08.iso"
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet)
                    assert _meta_window_ready(app), "btmh 臂进元数据窗口（v1.3）"
                    assert app.wait_for("添加任务：BT", 90), \
                        "sha256 双对账就绪 → BT 对话框"
                    assert_in("已选 4 个文件", app.text(), "v2 真实树默认全选")
                    assert_in("urn:btmh:1220", app.raw_text(), "种子行 btmh 原文")
                    _tab_to_button(app, "立即下载", max_tabs=16)
                    app.send("enter")
                    # 断言锚定最终态常驻文本（toast 瞬时可被顶替——QA 纪律）
                    assert app.wait_for("[下载中]", 10), \
                        "任务创建即就绪态（任务行 [下载中] 徽标，无元数据阶段）"
                    lay = os.path.join(p["pay"], "root")

                    def bt_done() -> bool:
                        for n in FILES:
                            f = _disk_file(env.save_dir, n)
                            if f is None:
                                return False
                            if open(f, "rb").read() != open(
                                    os.path.join(lay, n), "rb").read():
                                return False
                        return True

                    assert _poll_for(150, lambda: (app.pump(0.4), bt_done())[1]), \
                        "v2 下载完成且产物逐字节一致"
                    assert _cycle_to_visible(app, "做种", 20), "转做种"
                    tasks = _registry(env.home)
                    assert len(tasks) == 1, "注册表一条目"
                    bt = tasks[0].get("bt", {})
                    assert bt.get("btih_hex", "").lower() == btih, \
                        "判重 btih = sha256 截断小写（注册表核对）"
                    assert _b64decode(bt.get("info_bytes_b64") or "") \
                        == p["info"], "info_bytes_b64 = v2 info 字典字节"
                    # 同链判重（任务域）
                    _cmd_magnet(app, magnet)
                    assert app.wait_for("该链接的任务已存在", 5), "同 btmh 链判重"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    app.graceful_quit()
            finally:
                utm.stop()
                lt.shutdown()
                tracker.stop()

    # -- QA-MG-03 -------------------------------------------------------------

    def _case_mg_03(self):
        """QA-MG-03（17-magnet-task-03）就绪对话框确认层 + 端到端下载做种。

        确认链：种子行只读（键入不变）/真实树默认全选（☑×4）/tr 预填（URL 解码）/
        立即下载 → toast `✓ 已添加任务 #<id>: root（BT，已选 4/4 文件）`（D50 口径）/
        任务 [下载中] → LtPeer 做种下载至完成转做种 + 产物字节级一致；仅添加 →
        `⏸ 已添加任务 …（已暂停，按空格开始）` + 空格直接下载（D122③）；取消 →
        无任务无注册表条目（D122④）；判重 → 任务域 `该链接的任务已存在`。
        """
        @self.case("QA-MG-03")
        def go(env: Env):
            tr_port = self._next_port()
            utm_port = self._next_port()
            lt_port = self._next_port()
            utm2_port = self._next_port()
            lt2_port = self._next_port()
            utm3_port = self._next_port()
            p1 = make_magnet_payload(env.fixture_root, "payload1")
            p2 = make_magnet_payload(env.fixture_root, "payload2")
            p3 = make_magnet_payload(env.fixture_root, "payload3")
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}",
                                          f"127.0.0.1:{lt_port}",
                                          f"127.0.0.1:{utm2_port}",
                                          f"127.0.0.1:{lt2_port}",
                                          f"127.0.0.1:{utm3_port}"])
            utm = UtmPeer("mg03a", utm_port, p1["info"], bytes.fromhex(p1["btih"]))
            lt = LtPeer("mg03lt", lt_port, p1["torrent"], p1["pay"])
            utm2 = UtmPeer("mg03b", utm2_port, p2["info"], bytes.fromhex(p2["btih"]))
            lt2 = LtPeer("mg03lt2", lt2_port, p2["torrent"], p2["pay"])
            utm3 = UtmPeer("mg03c", utm3_port, p3["info"], bytes.fromhex(p3["btih"]))
            peers = [utm, lt, utm2, lt2, utm3]
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                for s, n in ((lt, "lt1"), (lt2, "lt2")):
                    assert s.wait_total_done(4 * FSIZE, 30), f"{n} 校验超时"
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n')
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10), "启动"
                    mag1 = magnet_v1(p1["btih"], tr_port=tr_port, dn="mg03a.iso")
                    _cmd_magnet(app, mag1)
                    assert _wait_dialog(app, 60), "元数据就绪应弹 BT 对话框"
                    # 种子行只读：键入不改变内容
                    before = app.text()
                    app.type_text("xxx")
                    app.pump(0.4)
                    assert app.text() == before, "种子行只读（键入不改变内容，D122①）"
                    # 真实树默认全选（文件行 [x]、根行收拢 ▸；已选锚 = 底部合计，D49）
                    assert_in("已选 4 个文件", app.text(),
                              "真实树默认全选（底部合计已选 4 个文件）")
                    assert_in("[x] ▸ root/", app.text(), "树根行收拢形态（文件已勾选）")
                    # tr 预填（磁力 tr= 参数：种子行编码形态 + trackers 框解码形态，
                    # break_links VS15 使解码 URL 只有原始字节流可见）
                    assert_in(f"http%3A%2F%2F127.0.0.1%3A{tr_port}%2Fannounce",
                              app.raw_text(), "种子行 tr= 参数显示")
                    assert_in(f"http://127.0.0.1:{tr_port}/announce", app.raw_text(),
                              "trackers 预填 = tr= 解码 URL")
                    # 立即下载确认
                    _tab_to_button(app, "立即下载", max_tabs=16)
                    app.send("enter")
                    assert app.wait_for("已添加任务", 6), "确认应建任务"
                    assert_in("已选 4/4 文件", app.text(), "toast 已选 4/4 文件（D50）")
                    assert app.wait_for("下载中", 10), "任务创建即就绪态（无元数据阶段）"
                    # 下载至完成 → 做种 + 产物字节一致
                    lay = os.path.join(p1["pay"], "root")
                    def bt_done() -> bool:
                        for n in FILES:
                            f = _disk_file(env.save_dir, n)
                            if f is None:
                                return False
                            if open(f, "rb").read() != open(
                                    os.path.join(lay, n), "rb").read():
                                return False
                        return True

                    assert _poll_for(120, lambda: (app.pump(0.4), bt_done())[1]), \
                        "BT 下载应完成且四文件字节级一致（预分配落盘 ≠ 完成）"
                    assert _cycle_to_visible(app, "做种", 20), "完成应自动做种（D45）"
                    tasks = _registry(env.home)
                    assert len(tasks) == 1, "注册表恰一条目"
                    entry = tasks[0]
                    assert entry.get("bt", {}).get("magnet") == mag1, \
                        "注册表 magnet 原文（D124②）"
                    # 判重（任务域）
                    _cmd_magnet(app, magnet_v1(p1["btih"], dn="dup.iso"))
                    assert app.wait_for("该链接的任务已存在", 5), "任务域判重"
                    app.send("esc")
                    app.pump(0.4)
                    # 仅添加臂（payload2）
                    _cmd_magnet(app, magnet_v1(p2["btih"], tr_port=tr_port))
                    assert _wait_dialog(app, 60), "payload2 元数据就绪"
                    _tab_to_button(app, "仅添加", max_tabs=16)
                    app.send("enter")
                    assert app.wait_for("已暂停，按空格开始", 6), \
                        "仅添加 → ⏸ 已暂停 toast（D122③）"
                    # 空格直接下载（无元数据获取臂）
                    app.send("esc")
                    app.pump(0.4)
                    app.send("space")
                    assert app.wait_for("下载中", 10), "空格直接进入下载"
                    # 取消臂（payload3）
                    _cmd_magnet(app, magnet_v1(p3["btih"], tr_port=tr_port))
                    assert _wait_dialog(app, 60), "payload3 元数据就绪"
                    app.send("esc")
                    assert app.wait_gone("添加任务：BT", 5), "取消关闭对话框"
                    tasks3 = _registry(env.home)
                    assert all(t.get("bt", {}).get("magnet") != magnet_v1(p3["btih"])
                               for t in tasks3), "取消不落注册表（D122④）"
                finally:
                    app.graceful_quit()
            finally:
                for s in peers:
                    if isinstance(s, UtmPeer):
                        s.stop()
                    else:
                        s.shutdown()
                tracker.stop()

    # -- QA-MG-04 -------------------------------------------------------------

    def _case_mg_04(self):
        """QA-MG-04（17-magnet-task-04）候选来源与分片帧端到端 + reject/坏 data 臂。

        来源臂（各自隔离环境，fixture 侧可观测）：①tracker announce（static peer）
        → utm 握手 + request 分片帧（piece 0 起）+ 组装就绪 + 确认后下载完成转做种；
        ②DHT get_peers values（mini KRPC 节点 + dht_entries 引导）；③PeX（已连 peer
        发 ut_pex added 注入第二 peer）；④reject 臂（前 2 请求回 reject，重试后完成）；
        ⑤坏 data 臂（首回零字节 SHA-1 必败 → 丢弃重拉 → 二回真数据完成）。
        LSD 源臂：BT-SEARCH 组播发送本沙箱不可达（沿袭 20261213 遗留受限项，S 判据
        登记套件结果与 handoff）。
        """
        @self.case("QA-MG-04")
        def go(env: Env):
            # ① tracker 源 + 分片帧 + 下载完成
            tr_port = self._next_port()
            utm_port = self._next_port()
            lt_port = self._next_port()
            p = make_magnet_payload(env.fixture_root, "payload1")
            utm = UtmPeer("mg04a", utm_port, p["info"], bytes.fromhex(p["btih"]))
            lt = LtPeer("mg04lt", lt_port, p["torrent"], p["pay"])
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr1.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}",
                                          f"127.0.0.1:{lt_port}"])
            try:
                assert tracker.wait_ready() and lt.wait_total_done(4 * FSIZE, 30)
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n')
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p["btih"], tr_port=tr_port))
                    assert _wait_dialog(app, 60), "tracker 源元数据就绪"
                    assert utm.wait_handshake(5), "tracker 源应建立连接"
                    reqs = utm.req_pieces()
                    assert reqs and reqs[0] == 0, \
                        f"ut_metadata request 应 piece 0 起（实测 {reqs[:4]}）"
                    assert len(reqs) >= (len(p["info"]) + CHUNK - 1) // CHUNK, \
                        "分片 request 覆盖全部 piece"
                    _tab_to_button(app, "立即下载", max_tabs=16)
                    app.send("enter")
                    assert app.wait_for("已添加任务", 6)
                    deadline = time.time() + 90
                    while time.time() < deadline and not all(
                            _disk_file(env.save_dir, n) for n in FILES):
                        app.pump(0.5)
                    assert all(_disk_file(env.save_dir, n) for n in FILES), "下载完成"
                    assert _cycle_to_visible(app, "做种", 20), "转做种"
                finally:
                    app.graceful_quit()
            finally:
                utm.stop()
                lt.shutdown()
                tracker.stop()

            # ② DHT 源（mini KRPC 节点 values 注入）
            dht_port = self._next_port()
            utm2_port = self._next_port()
            p2 = make_magnet_payload(env.fixture_root, "payload2")
            utm2 = UtmPeer("mg04dht", utm2_port, p2["info"], bytes.fromhex(p2["btih"]))
            dht = MiniDhtNode(dht_port, values=[("127.0.0.1", utm2_port)])
            try:
                env2_cfg = (
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n"
                    "[bt]\n"
                    "use_dht = true\n"
                    "use_lsd = false\n"
                    f'dht_entries = ["127.0.0.1:{dht_port}"]\n'
                )
                env.write_config(env2_cfg)
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p2["btih"]))
                    assert _wait_dialog(app, 60), "DHT 源元数据就绪"
                    assert utm2.wait_handshake(5), "DHT values 候选应被拨号"
                    assert dht.get_peers_count(p2["btih"]) >= 1, \
                        "mini DHT 应收到 get_peers（DHT 源 fixture 侧可观测）"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    app.graceful_quit()
            finally:
                utm2.stop()
                dht.stop()

            # ③ PeX 源（已连 peer ut_pex 注入；size_only 撑住会话使 PEX 候选
            # 先于元数据就绪被拨——注入目标为唯一供数据 peer，就绪即证 PeX 源）
            tr3 = self._next_port()
            utm3_port = self._next_port()
            utm4_port = self._next_port()
            p3 = make_magnet_payload(env.fixture_root, "payload3")
            utm3 = UtmPeer("mg04pex", utm3_port, p3["info"],
                           bytes.fromhex(p3["btih"]), size_only=True,
                           pex_endpoint=("127.0.0.1", utm4_port))
            utm4 = UtmPeer("mg04pex2", utm4_port, p3["info"], bytes.fromhex(p3["btih"]))
            tracker3 = MiniTracker(tr3, os.path.join(env.fixture_root, "tr3.jsonl"),
                                   static=[f"127.0.0.1:{utm3_port}"])
            try:
                assert tracker3.wait_ready()
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n"
                    "[bt]\n"
                    "use_dht = false\n"
                    "use_lsd = false\n"
                    f'trackers = ["http://127.0.0.1:{tr3}/announce"]\n'
                )
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p3["btih"], tr_port=tr3))
                    assert utm3.wait_handshake(30), "PeX 源臂应先连接 size_only peer"
                    assert _wait_dialog(app, 90), "PeX 注入候选供数据 → 元数据就绪"
                    assert utm3.log and any(e[0] == "pex" for e in utm3.log), \
                        "已连 peer 应发出 ut_pex"
                    assert utm4.wait_handshake(5), \
                        "ut_pex added 候选应被拨号（PeX 源 fixture 侧可观测）"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    app.graceful_quit()
            finally:
                utm3.stop()
                utm4.stop()
                tracker3.stop()

            # ④ reject 臂：前 2 请求 reject → 重试完成
            tr4 = self._next_port()
            utm5_port = self._next_port()
            p4 = make_magnet_payload(env.fixture_root, "payload4")
            utm5 = UtmPeer("mg04rej", utm5_port, p4["info"],
                           bytes.fromhex(p4["btih"]), reject_first=2)
            tracker4 = MiniTracker(tr4, os.path.join(env.fixture_root, "tr4.jsonl"),
                                   static=[f"127.0.0.1:{utm5_port}"])
            try:
                assert tracker4.wait_ready()
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr4}/announce"]\n')
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p4["btih"], tr_port=tr4))
                    assert _wait_dialog(app, 120), "reject 后重试应完成（不断连）"
                    rej = sum(1 for e in utm5.log if e[0] == "reject")
                    assert rej >= 2, f"reject 臂应至少回 2 次（实测 {rej}）"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    app.graceful_quit()
            finally:
                utm5.stop()
                tracker4.stop()

            # ⑤ 坏 data 臂：首回零字节 → SHA-1 失配丢弃 → 重拉真数据完成
            tr5 = self._next_port()
            utm6_port = self._next_port()
            p5 = make_magnet_payload(env.fixture_root, "payload5")
            utm6 = UtmPeer("mg04bad", utm6_port, p5["info"],
                           bytes.fromhex(p5["btih"]), corrupt_first=True)
            tracker5 = MiniTracker(tr5, os.path.join(env.fixture_root, "tr5.jsonl"),
                                   static=[f"127.0.0.1:{utm6_port}"])
            try:
                assert tracker5.wait_ready()
                _write_cfg(env, f'trackers = ["http://127.0.0.1:{tr5}/announce"]\n')
                app = EzrApp(env.home, save_dir=None, rows=50)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(p5["btih"], tr_port=tr5))
                    assert any(e[0] == "bad" for e in utm6.log) or \
                        _poll_for(utc_deadline(8), lambda: any(
                            e[0] == "bad" for e in utm6.log)), "坏 data 臂应触发"
                    assert _wait_dialog(app, 120), "丢弃重拉后应完成"
                    assert any(e[0] == "bad" for e in utm6.log), "坏 data 帧记账"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    app.graceful_quit()
            finally:
                utm6.stop()
                tracker5.stop()

    # -- QA-MG-05 -------------------------------------------------------------

    def _case_mg_05(self):
        """QA-MG-05（17-magnet-task-05）元数据进度与无 peers 稳态（≥2 分钟观察）。

        size_only peer（metadata_size=65536，n=4）→ 状态行 连接 peer 1 个 · 元数据
        0/4 分片 + 进度条；peer 撤离 + tracker 停服 → `正在发现并连接 peer…` + 空进度
        条（D123③ v1.2 口径）；≥2 分钟稳态观察（无超时不失败 D134④）+ 30s DHT 重试轮
        对账（mini DHT 查询帧计数 ≥3 轮）；关闭窗口 = 唯一退出通道（关闭后零残留）。
        """
        @self.case("QA-MG-05")
        def go(env: Env):
            tr_port = self._next_port()
            utm_port = self._next_port()
            dht_port = self._next_port()
            big = craft_big_info()
            btih = hashlib.sha1(big).hexdigest()
            utm = UtmPeer("mg05", utm_port, big, bytes.fromhex(btih), size_only=True)
            tracker = MiniTracker(tr_port, os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{utm_port}"])
            dht = MiniDhtNode(dht_port, values=[])
            try:
                assert tracker.wait_ready()
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n"
                    "[bt]\n"
                    "use_dht = true\n"
                    "use_lsd = false\n"
                    f'dht_entries = ["127.0.0.1:{dht_port}"]\n'
                    f'trackers = ["http://127.0.0.1:{tr_port}/announce"]\n'
                )
                app = EzrApp(env.home, save_dir=None)
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    _cmd_magnet(app, magnet_v1(btih, tr_port=tr_port))
                    ok = False
                    deadline = time.time() + 20
                    while time.time() < deadline:
                        app.pump(0.3)
                        t = app.text()
                        if "连接 peer 1 个" in t and "元数据 0/4 分片" in t:
                            ok = True
                            break
                    assert ok, "状态行 连接 peer 1 个 · 元数据 0/4 分片"
                    # peer 撤离 + tracker 停服 → 全源无 peers
                    utm.stop()
                    tracker.stop()
                    assert app.wait_for("正在发现并连接 peer", 30), \
                        "无 peers 稳态文案（D123③）"
                    trow = app.find_row("获取元数据")
                    assert trow is not None, "窗口保持"
                    # ≥2 分钟稳态 + 30s DHT 重试轮
                    t0 = time.time()
                    while time.time() - t0 < 125:
                        app.pump(0.5)
                        t = app.text()
                        assert "获取元数据" in t, "稳态期窗口不得消失（无超时不失败）"
                        assert "已添加任务" not in t, "稳态期不得建任务"
                    rounds = dht.get_peers_count(btih)
                    assert rounds >= 3, \
                        f"30s DHT 重试轮应 ≥3（125s 实测 {rounds}）"
                    # 关闭 = 唯一退出通道
                    app.send("esc")
                    assert app.wait_gone("获取元数据", 5), "关闭窗口"
                    assert not _registry(env.home), "关闭后零残留"
                finally:
                    app.graceful_quit()
            finally:
                utm.stop()
                tracker.stop()
                dht.stop()


def _focused_button(app: EzrApp) -> str:
    """焦点按钮行文本（bt 对话框按钮行高亮判定辅助）。"""
    for row in app.display_rows():
        if "立即下载" in row or "仅添加" in row:
            return row
    return ""


def _poll_for(seconds: float, fn) -> bool:
    deadline = time.time() + seconds
    while time.time() < deadline:
        if fn():
            return True
        time.sleep(0.3)
    return False


def utc_deadline(seconds: float) -> float:
    return time.time() + seconds


if __name__ == "__main__":
    suite = MagnetTaskSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
