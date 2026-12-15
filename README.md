<h1 align="center">Avid Newscutter - Broadcast News Editing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Avid Newscutter - NRCS rundown integration, story-centric editing, multi-format ingest, broadcast playout</i></p>

<p align="center"><img src="./assets/cover.png" alt="Avid Newscutter on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://romana81.github.io/avid-newscutter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added an iNEWS queue sync option in the NRCS Settings dialog that reconciles script changes every 30 seconds without reloading the rundown.
* Fixed a case where MPEG-2 playout clips with embedded closed captions dropped caption data after trimming in the Source monitor.
* Improved sequence open times for shared media on Avid NEXIS workspaces by caching index files locally on first access.
* Removed the legacy GVG 9-pin device profile from the Deck Configuration menu; existing decks remap to the standard GVG profile on first launch.
* Updated the bundled Apple ProRes and XDCAM AMA plugins to the current releases for Windows 10/11.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | Faster NRCS script sync, caption trim fix, NEXIS index caching |
| 2026.1 | 2026-01-14 | New rundown filter bar, AMA plugin updates, playout summary fix |
| 2025.4.1 | 2025-11-19 | Multicam story fixes, central config import, crash on close resolved |
| 2025.4 | 2025-10-08 | Story-centric timeline view, 12G ingest profiles, proxy regeneration tool |
| 2025.3 | 2025-08-26 | NEXIS read cache, MOS gateway reconnect, captioning panel resize fix |

## Core features

* Story-centric editing tied directly to NRCS rundown rows, with scripts and clips linked per story.
* Rundown integration through the Avid iNEWS MOS gateway and standard MOS 2.8, 3.0 connections.
* Multi-format ingest covering XDCAM, P2, SxS, ProRes, DNxHD, and H.264 via Media Access.
* Broadcast playout to air with GVG and RS-422 9-pin deck control and channel status monitoring.
* Multicam story editing with synchronized grouping across up to nine camera sources.
* Media sharing across Avid NEXIS and ISIS workspaces with per-user read and write locks.
* Closed caption and subtitle ingest, edit, and passthrough for CEA-608 and CEA-708.
* Central configuration deployment through the Settings Transfer tool for multi-seat control rooms.

## Migration from previous versions
​
Version 2026.2 keeps the 2025.4 project format, so existing sequences, bins, and rundown bindings open without conversion. The main change for existing users is the removal of the legacy GVG 9-pin device profile, which remaps deck templates to the standard GVG profile; verify playout deck settings on each workstation after upgrading. The local NEXIS index cache is created automatically and does not affect stored media.

Before upgrading, back up the local settings folder at `C:\Users\Public\Documents\Avid Newscutter\Settings` and export any custom workspace files. After installation, run Settings Transfer from the Windows Start menu to import a saved configuration profile, then open one existing project to confirm rundown bindings and deck templates before returning the workstation to air.

## FAQ

### How does Newscutter bind stories to an iNEWS rundown?

Open the NRCS Settings dialog, point the MOS connection at the iNEWS gateway, and the active rundown populates the story list. Each row carries its script, slug, and linked clips, and changes made in iNEWS appear in Newscutter after the next queue sync.

### What AMA formats are supported for direct ingest?

Newscutter reads XDCAM, P2, SxS, ProRes, DNxHD, and H.264 media through Media Access plugins bundled with the installer. Unsupported wrappers can be transcoded to DNxHD on import, and the plugin list is reviewed in the Media Access menu.

### Can I edit the same story from more than one workstation?

Yes. With media stored on a shared Avid NEXIS or ISIS workspace, multiple seats can open the same project and lock individual bins or stories. Locked rows show an owner tag in the rundown view, and changes merge when the lock is released.

### What playout control protocols does Newscutter speak?

Newscutter drives broadcast decks over RS-422 9-pin using the standard GVG profile, and it monitors channel status alongside the program output. The legacy GVG profile was removed in 2026.2, so older deck templates require review after upgrading.

## Notes

Avid, Newscutter, Media Composer, and NEXIS are trademarks or registered trademarks of Avid Technology, Inc. Other product names and formats mentioned are the property of their respective owners.

<!-- m:ca23b37601 -->
