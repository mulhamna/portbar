"""Check local listener attribution and runtime integration without starting a VM."""
import json
import os
import socket
import subprocess
import tempfile
from pathlib import Path

cli = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug" / ("portbar-cli.exe" if os.name == "nt" else "portbar-cli")


def scan(env):
    output = subprocess.check_output([cli, "--all", "--json"], timeout=30, env=env)
    return json.loads(output)


with socket.create_server(("127.0.0.1", 0)) as server:
    port = server.getsockname()[1]
    assert any(
        row["port"] == port and row["pid"] == os.getpid() and not row["exposed"]
        for row in scan(os.environ)
    ), "Missing loopback listener or incorrect process attribution"

# The fake Unix runtime clients below use /bin/sh. Windows tests cover pipe
# selection and mapping in the core crate.
if os.name == "nt":
    raise SystemExit(0)

with tempfile.TemporaryDirectory() as tmp:
    env = dict(os.environ, PATH=tmp + os.pathsep + os.environ["PATH"])
    for key in ["DOCKER_CONTEXT", "DOCKER_HOST", "CONTAINER_HOST", "CONTAINER_CONNECTION"]:
        env.pop(key, None)
    for runtime, script in {
        "docker": r"""
case "$1 $2" in
  "context inspect") echo unix:///example/docker.sock ;;
  "--host unix:///example/docker.sock") printf 'fixture\tedge\tnginx:alpine\t0.0.0.0:18080->80/tcp\n' ;;
  *) exit 1 ;;
esac
""",
        "podman": r"""
case "$1 $2" in
  "system connection") printf 'vm\tssh://user@127.0.0.1:1234/run/podman.sock\ttrue\n' ;;
  "--connection vm"|"--remote=false ps") printf 'fixture\tcache\tredis:7\t127.0.0.1:16379->6379/tcp\n' ;;
  *) exit 1 ;;
esac
""",
    }.items():
        tool = Path(tmp) / runtime
        tool.write_text("#!/bin/sh\n" + script)
        tool.chmod(0o700)

    mappings = {r["container"]["runtime"]: r for r in scan(env) if r["container"]}
    assert mappings["Docker"]["port"] == 18080 and mappings["Docker"]["exposed"]
    assert mappings["Podman"]["container"]["port"] == 6379 and not mappings["Podman"]["exposed"]
    assert all(not r["can_stop"] and r["pid"] is None for r in mappings.values())
