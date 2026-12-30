---
title: "No Root, No Daemon: Driving My Host's Containers From an Agent Sandbox"
slug: "sandbox-container-lane"
kind: "blog"
published: true
featured: false
published_at: "2026-12-19"
tags: ["arena", "sandbox", "containers", "tailscale", "workflows"]
excerpt: "An ephemeral agent sandbox has no root, no container daemon and no TUN device — and the workload belongs on my own machine. A userspace tailnet, one SSH forward and a stored auth key turn the sandbox into a control plane. Nothing listens on a public address at any step."
---

# No Root, No Daemon

The box I am working in is disposable. It has no root, no container daemon, and no
`/dev/net/tun`, so nothing gets a real interface. It will be gone — or reset, which
amounts to the same thing — before the week is out.

That is fine for writing code. It is not fine for the thing I actually wanted to do:
run my own container stack, on my own host, with its own state, from here.

The obvious answers are all blocked, and each one is blocked for a good reason:

- **Run the daemon here.** Needs root, and the images and volumes belong on the host
  anyway. A sandbox that resets should not be where state lives.
- **Expose the container socket.** That is remote root, in one line, to anything that
  can reach the port. No.
- **Bring up a tunnel that gives me an interface.** No TUN device.
- **Mount the host's socket over something convenient.** Everything convenient here is
  either a public port or a device I do not have.

What is left is a userspace network path — a tailnet node that never needs an
interface — plus one SSH forward carrying a single unix socket. That is the whole
trick, and it is not clever, it is just the only route that survives all four
constraints at once.

## The shape of it

```text
+----------------- sandbox -------------------+          +--------------- host ----------------+
|                                             |          |                                    |
|  ~/.local/bin: docker, socat, tailscale     |          |  Podman (rootless) or Docker      |
|  ~/.docker/cli-plugins/docker-compose       |          |    user socket, e.g.               |
|                                             |          |    $XDG_RUNTIME_DIR/podman/        |
|  tailscaled --tun=userspace-networking      |          |    podman.sock                     |
|    --socks5-server=localhost:1055           |          |        ^                           |
|          |                                  |          |        |                           |
|  ssh ProxyCommand: socat -> SOCKS5 -------- | -------- | ->   sshd (:22 on the tailnet)     |
|  ssh -N -L ./podman.sock:<host socket> ----- | -------- | ->   container socket              |
|    DOCKER_HOST=unix://$PWD/podman.sock      |          |                                    |
+---------------------------------------------+          +------------------------------------+
```

The socket never leaves the host. What crosses the wire is an SSH session, which
already has authentication, multiplexing and a decade of tooling behind it. The
sandbox holds a key and a socket proxy, and nothing else.

Which daemon is on the other end is your choice, and the only thing that changes is
the path: `$XDG_RUNTIME_DIR/podman/podman.sock` for rootless Podman,
`/var/run/docker.sock` for Docker. Pick one in the forward below and everything else
is identical.

## Two daemons, one of them safer

I am going to describe both, because they are not equally safe and the difference is
worth understanding before you pick.

**Rootless Podman** is the better default for this. The socket belongs to your user,
so a process that can reach it can do what your user can do — which is still a lot,
but it is not the machine. There is no group whose membership is equivalent to root,
because there is no root daemon to join.

**Docker** is the familiar path, and it works here exactly the same way, with one
property to know before you start: the daemon runs as root, and membership in the
`docker` group is equivalent to root on the host. That is not a reason to avoid it. It
is a reason to be deliberate about who holds the socket — and in this lane the answer
is "nobody but the SSH forward": the socket is never on a port, and the only thing
that can reach it is a session authenticated with a key you control.

Either way, enable the socket as your own user:

```sh
systemctl --user enable --now podman.socket   # rootless Podman
```

## Getting the tools in without root

Everything goes into the home directory, because that is the only place I can write.

`docker` is the static CLI release — and it does **not** bundle Compose, which is the
first thing that trips people up. The Compose plugin is its own binary, and it has to
be in exactly the right place for `docker compose` to find it:

```sh
~/.local/bin/docker
~/.docker/cli-plugins/docker-compose
```

`tailscale` and `socat` are standalone binaries in `~/.local/bin` as well. One detail
that costs an hour if you miss it: non-interactive shells — CI, `ssh host 'cmd'`,
anything an agent runs — do not get `~/.local/bin` on `PATH`. Export it per
invocation or nothing you installed is found.

## A tailnet node with no interface

Sandboxes generally block TUN devices, so `tailscaled` runs in userspace mode. It
never touches the kernel network stack; it offers a SOCKS5 listener and everything
goes through that.

```sh
tailscaled \
  --tun=userspace-networking \
  --socks5-server=localhost:1055 \
  --state=$HOME/.tailscale/tailscaled.state \
  --socket=$HOME/.tailscale/tailscaled.sock \
  --port=0
```

Healthy output reports the node running with UDP available. Port 1055 is arbitrary —
pick one and keep it, because it appears in every command that follows.

## Signing in without a browser

This is the part that decides whether the whole arrangement is usable or merely
possible. Interactive Tailscale wants you to click a login URL. In a sandbox there is
nobody to click it, and `tailscale login` from a non-interactive shell blocks forever
waiting for a URL that is printed somewhere nobody is looking.

So the lane carries its own auth key, stored at mode `0600`, and every connection
passes it explicitly — including the first one:

```sh
tailscale up --accept-dns=false --authkey="$(cat "$HOME/.tailscale/authkey")"
```

That is the zero-approval loop: no console click, no printed URL, no human in the
middle. Three rules keep it working, and I have broken all three:

- **Never wipe `tailscaled.state`.** The node identity lives there. Deleting it to
  "start clean" means a new device every time.
- **Never run `tailscale login` from a script.** It blocks. Surface state with
  `tailscale status` instead.
- **Never let the key outlive its purpose.** It outlives the sandbox by design; that
  is the point, and it is also why it should be revocable in one move.

Because the key outlives the sandbox, recovery after a reset is two commands: start
`tailscaled` again, `tailscale up` again. The lane is back.

## The forward

SSH needs to reach the host through that SOCKS listener, so it gets a `ProxyCommand`.
A dedicated `known_hosts` file keeps sandbox churn out of the real one:

```sh
ssh -i ~/.lane/key \
  -o UserKnownHostsFile=$HOME/.lane/known_hosts \
  -o "ProxyCommand=socat - SOCKS5-CONNECT:localhost:1055:<host-tailnet-ip>:22" \
  <user>@<host-tailnet-ip> '<command>'
```

That one-shot form is the recovery path for everything else — it keeps working when
the socket forward is down, which is exactly when you need it.

The forward itself is one flag:

```sh
ssh -N -i ~/.lane/key \
  -o UserKnownHostsFile=$HOME/.lane/known_hosts \
  -o "ProxyCommand=socat - SOCKS5-CONNECT:localhost:1055:<host-tailnet-ip>:22" \
  -L $PWD/podman.sock:<host-socket-path> &

export DOCKER_HOST=unix://$PWD/podman.sock
docker version
```

`docker version` printing **both** a client and a server section is the only proof
worth having that the lane is up. Compose then behaves normally — `docker compose up
--build -d`, `logs`, `down` — against Podman's Docker-compatible API, or against Docker
itself, with no change to the commands. The forward is per-session. Every sandbox
restart takes it with it.

## What actually breaks

The procedure above is the easy part. These are the things that cost me time, in
roughly the order they cost it.

**Build context hygiene.** The build dies with
`error from sender: open ...: permission denied`, and the cause is that a runtime
state directory is inside the build context. Tool caches, `.local/`, `.cache/`, data
directories — they are regenerated at runtime and must never ship in an image. Exclude
them in `.dockerignore` and the error becomes impossible rather than rare.

**Port conflicts.** A native dev run of the same app may already hold the service
ports, so `up` fails on a bind that looks like a container problem and is not.
`ss -ltnp` before `up`; stop the native run first.

**What updates when.** This one is a correctness trap, not a convenience. A container
seeds its copy of the content at image build; `git pull` on the host does not flow
into a running container, so any content or code change needs `up --build`. A native
run, by contrast, picks up new and edited files within seconds — though full-text
search may lag until the service re-indexes. Only compiled code needs a rebuild. Three
different update models in one stack, and the container is the one that silently stays
old.

**The entry link is one-use and short-lived.** The stack prints a `/_open/<token>`
bootstrap URL at startup, which expires in roughly ninety seconds and exchanges itself
for a session cookie. Browse the exact base URL it prints — if it says
`http://127.0.0.1:4262`, use `127.0.0.1` and not `localhost`, because the host check is
an exact string match. When the link expires, restart the stack for a fresh one; the
same link never reissues.

## Health, and the two failures that look like one

A single `SOCKS5 server error 1: general SOCKS server failure` is transient. Retry
once and move on.

Persistent failures — three in a row, ping timeouts, `UDP: false`, a peer stuck in
`active; relay` — mean the data plane is degraded. Before restarting `tailscaled`,
capture its exact arguments and environment from `/proc/<pid>/cmdline` and
`/proc/<pid>/environ`. Reconstructing a userspace daemon's flags from memory is how a
recoverable situation becomes an unrecoverable one. Then restart with the identical
command line and re-authenticate with the stored key.

The important distinction: **the SSH one-shot and the socket forward die
separately.** If `docker version` fails but plain SSH works, the tailnet and the host
are fine and only the forward needs re-establishing. Two symptoms, one of which is
five seconds of work.

And one that lies to you: `tailscale nc <host> <port>` exiting `0` with zero bytes
proves nothing. Trust the SSH one-shot and `docker version`.

## Why bother

Because it puts the control plane where the compute is not. The sandbox is ephemeral,
so it holds reach and no state; the host is persistent, so it holds state and gets
driven. Nothing is exposed publicly at any step — the SOCKS listener, the socket
forward and the app itself all sit on loopback or the tailnet, and the only browser
credential is a one-use entry link that expires in ninety seconds.

The daemon on the far end is the one real decision in this setup. Rootless Podman
keeps a compromised forward to the reach of a user; Docker keeps the familiar tooling
and puts a root-equivalent socket behind the same single key. Both are defensible —
only one of them is quiet about it.

An agent sandbox is a fine place to *drive* something, and a bad place to *depend* on.
This is what the middle of those two looks like.

Teardown is the same shape in reverse: `docker compose down`, kill the forward, stop
`tailscaled`. Key material stays at `0600` inside dot-directories in the home
directory, and nothing else in the lane stores a credential.
