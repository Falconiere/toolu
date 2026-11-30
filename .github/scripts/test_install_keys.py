"""install.sh signature checks against real release signatures, served from disk."""

from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
import platform
import shutil
import subprocess
import tempfile
import threading
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
FIXTURES = Path(__file__).with_name("fixtures") / "install"
OS_NAMES = {"Darwin": "darwin", "Linux": "linux"}
ARCHES = {"x86_64": "amd64", "amd64": "amd64", "aarch64": "arm64", "arm64": "arm64"}


def install(tag: str, fixture: str = "") -> subprocess.CompletedProcess[str]:
    """Run install.sh for `tag` against a fixture's signed sums and a stand-in archive."""
    asset = f"toolu-{OS_NAMES[platform.system()]}-{ARCHES[platform.machine()]}.tar.gz"
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory)
        release = base / "Falconiere/toolu/releases/download" / tag
        release.mkdir(parents=True)
        for name in ("SHA256SUMS", "SHA256SUMS.minisig"):
            shutil.copy(FIXTURES / (fixture or tag) / name, release / name)
        (release / asset).write_bytes(b"not the release archive")
        env = {
            key: value
            for key, value in os.environ.items()
            if key not in {"TOOLU_MINISIGN_PUB", "TOOLU_REPO"}
        }
        env["TOOLU_DOWNLOAD_BASE"] = f"file://{base}"
        return subprocess.run(
            ["bash", str(ROOT / "install.sh"), "--version", tag, "--install-dir", str(base / "bin")],
            capture_output=True,
            text=True,
            check=False,
            env=env,
        )


class InstallKeysTest(unittest.TestCase):
    # The stand-in archive cannot match SHA256SUMS, so reaching the checksum
    # check proves the signature was accepted.
    def test_retired_key_still_verifies_v8_4_0(self) -> None:
        result = install("v8.4.0")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("checksum mismatch", result.stderr)

    def test_retired_key_is_refused_for_a_tag_after_v8_4_0(self) -> None:
        # The real v8.4.0 signature served as v8.5.0 must fail on the key, not
        # only on its trusted comment.
        result = install("v8.5.0", fixture="v8.4.0")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("is not signed by the toolu release key", result.stderr)

    def test_signature_from_an_unknown_key_is_refused(self) -> None:
        result = install("v8.4.2")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("is not signed by the toolu release key", result.stderr)


class ExpiredAssetHandler(SimpleHTTPRequestHandler):
    def do_GET(self) -> None:
        if self.path == "/SHA256SUMS":
            self.send_error(618, "jwt: expired")
            return
        super().do_GET()

    def log_message(self, format: str, *args: object) -> None:
        pass


class InstallDownloadTest(unittest.TestCase):
    def test_expired_release_redirect_is_retried_with_a_fresh_url(self) -> None:
        release = FIXTURES / "v8.4.0"
        handler = partial(ExpiredAssetHandler, directory=release)
        with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
            thread = threading.Thread(target=server.serve_forever)
            thread.start()
            try:
                with tempfile.TemporaryDirectory() as directory:
                    output = Path(directory) / "SHA256SUMS"
                    url = f"http://127.0.0.1:{server.server_port}/SHA256SUMS"
                    result = subprocess.run(
                        ["bash", "-c", 'source "$1"; fetch "$2" "$3"',
                         "install-download-test", str(ROOT / "install.sh"), url, str(output)],
                        capture_output=True,
                        text=True,
                        check=False,
                        timeout=15,
                    )
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertEqual(output.read_bytes(), (release / "SHA256SUMS").read_bytes())
            finally:
                server.shutdown()
                thread.join()


if __name__ == "__main__":
    unittest.main()
