# Ray tracer
A ray tracer built as a platform for visualising relativistic effects -
special relativity first, then geodesic tracing in curved spacetime.

The personal reason for this project is to actually see what happens at different speeds, rather than taking facts from books as is.

![Schwarzschild black hole with a semitransparent gas disk](renders/gas_disk.gif)

Schwarzschild black hole with a glowing gas disk. The same thing as a still, rendered at 15360 x 8640 with 64 rays per pixel: [gas_disk.png](renders/disk_16k.png) (49 MB)

## What's in the picture
- **Light paths**: every ray is a geodesic of the Schwarzschild metric, integrated with RK4. The arc above the hole is the far side of the disk, its light goes over the top and bends down to the camera
- **Color**: the gas glows as a black body. Planck's law -> CIE 1931 colour matching functions -> sRGB, so no color is picked by hand
- **Temperature**: falls with radius as $T \propto r^{-3/4}$
- **Shifts**: gravitational redshift and the Doppler effect of the orbiting gas multiply into one factor $D$. A black body at temperature $T$ shifted by $D$ looks like a black body at $T \cdot D$, so that single number gives both the color and the brightness. This is why the left side, which flies towards the camera, is bluer and brighter
- **Gas**: the disk is semitransparent, every ray collects light from each layer it crosses. The clouds themselves are layered noise, not a simulation, but they are wound up by the real orbital speed at each radius, so the inner gas runs ahead of the outer one
- **Stars**: are placed on the sky by a hash of the direction, so they get lensed too

### Rings
The same disk is seen again and again, by light that went around the hole more times. A small window of the 16K picture:

![Rings near the edge of the hole](renders/gas_rings.gif)

The wide band is the second image of the disk. The bright line is the third, ~9 pixels. The grey hairline at the very edge is the fourth, only a fraction of a pixel. All of them can be followed through the thinner gas in front.

### Without quanta
The same disk in classical physics. Every temperature gives the same blue, and even the thinnest gas is blindingly bright - the ultraviolet catastrophe, rendered:

![The same disk in classical physics](renders/gas_classical.gif)

### Speed
The hole is round, so the shape of a light path depends only on the angle at which it starts. The paths are computed once and then looked up: a 16K render went from 13 hours to about 35 minutes.

## Run
```
cargo run --release
```
The settings are at the top of `src/main.rs`. One picture goes to `OUTPUT`; with `DO_MULTIPLE_FRAMES` on, the frames go to `renders/frames/`.

## Plan
- [x] SR: [Aberration](./docs/aberration.md), [Doppler](./docs/doppler.md), [Beaming](./docs/beaming.md)
- [x] Schwarzschild: geodesics, gravitational redshift, SR on disk
- [x] Rewrite from C++ to Rust
- [x] Blackbody emission
- [x] Semitransparent disk
- [ ] Reissner-Nordström
- [ ] Kerr
- [ ] Kerr-Newman

## Archive
The first sphere, shadows, SR demos, the C++ black hole and the way to the gas disk: [README_ARCHIVE.md](README_ARCHIVE.md)
