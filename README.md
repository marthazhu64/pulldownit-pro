<h1 align="center">Pulldownit Pro - Fracture and Cloth Simulation Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Pulldownit Pro - fracture plugin, rigid body destruction, cloth deformation, 3ds Max simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pulldownit Pro on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⚙️ Get Started on Windows</h2>

<p align="center">
  <a href="https://marthazhu64.github.io/pulldownit-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a Voronoi fracture mode to the Fracture rollout that generates radial and clustered shard patterns from a single pivot.
* Fixed a crash when caching a cloth simulation longer than 600 frames with self-collision enabled.
* Improved solver stability for stacked debris piles, reducing jitter on resting rigid bodies by roughly 30 percent in the bundled benchmark scenes.
* Removed the legacy .pdi cache format; all caches now write to .pdc and open directly from the Simulation menu.
* Updated the bundled OpenVDB library to 11.0, which changes how fractured meshes are exported to Alembic.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.1 | 2026-02-11 | Voronoi fracture mode, .pdc cache format, OpenVDB 11 |
| 2025.3 | 2025-11-04 | Cloth self-collision fix, faster constraint baking |
| 2025.2 | 2025-07-22 | Shard count presets, mass distribution controls, UI cleanup |
| 2025.1 | 2025-03-18 | New solver core, 40 percent faster rigid body playblast |
| 2024.4 | 2024-12-09 | Multi-threaded fracture, bug fixes for mesh export |

## Core features

* Fracture rigid bodies into Voronoi, radial, or uniform shard sets driven by impact points.
* Drive cloth-like deformation on fractured shells and thin geometry during destruction playback.
* Solve rigid body and cloth together in a unified constraint graph with per-shard mass overrides.
* Cache simulations to disk and scrub them in the viewport without re-solving.
* Export fractured results to Alembic and baked mesh sequences for downstream compositing.
* Control impact radius, shard thickness, and debris lifetime from the Fracture and Simulation rollouts.
* Run simulations on the CPU with multi-threaded shard generation and constraint baking.
* Integrate with 3ds Max as a native plugin panel loaded from the Pulldownit Pro menu entry.

## Migration from previous versions

Version 2026.1 drops the legacy .pdi cache format and writes everything to .pdc; existing .pdi caches will not load and must be re-baked. The Simulation and Fracture rollouts were reorganized, so custom toolbar layouts and shortcut assignments that pointed at old rollout positions need to be re-mapped. Anyone using OpenVDB export should re-check mesh output, since the library bump changes voxel sampling defaults.

Before upgrading on Windows, copy your `Documents\Pulldownit Pro` folder, which holds cache and preset files, to a backup location. After installing 2026.1, run the Settings Importer from the Pulldownit Pro menu to pull over solver and preset preferences, then re-bake any production caches you need. Keep the previous version installed until your active scenes have been re-simulated and verified.
​
## FAQ

### Does the .pdc cache format break my existing simulation scenes?

The scene files themselves load fine, but any cached frame range saved as .pdi is ignored. Re-bake those ranges once after upgrading to restore playback.

### Can I run Pulldownit Pro fracture solves on machines without a dedicated GPU?

Yes. Fracture generation and constraint baking run on the CPU across available threads, so a discrete GPU is not required for solving or caching.

### How do I move a cached simulation to another workstation?

Copy the .pdc file from your cache folder and point the Simulation rollout at its new path. Shard geometry is also needed if you only moved the cache.

### Why do my fractured meshes look different after the OpenVDB update?

Voxel sampling defaults changed with the 11.0 library. Re-check the export settings in the Alembic dialog and adjust voxel size before final export.

## Notes

Pulldownit Pro is developed and licensed by Thinkinetic. 3ds Max, Windows, and OpenVDB are trademarks of their respective owners. Version numbers, release dates, and feature details in these notes describe the current shipping build and may change in future releases.

<!-- m:4636f06e84 -->
