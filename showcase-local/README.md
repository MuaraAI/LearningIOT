# Showcase local

From the BelajarIOT repository root:

```powershell
python -m http.server 4173 --bind 127.0.0.1 --directory showcase-local
```

Open <http://127.0.0.1:4173/>. No build, environment variables, or backend are required. This directory is separate from the existing BelajarIOT app.

## Reference and implementation

- Reference: [KYH Showcase](https://www.kyh.io/showcase) and the supplied dark-mode screenshot. Browser inspection observed a canvas with project pins rendered as HTML links, flyover controls, and a theme switch. The project names, links, descriptions, and public favicons in this preview come from that showcase.
- REA CLI 7.0.0 parsed 29 public JavaScript chunks discovered from the page and literal references in the shipped bundles, with no parse failures. Parent evidence: `ev_38099e3a76dc13db451a8ff2df44a933382e82c3ec3bea8eec245388f3804a53`. This was a structure-only pass with partial graph coverage, not proof of full site coverage or backend behavior.
- Direct inspection of `3bpjhtxiz1z_p.js` found WebGL renderer and orthographic camera symbols, rays intersecting the ground for pointer input, world-to-screen projection for pins, and a `requestAnimationFrame` loop. The preview uses its own procedural Canvas 2D renderer, depth sorting, camera projection and HTML overlay instead of the original renderer or bundle.
- Navy water and quiet linework keep the island as the focal point. Colored favicons separate selectable projects from the scenery. The dock keeps map actions reachable without taking space from the map; motion starts on demand so the map remains readable at rest.
- The colored stack opens the local project directory. Its count represents projects, not live visitors. The preview does not implement multiplayer presence, the original home route, or an exact 3D recreation.

## Checks

Verified in Chromium at 495 × 592 CSS pixels: flyover start/pause, town rotation, home/reset, both theme toggles, wheel zoom, both directory triggers, directory close, and details for all 23 pins. No horizontal overflow, broken local icons or console errors were observed in that run. Links were inspected, not navigated to. Exact pixel parity and real-device pinch gestures were not verified.