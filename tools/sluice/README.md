# Sluice

A room for sharing files with friends. Open one, send the code, drop files in; everyone in the
room can have them. Files go straight from computer to computer. There is no server, no account,
no size limit and nothing to pay.

```bash
cargo run --release -p sluice
```

It is on the shelf of `opnix_zone` as well.

## What it does

* **Share anything**: drop files or whole folders onto the window, paste them, a picture or a long
  text with Ctrl V, or pick them (Ctrl O). For everyone, or for one friend only (press their face).
* **Fast**: many streams side by side over QUIC, tuned to fill long and bad lines too. Whoever has
  part of a file passes it on, so five friends take hardly longer than one.
* **Nothing starts over**: a download that stops goes on where it was, even days later. Each piece
  is checked, so what arrives is what was sent.
* **Comes and goes**: files stay in the room while anyone who has them is there, whoever shared them.
  The same code opens the same room again.
* **Chat** with links to press, hearts for files, little previews of pictures, who is typing, and how
  fast each line is.
* Pause, continue, sort, search, get all at once, download by itself up to a size you choose, and a
  limit for uploads.
* Rooms in the same house show up by themselves. Friends there can knock without a code; you see
  the same six digits on both screens and decide.
* Mouse, keyboard or controller, each for everything. F1 shows the keys.

## Without a window

```text
sluice FILE...             open a room with these files in it
sluice join CODE           go into a friend's room
sluice send FILE...        share without a window, until you press Ctrl+C
sluice get CODE [FOLDER]   download everything in a room without a window
```

## Is it safe?

* Everything between friends is encrypted (TLS 1.3 inside QUIC). The keys are bound to the room's
  code with SPAKE2: someone listening learns nothing of the code, and someone guessing gets one try
  per connection and is made to wait after wrong ones.
* A room can be locked, and people can be shown out.
* Names of files from others are never trusted: they cannot leave the download folder, overwrite
  what is there, or hide what they are. Programs are never started from Sluice, only shown in their folder.
* Links are opened only if they are `http` or `https`, and never by themselves.

What you should know:

* **To find a room by its code** over the internet, both sides ask the BitTorrent DHT, an address
  book millions of computers keep together. It belongs to nobody and costs nobody anything, but the
  first step into it goes through a few well-known addresses. It sees the first part of the code (which is
  not enough to come in) and your internet address, never names or files. It can be turned off in
  the settings; invites (Ctrl I) and the same network work without it.
* **Friends in a room see each other's internet address.** That is what connecting directly means.
* **A few networks let nobody in**, often at companies and with mobile phones. If a third friend in
  the room can reach both sides, what they share is passed on through that friend, who could read it
  if they changed their program. The screen says "through" and their name when that happens.
* On Linux files can be dropped only onto X11 windows, so Sluice opens one where it can. Under
  Wayland alone, paste or pick them. `SLUICE_WAYLAND=1` asks for a Wayland window.

## How it is made

`src/engine` is everything but the screen, on a thread of its own: `trust` (codes, keys), `line`
(QUIC on one socket shared with the door that finds friends), `words` (what is said), `disk` (pieces,
resuming, safe names), `flow` (who is asked for which piece) and `room` (who is there and what
there is). `tests/rooms.rs` lets several of them meet; `far_lines_are_filled` measures long lines:

```bash
cargo test --release -p sluice --test rooms far -- --ignored --nocapture
```

`src/app.rs` says how the window is put together. `src/shots.rs` plays a script and takes pictures.
