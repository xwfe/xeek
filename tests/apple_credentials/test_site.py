"""合成站点只允许本机回环监听。"""
import importlib.util
import pathlib
import socket
import unittest
from unittest.mock import call, patch

SPEC = importlib.util.spec_from_file_location("k008_site", pathlib.Path(__file__).with_name("site.py"))
site = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(site)


class SiteTest(unittest.TestCase):
    def test_both_listeners_use_ipv4_loopback(self):
        with patch.object(site, "certificate"), patch.object(site, "Server") as server, \
                patch.object(site.ssl, "SSLContext"), patch.object(site.threading, "Thread"):
            site.main()
        self.assertEqual(server.call_args_list, [
            call(("127.0.0.1", 443), site.Handler),
            call(("127.0.0.1", 80), site.Handler),
        ])

    def test_loopback_connection(self):
        self.assertEqual(site.Server.address_family, socket.AF_INET)
        with site.Server(("127.0.0.1", 0), site.Handler) as server:
            with socket.create_connection(server.server_address, timeout=2):
                self.assertEqual(server.server_address[0], "127.0.0.1")


if __name__ == "__main__":
    unittest.main()
