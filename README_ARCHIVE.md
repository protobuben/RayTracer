# Archive
How the project got to where it is now. The C++ version lives under the tag [`cpp`](https://github.com/protobuben/RayTracer/tree/cpp).

[Back to README](README.md)

## Gas disk (Rust)

**Blackbody** disk, still solid:

![solid blackbody disk](renders/rust_blackbody_disk.png)

---
**Classical physics**, the same disk without quanta. Every temperature gives the same blue - the ultraviolet catastrophe:

![ultraviolet catastrophe](renders/classical.png)

---
**Transparency**, first try. The ring behind the disk came out brighter than the gas in front of it, because every layer amplified the light instead of dimming it

![semitransparent disk](renders/transparency_0.5.png)

---
**Vortex**: eight straight petals after some time on their orbits

![vortex](<renders/vortex test.png>)

---
**Noise**, first try. Negative numbers and a wrong neighbour, but it looks cool

![glitched noise](<renders/glitched disk hash (cool looking).png>)

---
**Noise** that works, one layer of it. The final one has seven

![cloudy disk](<renders/cloudy disk.png>)

## Black hole and full SR (C++)

Schwarzschild black hole render through RK4 geodesic integration with SR effects applied to gas disk:

![render](renders/schwarzschild_sideways_with_stars_working.png)

![render](renders/schwarzschild_final_zoom_in_out.gif)


Full SR demonstration (Doppler + aberration + beaming) on speeds $\beta = 0$ through $0.76$, camera movement vector (1, 0, -1) = forward-right diagonal, light_direction = (-1, -1, -0.5):

![render](renders/beta_0_to_076_and_sky.gif)

Each object emits at a single wavelength, so the Doppler shift is a shift of that one wavelength. This is why the scene has no white or grey surfaces - white light is a broad spectrum, which a monochromatic model cannot represent. Colours are converted to sRGB through the CIE 1931 colour matching functions (Wyman, Sloan & Shirley analytic fit), then desaturated into gamut and gamma-corrected.

## First steps

**Sphere detection**. Finding intersection of a ray and a sphere for each pixel
![sphere_detection](renders/sphere_detection.png)

---
**Brightness** is a dot product between object's normal in that point and -light_direction 

![Lambertian_shading_on_a_sphere](renders/Lambertian_shading_on_a_sphere.png)
---
Made a **hittable_list** object that stores all the scene objects. hittable_object.hit() considers all the objects within it and provides the closest hit

![sphere_cluster](renders/sphere_cluster.png)
---
Added finite **plane** object

![planes](renders/planes.png)
---
**Shadow**. Shot another ray in direction of object's normal in that point and see if it is blocked by another object

![shadows](renders/shadows.png)
---
**Color** is a separate parameter set for each object

![colors](renders/colors.png)
---
**Smoother edges**: for each pixel, shot not one but many rays with random offset within that pixel size. Then even out the color

![smooth_colors](renders/smooth_colors.png)
---
**Aberration** demonstration. Camera movement vector (-1, 0, -1) = forward-left diagonal -> world becomes more squeezed to point far in movement direction

![left_forward_at_beta_08](renders/left_forward_at_beta_08.png)
---


**Doppler effect** demonstration on speeds $\beta = 0$ through $0.5$, camera movement vector (1, 0, -1) = forward-right diagonal, light_direction = (-1, -1, -0.5):

| β = 0 | β = 0.1 |
|:---:|:---:|
| ![doppler shift at beta=0](renders/doppler_00.png) | ![doppler shift at beta=0.1](renders/doppler_01.png) |

| β = 0.2 | β = 0.3 |
|:---:|:---:|
| ![doppler shift at beta=0.2](renders/doppler_02.png) | ![doppler shift at beta=0.3](renders/doppler_03.png) |

| β = 0.4 | β = 0.5 |
|:---:|:---:|
| ![doppler shift at beta=0.4](renders/doppler_04.png) | ![doppler shift at beta=0.5](renders/doppler_05.png) |
---


Full SR demonstration (Doppler + aberration + beaming) on speeds $\beta = 0$ through $0.5$, camera movement vector (1, 0, -1) = forward-right diagonal, light_direction = (-1, -1, -0.5):

| β = 0 | β = 0.1 |
|:---:|:---:|
| ![doppler shift at beta=0](renders/full_sr_00.png) | ![doppler shift at beta=0.1](renders/full_sr_01.png) |

| β = 0.2 | β = 0.3 |
|:---:|:---:|
| ![doppler shift at beta=0.2](renders/full_sr_02.png) | ![doppler shift at beta=0.3](renders/full_sr_03.png) |

| β = 0.4 | β = 0.5 |
|:---:|:---:|
| ![doppler shift at beta=0.4](renders/full_sr_04.png) | ![doppler shift at beta=0.5](renders/full_sr_05.png) |
