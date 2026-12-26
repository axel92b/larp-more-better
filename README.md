# Larp More Better v0.9.0 — Moonshot

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

[Windows releases from this fork](https://github.com/axel92b/larp-more-better/releases) | [Original v0.9.0 ZIP](https://github.com/larp-more-better/larp-more-better/releases/download/v0.9.0/LarpMoreBetter-0.9.0-Moonshot.zip) | [Release notes](https://git.gtahub.st/larp-more-better/larp-more-better/releases/tag/v0.9.0) | [GitHub mirror](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.9.0) | [GPL-3.0 corresponding source](https://git.gtahub.st/larp-more-better/larp-more-better/archive/v0.9.0.zip) | [Credits and build lineage](CREDITS.md)

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## Installation

Extract the package to a new folder on an NTFS drive and open
larp-launcher.exe. Native Setup opens when the game files are not ready yet.
1. Select Choose Source Folder and pick the title files you legally own.
2. Check the install folder and free space, then select Prepare to Play.
   Setup creates larp.exe in the install folder.
3. Let setup finish the texture packs, then press Play.
Settings unlock once the game files are ready.


## Source

The root workspace contains the runtime and shader baker. The desktop launcher is in [launcher](launcher/). The converter, texture baker, HAL and setup tools are in [tools](tools/). Run `git submodule update --init --recursive` before building the texture baker.

## Windows releases

In **Actions > Windows release > Run workflow**, leave `tag` blank to build the selected revision without publishing. Download the `windows-x64` artifact for the ZIP and `SHA256SUMS.txt`.

Pushing a tag such as `v0.9.1` publishes a GitHub Release. Tags such as `v0.9.1-rc.1` publish as prereleases. To retry publishing, enter the existing tag in **Run workflow**. The workflow uses GitHub's built-in token and does not overwrite an existing release.

The [workflow](.github/workflows/release.yml) builds the launcher, x86-64-v3 and Zen 5 runtime DLLs, converter, and setup tools from source. It verifies the upstream v0.9.0 Moonshot ZIP and reuses its exact converter-required HAL, redistributable DLLs and notices. No game files are needed. The packaged launcher checks this repository for updates.

## Integrity and credits

`larp-frontier` is the base repository for `larp-more-better` and was built by [CuddlyBlanket](https://git.gtahub.st/cuddlyblanket/larp-frontier) under GPL-3.0-or-later. Additional v0.8.0 and v0.8.1 credits include **skodar** (NVIDIA Streamline Frame Generation), **Beer** (varied weather & raw reflection RR), **Vodka** (shader optimizations, fixes, KBM preset), **dualsense-ps5-compatibility / DualSense PS5 Parity / SAxense**, **RenoDX (`clshortfuse`)**, and community contributors (`alfredhermesthethird`, `EmanuelErnesto`, `plt-ops`, `Feroz`, `@Phantom`, `moistman7`, `clank`, `reium`, `dabiin`, `pawl`, `zecadinha`).

See [LICENSE](LICENSE), [CREDITS.md](CREDITS.md) and [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt).
