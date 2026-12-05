# Obamasam199Engine Engine

**Obamasam199Engine** is an early Windows-first 3D editor and game-engine foundation built with Rust, Bevy 0.20 and egui.

This repository is the start of a custom engine project, not a claim that a small first build already matches Unreal Engine 5, Unity, or a finished AAA production toolchain.

## Current build

- Obamasam199Engine project hub with create, open, and demo-world entry points.
- Native `.obama199` project files with saved editor settings.
- Realtime 3D viewport with HDR, PBR materials, directional lighting and shadows.
- SSAO and temporal anti-aliasing controls.
- Performance, Balanced, Cinematic, Stylized and Custom graphics profiles.
- Terrain environment presets: Alpine, Tropical, Desert and Stylized.
- Water appearance presets: Ocean, Lake, Pool, Tropical and Lava-style.
- Procedural town-block generation, starter foliage and animated NPC placeholders.
- Inspector sections for Scene, Terrain, Water, Materials, Characters and Graphics.
- Keyboard fly-camera navigation: WASD movement, Q/E or Ctrl/Space vertical movement, Shift speed boost.
- Create basic cube, sphere and cylinder meshes directly in the scene.
- Live sun-intensity and animated-water wave-strength controls, saved in project settings.
- Material presets now change the terrain surface roughness/metallic response.
- Windows x64 release build workflow that publishes the editor executable as a GitHub Actions artifact.

## Build locally

Install the current stable Rust toolchain, then run:

```powershell
cargo run --release
```

To build the Windows executable:

```powershell
cargo build --release
```

The output is `target/release/obamasam199engine.exe`.

## Build artifact

Pushes to `forge/engine-foundation` trigger the Windows build workflow. When it succeeds, open the repository's **Actions** tab, select the latest **Obamasam199Engine Windows Build**, and download the `Obamasam199Engine-Windows-x64` artifact.

## Rendering roadmap

Bevy 0.20 provides an experimental Solari ray-traced lighting backend. Obamasam199Engine declares an opt-in Cargo feature named `experimental-solari`; adapter capability checks, the runtime toggle and denoising/upscaler integrations still need implementation before it is exposed as a user-facing feature.

DLSS, FSR and XeSS require their own supported SDK/backend integrations. They are not enabled by the initial build. SSR, SSGI, fluid simulation, underwater optics, buoyancy, full terrain sculpting/LODs, procedural texture export, visual scripting, importable skeletal animation sets, and advanced character physics are future milestones.

## Project layout

- `src/main.rs` — editor app, starter scene and first editor systems.
- `Assets/` — created inside each user project for imported/generated assets.
- `Scenes/` — created inside each user project for scene files.
- `.github/workflows/windows-build.yml` — Windows x64 build and artifact upload.

## License

The Obamasam199Engine project source is licensed under MIT. Bevy and other dependencies retain their own licenses.
