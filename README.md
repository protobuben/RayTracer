# Ray tracer
A ray tracer built as a platform for visualising relativistic effects -
special relativity first, then geodesic tracing in curved spacetime.

The personal reason for this project is to actually see what happens at different speeds, rather than taking facts from books as is.

![Schwarzschild black hole with a blackbody disk](renders/rust_blackbody_disk.png)

Schwarzschild black hole with a glowing gas disk, rendered at 15360 x 8640 with 64 rays per pixel and scaled down.

## What's in the picture
- **Light paths**: every ray is a geodesic of the Schwarzschild metric, integrated with RK4. The arc above the hole is the far side of the disk, its light goes over the top and bends down to the camera
- **Color**: the gas glows as a black body. Planck's law -> CIE 1931 colour matching functions -> sRGB, so no color is picked by hand
- **Temperature**: falls with radius as $T \propto r^{-3/4}$
- **Shifts**: gravitational redshift and the Doppler effect of the orbiting gas multiply into one factor $D$. A black body at temperature $T$ shifted by $D$ looks like a black body at $T \cdot D$, so that single number gives both the color and the brightness. This is why the left side, which flies towards the camera, is bluer and brighter
- **Stars**: are placed on the sky by a hash of the direction, so they get lensed too

### Rings
The same disk is seen again and again, by light that went around the hole more times. A crop from the 16K render:

![Rings near the edge of the shadow](renders/rust_rings_16k.png)

The wide band is the second image of the disk. The bright line is the third, ~9 pixels. The grey hairline at the very edge is the fourth, only a fraction of a pixel.

## Run
```
cargo run --release
```
The scene is set in `src/main.rs`, the picture is saved to `renders/` under the name that is set at the bottom of `src/main.rs`.

## Plan
- [x] SR: [Aberration](./docs/aberration.md), [Doppler](./docs/doppler.md), [Beaming](./docs/beaming.md)
- [x] Schwarzschild: geodesics, gravitational redshift, SR on disk
- [x] Rewrite from C++ to Rust
- [x] Blackbody emission
- [ ] Semitransparent disk
- [ ] Reissner-Nordström
- [ ] Kerr
- [ ] Kerr-Newman

## Archive
The first sphere, shadows, SR demos and the C++ black hole: [README_ARCHIVE.md](README_ARCHIVE.md)
