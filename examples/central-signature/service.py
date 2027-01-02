"""Maille's example signature service. Use a private HTTPS gateway in front.
Run only on loopback. Never log request bodies or serve the image directory.
"""
import hashlib
import json
import os
from pathlib import Path
from wsgiref.simple_server import make_server

MAX_BYTES = 10 * 1024 * 1024


def asset_key(email):
    if not isinstance(email, str) or email.count("@") != 1 or len(email) > 320:
        raise ValueError
    if not all(email.split("@")) or any(c.isspace() or c in "/\\" for c in email):
        raise ValueError
    return hashlib.sha256(email.lower().encode("utf-8")).hexdigest()


def application(env, start):
    def reply(status, data=b"", kind="text/plain"):
        start(status, [("Content-Type", kind), ("Content-Length", str(len(data))),
                       ("Cache-Control", "no-store"), ("X-Content-Type-Options", "nosniff")])
        return [data]

    if env.get("PATH_INFO") != "/signature" or env.get("QUERY_STRING"):
        return reply("404 Not Found")
    if env.get("REQUEST_METHOD") != "POST":
        return reply("405 Method Not Allowed")
    if env.get("CONTENT_TYPE", "").partition(";")[0].strip() != "application/json":
        return reply("415 Unsupported Media Type")
    try:
        size = int(env.get("CONTENT_LENGTH", ""))
        if not 1 <= size <= 2048:
            return reply("413 Payload Too Large")
        obj = json.loads(env["wsgi.input"].read(size).decode("utf-8"))
        if not isinstance(obj, dict) or set(obj) != {"email"}:
            raise ValueError
        key = asset_key(obj["email"])
    except (TypeError, ValueError, RecursionError):
        return reply("400 Bad Request")
    root = Path(os.environ["MAILLE_SIGNATURE_DIR"]).resolve(strict=True)
    for extension, mime, magic in [(".png", "image/png", b"\x89PNG\r\n\x1a\n"),
                                   (".jpg", "image/jpeg", b"\xff\xd8\xff"),
                                   (".jpeg", "image/jpeg", b"\xff\xd8\xff")]:
        path = root / (key + extension)
        if path.is_symlink() or not path.is_file() or path.resolve().parent != root:
            continue
        try:
            with path.open("rb") as f:
                data = f.read(MAX_BYTES + 1)
        except OSError:
            return reply("503 Service Unavailable")
        if len(data) > MAX_BYTES or not data.startswith(magic):
            return reply("422 Unprocessable Content")
        return reply("200 OK", data, mime)
    return reply("404 Not Found")


if __name__ == "__main__":
    if not os.environ.get("MAILLE_SIGNATURE_DIR"):
        raise SystemExit("Set MAILLE_SIGNATURE_DIR to the private image directory.")
    with make_server("127.0.0.1", 8089, application) as server:
        server.serve_forever()
