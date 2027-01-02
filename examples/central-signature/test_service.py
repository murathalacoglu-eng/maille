import io
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from service import application, asset_key


class Endpoint(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        env = patch.dict(os.environ, MAILLE_SIGNATURE_DIR=folder.name)
        env.start()
        self.addCleanup(env.stop)

    def post(self, address, **changes):
        body = json.dumps({"email": address}).encode()
        env = {"PATH_INFO": "/signature", "REQUEST_METHOD": "POST",
               "CONTENT_TYPE": "application/json", "CONTENT_LENGTH": str(len(body)),
               "wsgi.input": io.BytesIO(body)}
        env.update(changes)
        result = []
        data, = application(env, lambda status, headers: result.extend([int(status[:3]), dict(headers)]))
        return result[0], result[1].get("Content-Type"), data

    def test_accounts_and_replacement(self):
        for email, extension, mime, magic in [
                ("test@example.org", ".png", "image/png", b"\x89PNG\r\n\x1a\n"),
                ("two@example.org", ".jpg", "image/jpeg", b"\xff\xd8\xff")]:
            path = self.root / (asset_key(email) + extension)
            for version in (b"1", b"2"):
                path.write_bytes(magic + version)
                self.assertEqual(self.post(email.upper()), (200, mime, magic + version))
            path.write_bytes(b"unexpected")
            self.assertEqual(self.post(email)[0], 422)

    def test_rejections(self):
        self.assertEqual(self.post("unknown@example.org")[0], 404)
        self.assertEqual(self.post("invalid")[0], 400)
        self.assertEqual(self.post("a@example.org", REQUEST_METHOD="GET")[0], 405)
        self.assertEqual(self.post("a@example.org", CONTENT_LENGTH="65536")[0], 413)
        self.assertEqual(self.post("a@example.org", CONTENT_TYPE="text/html")[0], 415)


if __name__ == "__main__":
    unittest.main()
