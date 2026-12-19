"""Unix IPC client for repository test stands."""

import json
import os
from pathlib import Path
import socket
import tempfile


def send(command, env=os.environ, timeout=2):
    runtime = env.get("XDG_RUNTIME_DIR")
    directory = (Path(runtime) / "tecloid-slint-shell" if runtime is not None else
                 Path(tempfile.gettempdir()) / f"tecloid-slint-shell-{os.getuid()}")
    path = directory / env.get("TECLOID_SOCKET", "tecloid-slint-shell.sock")
    request = {"command": command, "token": env.get("XDG_ACTIVATION_TOKEN")}
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(timeout)
        client.connect(str(path))
        client.sendall((json.dumps(request) + "\n").encode())
        with client.makefile("rb") as reply:
            result = reply.readline(4096)
    if result != b"queued\n":
        raise OSError(result.decode(errors="replace").strip() or "Empty IPC reply")


def ready(env=os.environ):
    try:
        send("ping", env)
        return True
    except OSError:
        return False



if __name__ == "__main__":
    import sys

    send(" ".join(sys.argv[1:]))
