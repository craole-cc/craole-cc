---
title: "Running My Home Containers from a Sandbox with No Root"
slug: "drive-host-containers-from-agent-sandbox"
kind: "blog"
published: true
featured: false
published_at: "2026-12-19"
tags: ["arena", "sandbox", "containers", "docker", "podman", "tailscale", "workflows"]
excerpt: "An AI agent sandbox gives you no root, no container daemon and no virtual network card. With Tailscale in userspace mode and one SSH forward, ordinary docker commands in the sandbox run on the machine at home — and nothing is exposed to the public."
---

# Running My Home Containers from a Sandbox with No Root

*How I borrowed my home machine's container engine from a temporary computer that wouldn't let me install one.*

**TL;DR**

- I wanted to build and run my container stack from an AI agent sandbox, while the data stayed on my own machine.
- The sandbox gave me no root access, no Docker daemon, and no virtual network device.
- Tailscale in userspace mode gets me onto my private network, and SSH carries one socket across it.
- After that, ordinary `docker` commands in the sandbox run on my machine at home.

## Where I Tested This

I built and tested this in an [arena.ai](https://arena.ai) agent sandbox in December 2026.
Re-verified on 30 December 2026 in a fresh arena.ai sandbox with Tailscale 1.106.6, Docker CLI
29.10.2 and host Podman 6.2.1 on NixOS — which needed the `TS_ASSUME_NETWORK_UP_FOR_TEST=1`
workaround from step 4 before it would sign in at all.

I have **not** tested it in OpenAI Codex Cloud, Pi agent, or other sandboxes. If you try it, please tell me.

> **Will this work elsewhere?** It might, if your sandbox allows all of these:
>
> - running programs you downloaded yourself, without root
> - background processes
> - outbound network connections that Tailscale can use
> - a `$HOME` folder that persists between sessions
>
> If any of these is blocked, expect it to fail.

## Other Sandboxes to Try

These are candidates, not confirmed successes. I haven't tested this setup on any of them.

| Tool | What to check first |
|---|---|
| OpenAI Codex Cloud | Internet access settings, and whether background processes survive |
| Claude Code on the web | [Its docs](https://code.claude.com/docs/en/cloud-environments) list Docker as built in, so you only need this to reach your own host. Check the network access level |
| Pi agent | Where it runs, since that decides which limits apply |

## The Problem in Plain English

A **container** is a packaged app together with the things it needs to run. A **sandbox** is an isolated, temporary computer for running code. Think of it as a rented workbench: handy today, wiped later. Your **host** is your own computer: the garage where your tools and boxes stay.

Containers are usually managed by a **daemon**, a program that runs quietly in the background. You talk to it through a **socket**, which works like a private phone line between programs. **Root** is the all-powerful administrator account.

I wanted to stand at the workbench and use the tools in my garage. The obvious ideas all hit a wall:

| Idea | Why it fails | Why the block is good |
|---|---|---|
| Run a daemon in the sandbox | It needs root, which the sandbox doesn't give | Your data shouldn't live somewhere disposable |
| Expose the host's socket on a network port | It would hand control of the host to anyone who reached the port | This is one to block yourself. Never do it |
| Use an ordinary VPN | There's no **TUN** device (`/dev/net/tun`), the virtual network card VPNs usually need | The sandbox limits what code can do to networking |
| Share the socket as a file | The two machines don't share a disk | The sandbox stays separate from your computer |

## How It Works

1. Your host runs Podman or Docker, which listens on a **Unix socket**: a phone line that only works inside one machine.
2. The sandbox joins your **tailnet**, your private Tailscale network. It does so in **userspace** mode, as an ordinary program with no special network card.
3. Tailscale opens a local **SOCKS5** proxy, a doorway that passes connections along.
4. SSH goes through that doorway and reaches your host.
5. SSH **forwards** the socket, like a secure extension cord for the phone line. The sandbox gets a local end; the daemon stays at home.

## The Connection at a Glance

![Sandbox to host: Docker CLI, local socket, SSH with socat, Tailscale SOCKS5 proxy, then across the tailnet to sshd, the container socket, and the container engine holding your data](/media/posts/drive-host-containers-from-agent-sandbox/connection-diagram.svg)

## Pick Your Daemon

| | Rootless Podman (my default) | Rootful Docker |
|---|---|---|
| Daemon or service runs as | your user | root |
| Socket path | `/run/user/<uid>/podman/podman.sock` | `/var/run/docker.sock` |
| Control of the socket gives | the power of your user | root-equivalent power |
| Docker commands | work through a compatible API | native |

`<uid>` is your numeric user ID; run `id -u` on the host to see it.

**The takeaway:** a Podman socket gives away your user account. A Docker socket gives away the whole machine. I'd start with Podman.

**Be clear about the SSH key too.** It doesn't only open the container socket: as set up here, it gives a full shell as your user. Anything in the sandbox that can read the key, including the agent, can do what you can do on the host. Only do this with a sandbox and an agent you're prepared to trust that far.

## What You'll Need

**Host**

- Linux with `systemd` and an SSH server (`sshd`) running
- [Rootless Podman](https://docs.podman.io/en/latest/markdown/podman-system-service.1.html) or Docker
- Tailscale, installed and connected

**Sandbox**

- The four conditions from the box above

**Accounts and keys**

- A Tailscale account and an [auth key](https://tailscale.com/kb/1085/auth-keys/) (a password-like token that signs a device in without a browser)
- An SSH key pair made just for this connection

## Step by Step

In the commands, replace anything inside `<angle brackets>`, including the brackets.

A few paths you'll see: `~` and `$HOME` both mean your home folder. `~/.local/bin` is a common place for your own programs. `~/.tailscale` holds Tailscale's files. `~/.lane` holds the SSH files for this setup ("lane" is just a nickname for the connection).

### 1. Turn on the Socket (on the Host)

For Podman:

```bash
systemctl --user enable --now podman.socket
ls -l "$XDG_RUNTIME_DIR/podman/podman.sock"
```

- `--user` manages a service for your account, without root.
- `enable` starts it in future sessions; `--now` also starts it immediately.
- `$XDG_RUNTIME_DIR` is your user's folder for temporary runtime files.

**Success:** `ls` shows the socket. If you want it to stay available while you're logged out, look up `loginctl enable-linger`.

For Docker, make sure the Docker service is running. Its socket is `/var/run/docker.sock`, and your user needs permission to use it (usually the `docker` group, which is root-equivalent).

### 2. Install the Tools (in the Sandbox)

These examples are for x86_64 Linux. Pick current version numbers from the [Docker static downloads](https://download.docker.com/linux/static/stable/x86_64/) and [Tailscale static downloads](https://pkgs.tailscale.com/stable/#static). The [static binary guide](https://docs.docker.com/engine/install/binaries/) has more detail.

```bash
mkdir -p ~/.local/bin ~/.docker/cli-plugins ~/.tailscale ~/.lane
chmod 700 ~/.tailscale ~/.lane
cd /tmp

curl -fLO https://download.docker.com/linux/static/stable/x86_64/docker-<version>.tgz
tar -xzf docker-<version>.tgz
cp docker/docker ~/.local/bin/

curl -fLO https://pkgs.tailscale.com/stable/tailscale_<version>_amd64.tgz
tar -xzf tailscale_<version>_amd64.tgz
cp tailscale_<version>_amd64/tailscale tailscale_<version>_amd64/tailscaled ~/.local/bin/

curl -fL -o ~/.docker/cli-plugins/docker-compose \
  https://github.com/docker/compose/releases/latest/download/docker-compose-linux-x86_64

chmod +x ~/.local/bin/* ~/.docker/cli-plugins/*
```

- `mkdir -p` creates folders, including any missing parents.
- `chmod 700` keeps a folder private; `chmod +x` lets a file run as a program.
- `curl -f` fails on a server error, `-L` follows redirects, `-O` keeps the remote filename, and `-o` chooses one.
- `tar -xzf` unpacks a compressed archive.

A **Compose plugin** adds the `docker compose` command, which runs several containers together. The static Docker download doesn't include it.

Recent Compose versions also need the **Buildx** plugin to build images. Download the Linux binary from [Buildx releases](https://github.com/docker/buildx/releases), save it as `~/.docker/cli-plugins/docker-buildx`, and run `chmod +x` on it.

You also need [socat](http://www.dest-unreach.org/socat/), a small tool that connects one data stream to another. Check for it with `command -v socat`. The project publishes source code, so if your sandbox lacks it, you'll need to build it or obtain a trusted binary.

```bash
~/.local/bin/docker --version
~/.docker/cli-plugins/docker-compose version
~/.local/bin/tailscale version
```

**Success:** this prints three version numbers.

### 3. Set Your PATH

`PATH` is the list of folders your shell searches for programs. A **non-interactive shell** (one running a script, with nobody typing) may skip your usual settings. Put this at the start of each session or script:

```bash
export PATH="$HOME/.local/bin:$PATH"
command -v docker tailscale tailscaled socat
```

- `export` shares the setting with programs started from this shell.
- `command -v` shows which program will run.

**Success:** you see a path for each of the four tools.

### 4. Start Tailscale

`tailscaled` is Tailscale's daemon.

```bash
tailscaled \
  --tun=userspace-networking \
  --socks5-server=localhost:1055 \
  --state=$HOME/.tailscale/tailscaled.state \
  --socket=$HOME/.tailscale/tailscaled.sock \
  --port=0 > "$HOME/.tailscale/tailscaled.log" 2>&1 &
```

- `--tun=userspace-networking` runs without a TUN device.
- `--socks5-server=localhost:1055` opens the doorway, reachable only from the sandbox. The number is arbitrary, but use the same one everywhere.
- `--state` is where this device's identity is saved. **Don't delete it to "start clean"**, or you'll create a new device.
- `--socket` is how the `tailscale` command talks to this daemon.
- `--port=0` picks any free UDP port.
- `> ... 2>&1` saves messages to a log, and `&` runs it in the background.

**Some sandboxes have no interface that `tailscaled` will accept as "up."** A link-local
address — the one a machine gives itself before a real address arrives — is enough for
outbound traffic to work, but `tailscaled` reads it as "no network" and quietly pauses
sign-in. `tailscale up` then waits forever at `NeedsLogin` without printing an error. If that
happens, start the daemon again with an environment variable (a setting a program reads when
it starts) that tells it to assume the network is up:

```bash
TS_ASSUME_NETWORK_UP_FOR_TEST=1 tailscaled \
  --tun=userspace-networking \
  --socks5-server=localhost:1055 \
  --state=$HOME/.tailscale/tailscaled.state \
  --socket=$HOME/.tailscale/tailscaled.sock \
  --port=0 > "$HOME/.tailscale/tailscaled.log" 2>&1 &
```

The `_FOR_TEST` suffix is part of the name. `TS_ASSUME_NETWORK_UP` on its own does nothing.

**Success:** the process stays running and the log shows no fatal error. You'll check the connection next.

### 5. Sign In Without a Browser

```bash
read -rs TS_KEY
(umask 077; printf '%s' "$TS_KEY" > "$HOME/.tailscale/authkey")
unset TS_KEY
chmod 0600 "$HOME/.tailscale/authkey"
```

Run the first line, paste your key, and press Enter. This keeps the key out of your shell history.

- `read -rs` reads text exactly (`-r`) without showing it (`-s`).
- `umask 077` makes new files private; `unset` forgets the variable.
- `0600` means only your user (and root) can read or change the file.

```bash
tailscale --socket=$HOME/.tailscale/tailscaled.sock up \
  --accept-dns=false \
  --authkey="$(cat "$HOME/.tailscale/authkey")"

tailscale --socket=$HOME/.tailscale/tailscaled.sock status
```

- `--socket` points at the daemon you started. Without it, the command looks in the default location.
- `--accept-dns=false` leaves the sandbox's name lookup settings alone.
- `--authkey` signs in with your key.

**Success:** `status` lists your host and its Tailscale address, such as `100.x.y.z`.

In scripts, use `tailscale up` with the key, not `tailscale login`, which can sit waiting for someone to open a link.

Auth keys expire after 90 days at most. To sign in again after that, or after losing the state file, you may need a new one. Signing in repeatedly with the same key requires a **reusable** key, so guard it carefully.

### 6. Test SSH

First make the key pair:

```bash
ssh-keygen -t ed25519 -f ~/.lane/key -N ""
cat ~/.lane/key.pub
```

- `-t ed25519` chooses the key type, `-f` the filename, and `-N ""` sets no passphrase so scripts can use it.

Add the printed line to `~/.ssh/authorized_keys` on your host. The `.pub` file is safe to share; the other one is secret.

Now connect:

```bash
ssh -i ~/.lane/key \
  -o UserKnownHostsFile=$HOME/.lane/known_hosts \
  -o StrictHostKeyChecking=accept-new \
  -o "ProxyCommand=socat - SOCKS5-CONNECT:localhost:1055:<host-tailnet-ip>:22" \
  <user>@<host-tailnet-ip> 'echo connected'
```

- `-i` selects your private key.
- `UserKnownHostsFile` remembers the host's fingerprint in a separate file.
- `accept-new` saves a first-time fingerprint automatically, and still refuses a changed one.
- `ProxyCommand` tells SSH to travel through a helper: here, `socat` talking to the SOCKS5 doorway.

**Success:** you see `connected`. This is the **SSH one-shot**: one command, then it exits.

### 7. Forward the Socket

```bash
rm -f "$PWD/podman.sock"

ssh -N -i ~/.lane/key \
  -o UserKnownHostsFile=$HOME/.lane/known_hosts \
  -o "ProxyCommand=socat - SOCKS5-CONNECT:localhost:1055:<host-tailnet-ip>:22" \
  -L $PWD/podman.sock:<host-socket-path> \
  <user>@<host-tailnet-ip> &

sleep 3
export DOCKER_HOST="unix://$PWD/podman.sock"
docker version
```

- `rm -f` clears a leftover socket file from an earlier session.
- `-N` means "forward only, run no command".
- `-L local:remote` creates the local socket and connects it to the one on the host.
- `$PWD` is your current folder.
- `DOCKER_HOST` tells Docker tools where to find the daemon.
- `sleep 3` gives the connection a moment to start.

**Success:** `docker version` shows both a **Client** and a **Server** section. That's your proof. (The file is called `podman.sock` even if you chose Docker. It's only a name.)

## Daily Use: Compose and GitHub

A **repository** (repo) is a project folder whose history Git tracks. GitHub hosts a copy online. `git pull` downloads new changes into the copy where you run it.

```bash
git pull
docker compose up -d --build
docker compose logs -f
docker compose down
```

- `up` creates and starts the containers, `-d` runs them in the background, and `--build` rebuilds the images first.
- `logs -f` follows the messages; press Ctrl+C to stop watching.
- `down` stops and removes the containers.

**Success:** `up` reports your services as started, and `down` reports them removed.

**Updating files doesn't update a running container.** If your files are copied into the image when it's built, `git pull` changes the folder, not the container. Rebuild with `--build`.

**Which folder gets built?** When you run Compose in the sandbox, it sends the sandbox's copy of the project to the daemon. Pulling on the host won't change that copy. Also, a bind mount (a host folder plugged into a container) looks for its path on the **host**, not in the sandbox.

If your stack also runs natively, without containers, edited files may appear without a rebuild. In mine they show up within seconds, though search can lag while it re-indexes. Compiled code still needs rebuilding.

The **build context** is the set of files offered to the builder. A **`.dockerignore`** file says which ones to leave out, much like `.gitignore` does for Git:

```text
.git
.local/
.cache/
data/
.tailscale/
.lane/
*.sock
```

Leaving out `.local/`, `.cache/`, and `data/` avoids shipping runtime files into the image, and prevents permission errors from files the build can't read. Adjust the list if your app really needs one of these.

## What Actually Breaks

| Symptom | Real cause | Fix |
|---|---|---|
| `error from sender: open ...: permission denied` | A runtime folder is in the build context | Add it to `.dockerignore` |
| Port already in use | Something on the host has the port, often a native run of the same app | On the host, run `ss -ltnp`, then stop the old process |
| The app shows old content | The container still uses the old image | Update the folder you build from, then `up -d --build` |
| An app's `/_open/<token>` link fails | It works once and expires in about 90 seconds | Restart the stack for a fresh link |
| The link fails with `localhost` | The app matches the host name exactly | Use the printed address, such as `127.0.0.1` |
| `command not found` | `~/.local/bin` isn't on `PATH` | Repeat step 3 |
| `tailscale up` hangs at `NeedsLogin`, `status` says "Logged out", yet `curl` and `netcheck` look fine | `tailscaled` thinks no interface is up, so it pauses its control client and login never starts | Restart `tailscaled` with `TS_ASSUME_NETWORK_UP_FOR_TEST=1` (step 4) |

The `/_open` link is specific to one app, so yours may not have one. In `ss -ltnp`, the letters mean listening (`l`), TCP (`t`), numbers instead of names (`n`), and processes (`p`).

## Health Checks

**One** `SOCKS5 server error 1: general SOCKS server failure` is usually a passing hiccup. Retry once.

Treat it as **persistent** if it happens three times in a row, pings time out, a peer stays stuck as `active; relay`, or this reports `UDP: false`:

```bash
tailscale --socket=$HOME/.tailscale/tailscaled.sock netcheck
```

Before restarting `tailscaled`, save how it was started. Linux exposes this under `/proc/<pid>/`, where `<pid>` is the process ID.

```bash
PID=$(pgrep -xo tailscaled)
tr '\0' '\n' < /proc/$PID/cmdline
tr '\0' '\n' < /proc/$PID/environ
```

- `pgrep -xo` finds the oldest process with exactly that name.
- `tr` puts each argument or setting on its own line.

**Success:** you see the flags and environment settings. Environment output can contain secrets, so don't paste it publicly. Stop the process, restart it the same way, and run `tailscale up` again.

**A paused control client looks like a network that will not answer.** The daemon log prints
`setPaused(true)` and then `awaiting unpause`, and a `SIGQUIT` goroutine dump — the Go runtime
printing what every thread is doing — shows the parts that log in and stay connected
(`authRoutine`, `mapRoutine`, `updateRoutine`) all parked in `waitUnpause`. That is a local
decision, not a network failure; step 4 has the fix.

**The SSH one-shot and the socket forward can fail separately.** If `docker version` fails but the one-shot from step 6 works, check that the daemon is running on the host, then repeat step 7. If the one-shot fails too, look at Tailscale and SSH.

Don't rely on `tailscale nc` exiting with code `0`. It can do that after moving zero bytes.

## Why This Is Safe, and Where to Be Careful

- No public port is opened for the socket. The proxy listens only inside the sandbox, and traffic between machines is encrypted over your tailnet.
- The app is reachable only via loopback (the same machine) or the tailnet in this setup. Check your own Compose `ports`.
- Keep the SSH key and auth key private with `0600`.
- Never expose port `2375/tcp`, and never `chmod 666` a container socket.

**If the sandbox or a key may be compromised**, do all three:

1. Remove the sandbox's public key from the host's `authorized_keys`, and end any open SSH sessions.
2. [Revoke the auth key](https://tailscale.com/kb/1085/auth-keys/) so it can't add more devices.
3. Delete the sandbox device on Tailscale's **Machines** page. Revoking the auth key alone does not remove it.

**Teardown** when you're done:

```bash
docker compose down
pkill -f "ssh.*podman.sock"
pkill -x tailscaled
```

- `pkill -f` matches the full command line; `-x` matches the exact process name.

**Success:** `pgrep -x tailscaled` prints nothing.

## FAQ

**The sandbox reset. Do I start over?** If `$HOME` survived, repeat steps 3, 4, 5, and 7. Your tools, keys, and device identity are still there. If it was wiped, start at step 2.

**Why not open SSH to the internet?** A tailnet lets you skip that, so your SSH server doesn't need a public port.

**Why go to this trouble?** The temporary machine gets to *reach* your stack without *being* the place it lives. That's a nice split to experiment with.

## Did It Work for You?

I've only tested this on arena.ai. Codex, Pi, and other sandboxes are still unknowns. If you try one, [send me a message](#contact) with what worked, what broke, and which flags you changed. I'd love to find out how far this travels.

## Glossary

1. **Sandbox:** an isolated computing space, often temporary.
2. **Container:** an app packaged with what it needs to run.
3. **Daemon:** a program that works in the background.
4. **Unix socket:** a communication endpoint between programs on one machine.
5. **SSH forwarding:** carrying a local connection to another machine through SSH.
6. **TUN device:** a virtual network interface.
7. **Userspace:** where ordinary programs run, outside the operating system's core (the kernel).
8. **Tailnet:** your private Tailscale network.
9. **SOCKS5:** a way for programs to send connections through a go-between.
10. **Image:** the saved template a container is created from.
