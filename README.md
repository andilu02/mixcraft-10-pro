<h1 align="center">Mixcraft 10 Pro - Multitrack DAW and Loop Studio for Windows 10/11</h1>

<p align="center"><i>Mixcraft 10 Pro is a Windows multitrack recording, MIDI, and loop-based production environment used by home studio producers, podcasters, and songwriters. This page covers requirements, configuration paths, render engine behavior, keyboard shortcuts, command-line flags, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Mixcraft 10 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://andilu02.github.io/mixcraft-10-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mixcraft 10 Pro pairs a multitrack timeline with a loop library, virtual instrument rack, and built-in effects chain to record and arrange audio and MIDI in one window. The notes below describe the current Pro build for Windows 10/11 and its operational behavior.

### What It Does

Records up to 32 simultaneous audio tracks, imports and edits MIDI, timestretches loops to project tempo, and renders mixes through either a 32-bit or 64-bit audio engine. Vocal tuning, clip automation, and effect parameter automation are handled inline on the timeline.

### Who It Is For

Home studio producers tracking vocals and guitars, podcast editors assembling multi-segment shows, and songwriters sketching arrangements from the bundled loop library. It suits users who want native Windows audio plus MIDI without a separate host.

### What Ships in the Build

The Pro installer includes the multitrack engine, the loop library cache, a virtual instrument bundle (piano, drums, synths, organ), an effects pack (EQ, compressor, reverb, delay, amp sim), and the Melodyne-style pitch editor. VST2 and VST3 plug-in scanning is enabled on first launch.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 16 GB |
| Display | 1280x768, 100% scaling | 1920x1080, 125% scaling |
| Storage | 10 GB free (SSD) | 60 GB free SSD for loop library and projects |
| Audio interface | WASAPI shared mode | ASIO 2.0 driver with 128-sample buffer |

## Key Features

* **Multitrack Recording** , captures up to 32 audio inputs simultaneously with per-track punch and loop recording.
* **MIDI Editing** , edits piano-roll notes, CC lanes, and velocity with quantize and groove templates.
* **Loop Library** , stretches and pitches bundled and user loops to project tempo in real time.
* **Virtual Instrument Rack** , loads bundled and VST3 instruments on instrument tracks with per-slot routing.
* **Effects Chain** , inserts up to 8 native or third-party effects per track and 4 on the master bus.
* **Pitch and Vocal Editor** , corrects note pitch and timing on monophonic audio clips non-destructively.
* **Mixdown Engine** , renders stems or full mixes to WAV, FLAC, MP3, or OGG at up to 96 kHz.
* **Automation Lanes** , records volume, pan, effect, and tempo automation as editable breakpoint envelopes.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Acoustica\Mixcraft` | Per-user settings, recent projects, and UI layout |
| `%APPDATA%\Acoustica\Mixcraft\Preferences.ini` | Engine, audio device, and render preferences |
| `%LOCALAPPDATA%\Acoustica\Mixcraft\Cache` | Loop library waveform cache and thumbnail store |
| `%LOCALAPPDATA%\Acoustica\Mixcraft\Logs` | Engine, plug-in scan, and crash logs |
| `%PROGRAMDATA%\Acoustica\Mixcraft` | Shared plug-in database and machine-wide defaults |
| `%USERPROFILE%\Music\Mixcraft Projects` | Default project and rendered mix output folder |

| Setting | Default | Notes |
|---------|---------|-------|
| Audio driver mode | WASAPI | Switch to ASIO for lower latency with interfaces |
| Buffer size | 256 samples | 64 to 128 for tracking, 512+ for mixing |
| Sample rate | 44100 Hz | Project-bound; set to 48000 Hz for video work |
| Plug-in scan on startup | On | Disable after first scan to shorten launch |
| Auto-save interval | 5 minutes | Range 1 to 30 minutes |
| Update channel | Stable | Switch to Beta in Preferences > Updates |
| Log verbosity | Info | Set to Debug when reporting engine faults |

## Engine Comparison

| Engine | Max tracks | Render bit depth | Latency (128 buffer, ASIO) | When to pick |
|--------|-----------|------------------|----------------------------|--------------|
| 64-bit ASIO | 32 | 32-bit float | ~5.3 ms | Tracking and mixing on a dedicated interface |
| 64-bit WASAPI | 32 | 32-bit float | ~11 ms | No ASIO driver, onboard audio only |
| 32-bit ASIO | 16 | 24-bit | ~6.1 ms | Legacy 32-bit VST2 plug-ins only |
| WASAPI exclusive | 32 | 32-bit float | ~8 ms | Reduced glitching under heavy system load |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Play / Stop | Space |
| Record arm toggle | R |
| Start recording | Ctrl+R |
| Split clip at playhead | S |
| Toggle loop playback | L |
| Undo / Redo | Ctrl+Z / Ctrl+Y |
| Open Mixdown dialog | Ctrl+Shift+M |
| Snap toggle | Ctrl+G |
| Add audio track | Ctrl+T |
| Solo selected track | Shift+S |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `/project` | path | Open a specific `.mx10` project on launch |
| `/render` | path | Render the project to the given output file |
| `/format` | wav, flac, mp3, ogg | Set mixdown container format |
| `/samplerate` | 44100, 48000, 96000 | Override project sample rate for render |
| `/bitdepth` | 16, 24, 32 | Set render bit depth |
| `/stems` | none | Render per-track stems instead of a full mix |
| `/nosplash` | none | Skip the splash screen for scripted launches |
| `/safe` | none | Start with plug-ins disabled for troubleshooting |

```bash
Mixcraft10.exe /nosplash /project "C:\Music\Session.mx10" /render "C:\Music\out.wav" /format wav /bitdepth 24
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success, render or launch completed |
| 2 | Project file not found or unreadable |
| 3 | Audio device failed to initialize |
| 4 | Render aborted (disk full or path denied) |

## Troubleshooting

### No Audio on Playback

Project loads and meters move but the speakers stay silent.

1. Open Preferences > Audio and confirm the correct output device is selected.
2. Verify the Audio driver mode (WASAPI vs ASIO) matches your interface.
3. Check the master bus fader and any soloed tracks on the mixer.
4. Reset the buffer size and restart the audio engine from Preferences.

### Crackling or Dropouts During Recording

Audio glitches appear under load, especially with many effects active.

1. Switch driver mode to ASIO if an interface with an ASIO driver is present.
2. Raise the buffer size to 256 or 512 samples in Preferences > Audio.
3. Freeze tracks with heavy plug-in chains before tracking new parts.
4. Disable plug-in scan on startup and close background applications.

### Plug-in Missing After Update

A previously working VST3 no longer appears in the instrument or effect picker.

1. Open Preferences > Plug-Ins and run a full re-scan.
2. Confirm the plug-in path is still listed under VST3 folders.
3. Check `%PROGRAMDATA%\Acoustica\Mixcraft` for a stale plug-in database entry.
4. Restart in `/safe` mode, re-scan, and exit to rebuild the cache.

### Project Will Not Open

Double-clicking a `.mx10` file shows an error or hangs on load.

1. Launch Mixcraft with `/safe` to rule out a crashing plug-in.
2. Check `%LOCALAPPDATA%\Acoustica\Mixcraft\Logs` for the last error entry.
3. Open a recent auto-save from `%APPDATA%\Acoustica\Mixcraft`.
4. Verify the project drive is connected if media is stored externally.

## FAQ

### Can I move a project to a different Windows machine?

Yes. Use File > Copy Project Media to a folder to collect all referenced audio and loops, then copy that folder and the `.mx10` file. The Pro license allows installation on your own machines under the Acoustica agreement.

### Does Mixcraft 10 Pro support third-party VST3 instruments?

It loads VST3 and legacy VST2 plug-ins on both instrument and effect slots. Scanning happens at first launch and can be re-run from Preferences > Plug-Ins, with 32-bit and 64-bit hosts bridged separately.

### Can stem renders be produced without opening the GUI?

Yes. The `/render` and `/stems` flags allow headless mixdown from a batch script or scheduled task. Exit codes 2 through 4 report project, audio device, and render failures so scripts can branch on them.

## Notes

Mixcraft and Acoustica are trademarks of Acoustica, Inc. Windows is a trademark of Microsoft Corporation. This page documents the Pro build for Windows 10/11 and is not affiliated with or endorsed by Acoustica. Feature availability follows the installed version.