"""Check Git blobs for Google credentials without logging matched values or filenames."""
import argparse
import re
import subprocess
import sys

PATTERNS = {
    "Google OAuth client": rb"[0-9]{6,}(?:-[A-Za-z0-9_-]+)?\.apps\.googleusercontent\.com",
    "Google OAuth secret": rb"GOCSPX-[A-Za-z0-9_-]{12,}",
    "Google API key": rb"AIza[A-Za-z0-9_-]{35}",
    "Google token": rb"(?:ya29\.|1//)[A-Za-z0-9_.-]{20,}",
    "OAuth credential": rb"""(?i)["']?(?:client_secret|refresh_token|access_token|MAILLE_(?:BUILTIN_)?GOOGLE_CLIENT_SECRET)["']?\s*[:=]\s*["']?[A-Za-z0-9._/-]{20,}""",
    "Google service account": rb'"type"\s*:\s*"service_account"',
}
RULES = {k: re.compile(v) for k, v in PATTERNS.items()}


def git(*args):
    return subprocess.check_output(["git", *args])


def staged_blobs():
    changes = git("diff", "--cached", "--raw", "--no-abbrev", "--no-renames",
                  "--diff-filter=ACMT", "-z").split(b"\0")
    for record in changes[:-1:2]:
        _, mode, _, oid, _ = record.split()
        if mode != b"160000":
            yield oid


def outgoing_blobs(lines):
    """Inspect intermediate commits too, even if the final tree is clean."""
    for update in lines:
        _, local, _, remote = update.split()
        if not local.strip(b"0"):
            continue  # ref deletion
        revisions = [local.decode("ascii")]
        if remote.strip(b"0"):
            # A new branch or an unknown remote base needs a full scan.
            base = remote.decode("ascii")
            if subprocess.run(["git", "cat-file", "-e", base],
                              stderr=subprocess.DEVNULL).returncode == 0:
                revisions.append("^" + base)
        objects = git("rev-list", "--objects", "--no-object-names", *revisions)
        rows = subprocess.check_output(
            ["git", "cat-file", "--batch-check=%(objectname) %(objecttype)"],
            input=objects)
        for row in rows.splitlines():
            oid, kind = row.split()
            if kind == b"missing":
                raise RuntimeError("Missing Git object")
            if kind in (b"blob", b"commit", b"tag"):
                yield oid


def check(blobs):
    failures = 0
    with subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as batch:
        for oid in sorted(set(blobs)):
            batch.stdin.write(oid + b"\n")
            batch.stdin.flush()
            name, kind, length = batch.stdout.readline().split()
            if name != oid or kind not in (b"blob", b"commit", b"tag"):
                raise RuntimeError("Unexpected Git object")
            data = batch.stdout.read(int(length))
            if len(data) != int(length) or batch.stdout.read(1) != b"\n":
                raise RuntimeError("Incomplete Git object")
            if b"\0" in data:
                data = data.replace(b"\0", b"")  # UTF-16 exports from Windows
            for label, pattern in RULES.items():
                if pattern.search(data):
                    print("BLOCKED:", label, "blob", oid[:12].decode(), file=sys.stderr)
                    failures += 1
        batch.stdin.close()
        if batch.wait():
            raise RuntimeError("Git read failed")
    return failures


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--tree", help="Check a commit instead of the staged changes")
    modes.add_argument("--pre-push", action="store_true", help="Read Git pre-push updates")
    args = parser.parse_args()
    if args.tree:
        rows = git("ls-tree", "-r", "-z", "--full-tree", "--end-of-options", args.tree)
        blobs = (row.split(b" ", 2)[2].split(b"\t", 1)[0]
                 for row in rows.split(b"\0") if b" blob " in row[:14])
    elif args.pre_push:
        blobs = outgoing_blobs(sys.stdin.buffer)
    else:
        blobs = staged_blobs()
    if check(blobs):
        print("Remove credentials from staged files or outgoing history.", file=sys.stderr)
        sys.exit(1)
