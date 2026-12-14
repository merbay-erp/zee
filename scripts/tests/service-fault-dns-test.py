"""K-479: cancel a real Zee child blocked on a private UDP or TCP DNS query."""
from contextlib import ExitStack
from pathlib import Path
import runpy
import signal
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

DB = runpy.run_path(str(Path(__file__).resolve().parents[1] / "db-hazirlik.py"))
QUESTION = b"\x05ornek\x04test\x00\x00\x0f\x00\x01"  # ornek.test IN MX
PROJECT = """proje "dnsbekleme" olsun
sürüm "0.1.0" olsun
giriş "ana.dil" olsun
yetkinlikler "dns" listesi olsun
dns_çözücü "127.0.0.1:{port}" olsun
dns_dnssec "bilgi" olsun
"""
PROGRAM = """sonuç "ornek.test" için MX kayıtlarını sorgulamayı dene olsun
sonuç başarılıysa
    "yanıt" yaz
değilse
    "hata" yaz
"""


class Cancellation(unittest.TestCase):
    def test_udp_wait(self):
        self.check_wait(tcp=False)

    def test_tcp_wait_after_truncation(self):
        self.check_wait(tcp=True)

    def check_wait(self, tcp):
        with ExitStack() as stack:
            root = Path(stack.enter_context(tempfile.TemporaryDirectory())).resolve()
            # Pick a port private to this fixture on both transports before launching.
            for _ in range(16):
                listener = stack.enter_context(socket.socket())
                listener.bind(("127.0.0.1", 0))
                udp = stack.enter_context(socket.socket(type=socket.SOCK_DGRAM))
                try:
                    udp.bind(listener.getsockname())
                    break
                except OSError:
                    listener.close()
                    udp.close()
            else:
                self.fail("no shared UDP/TCP loopback port")
            listener.listen(1)
            listener.setblocking(False)
            udp.setblocking(False)
            port = udp.getsockname()[1]
            (root / "proje.dil").write_text(PROJECT.format(port=port), encoding="utf-8")
            (root / "ana.dil").write_text(PROGRAM, encoding="utf-8")
            spawned = []
            original = subprocess.Popen

            def record(*args, **kwargs):
                child = original(*args, **kwargs)
                spawned.append(child)
                return child

            query = stream = None
            frame = bytearray()
            stopped = False

            def stop(signum, context):
                nonlocal stopped
                stopped = True

            def cancelled():
                nonlocal query, stream
                if stopped:
                    return True
                try:
                    if query is None:
                        query, peer = udp.recvfrom(2048)
                        self.assertEqual(peer[0], "127.0.0.1")
                        self.assertEqual(query[4:6], b"\x00\x01")
                        self.assertEqual(query[12:12 + len(QUESTION)], QUESTION)
                        if tcp:
                            # TC=1 with matching ID and question triggers the native TCP retry.
                            udp.sendto(query[:2] + b"\x83\x80\x00\x01" + bytes(6) + QUESTION, peer)
                    if tcp:
                        if stream is None:
                            conn, _ = listener.accept()
                            stream = stack.enter_context(conn)
                            stream.setblocking(False)
                        block = stream.recv(2048)
                        self.assertTrue(block, "child closed TCP before sending its request")
                        frame.extend(block)
                        if len(frame) < len(query) + 2:
                            return False
                        self.assertEqual(frame, len(query).to_bytes(2, "big") + query)
                except BlockingIOError:
                    return False
                self.assertEqual(len(spawned), 1)
                self.assertIsNone(spawned[0].poll())
                # Signal this test owner only after observing the full DNS query.
                signal.raise_signal(signal.SIGTERM)
                return stopped

            stack.callback(signal.signal, signal.SIGTERM, signal.signal(signal.SIGTERM, stop))
            with patch.object(subprocess, "Popen", record):
                with self.assertRaises(DB["Reject"]) as error:
                    DB["child"](BINARY, ["çalıştır", str(root)], root, time.monotonic() + 8, cancelled)
            self.assertEqual(error.exception.code, "cancelled")
            self.assertTrue(stopped)
            self.assertIsNotNone(query)
            if tcp:
                self.assertEqual(frame, len(query).to_bytes(2, "big") + query)
            self.assertEqual(len(spawned), 1)
            process = spawned[0]
            self.assertEqual(process.returncode, -signal.SIGKILL)
            self.assertTrue(process.stdout.closed and process.stderr.closed)


if __name__ == "__main__":
    BINARY = Path(sys.argv.pop(1)).resolve(strict=True)
    unittest.main()
