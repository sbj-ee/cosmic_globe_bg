# cosmic_globe_bg

A live, self-updating desktop background for the COSMIC desktop: a
NASA/launch-tracker-style Earth map with real-time day/night shading,
horizontally centered on your own longitude, with the current date/time
and today's sunrise/sunset for your location drawn in the top-left corner
as bright green monospace text.

Rendering is delegated to [xplanet](https://xplanet.sourceforge.net/),
which composites the day (`earth.jpg`) and night-lights (`night.jpg`)
textures from the `xplanet-images` package across a soft terminator band.
This tool determines your longitude via IP geolocation, drives xplanet,
overlays the date/time, and republishes the result as the `cosmic-bg`
wallpaper. The geolocation result is cached for an hour so a 1-minute
refresh timer doesn't hit the free lookup API on every run.

## Requirements

- `xplanet` and `xplanet-images` (`sudo apt install xplanet xplanet-images`)
- A COSMIC desktop session (`cosmic-bg`)
- DejaVu Sans Mono Bold, normally already present at
  `/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf` on Debian/Ubuntu

## Build

```bash
cargo build --release
```

## Usage

```bash
# Preview a render without touching your live wallpaper config:
cargo run -- --dry-run /tmp/preview.png

# Render once and publish it as your actual cosmic-bg wallpaper:
cargo run --release
```

Each run alternates between two cached output files
(`~/.cache/cosmic_globe_bg/bg_a.png` / `bg_b.png`) and rewrites the
`source:` field of your cosmic-bg config to point at the new one, since a
config-file change is what reliably makes `cosmic-bg` pick up the new
image.

Which config file that is depends on your COSMIC setup, under
`~/.config/cosmic/com.system76.CosmicBackground/v1/`: when `same-on-all`
is true the single `all` config is used, and when it is false `cosmic-bg`
ignores `all` entirely and reads a per-output `output.<NAME>` config for
each output listed in `backgrounds`. The tool resolves this on every run
and updates whichever files are actually in use.

By default the map is rendered at your current output's exact resolution
(detected via `cosmic-randr`), so `cosmic-bg`'s Zoom scaling has nothing
to crop — pass `--geometry WIDTHxHEIGHT` to override. The date/time block
leaves `--top-offset` pixels (default `100`) clear above it, to sit below
a COSMIC top panel + a layer-shell bar (e.g. a stock ticker); adjust it if
your panel setup reserves a different amount of space.

`cosmic-bg` has no crossfade/transition support — every wallpaper change
is an instant hard cut. To keep a fast refresh timer from visibly
flashing the whole image, the xplanet render itself is only redone every
`--map-refresh-secs` seconds (default `900` = 15 minutes, since the
terminator's movement is imperceptible on shorter timescales); runs in
between reuse that cached render and just re-composite the date/time
text on top, so the swap only visibly changes where the clock does.

## Keeping it live

Install the binary and enable the systemd `--user` timer so it refreshes
automatically every minute (so the displayed clock stays accurate):

```bash
cargo install --path . --root ~/.local
mkdir -p ~/.config/systemd/user
cp systemd/cosmic-globe-bg.service systemd/cosmic-globe-bg.timer ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now cosmic-globe-bg.timer
```

Check it's scheduled with `systemctl --user list-timers`, and inspect logs
with `journalctl --user -u cosmic-globe-bg.service`.

To pick up code changes later: `cargo install --path . --root ~/.local`
again, then `systemctl --user restart cosmic-globe-bg.timer` (or just wait
for the next scheduled run).
