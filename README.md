<h1 align="center">Smaart - Live Sound Measurement and Analysis on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-06b6d4?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Smaart - dual-channel FFT, real-time spectrum analyzer, impulse response measurement</i></p>

<p align="center"><img src="./assets/cover.png" alt="Smaart on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⬇️ Open the Setup Guide</h2>

<p align="center">
  <a href="https://fangpetrov.github.io/smaart/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Smaart

Smaart is a live sound measurement and analysis application for Windows from Rational Acoustics. It provides dual-channel FFT transfer functions, real-time spectrum monitoring, and impulse response measurement for system engineers tuning PA rigs and monitoring rooms.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 8 GB or more |
| Audio interface | One duplex ASIO or WDM device | Multi-channel ASIO interface with loopback |
| Storage | 500 MB free | 2 GB free SSD |
| Display | 1280x720 | 1920x1080 or higher |

## Recipes

### Recipe 1: Set up a dual-channel transfer function measurement

Configure a reference and measurement input so Smaart can compute a transfer function.

1. Open Options > Audio Devices and select your ASIO driver.
2. Assign the console output (reference) to Input 1 and the measurement mic to Input 2.
3. Click the Transfer Function tab, then set Reference to Input 1 and Measurement to Input 2.
4. Press the green Start button and confirm coherence and magnitude traces appear.

**Gotcha:** If both inputs come from the same device clock but drift apart, coherence collapses; use a shared word clock or ASIO loopback.

### Recipe 2: Capture a room impulse response

Record an impulse response for later RT60 and decay analysis.

1. Open the Impulse Response mode and choose the Signal Generator tab.
2. Select a log sine sweep and set the start and stop frequencies for your system.
3. Route the sweep out through your interface, then press Record to capture the measurement mic return.
4. Save the resulting IR to a .wav file for later review in the IR graph.
​
**Gotcha:** A sweep that starts below the system's usable range adds noise to the IR; set the start frequency near the sub's lower cutoff.

### Recipe 3: Store and recall a reference trace

Save a baseline magnitude curve so you can compare a later measurement against it.

1. With a stable measurement running, right-click the magnitude trace and select Store to create a captured trace.
2. Rename the stored trace in the Traces panel to something like "FOH flat".
3. Adjust the system and let the live trace update.
4. Toggle the stored trace's visibility checkbox to overlay it against the live curve.

**Gotcha:** Stored traces are tied to the current measurement point; recapture if you move the mic or change the reference source.

### Recipe 4: Average a spectrum across a seating area

Reduce position-dependent variance by averaging multiple spectrum captures.

1. Open the RTA or Spectrum view and enable averaging in the display controls.
2. Set the average count (for example 8 or 16) in the Averaging dropdown.
3. Move the mic to each seat position and press Store for each capture.
4. Review the averaged trace in the Spectrum overlay to identify consistent peaks and dips.

**Gotcha:** Averaging smooths narrow comb filtering from a single bad position; if one seat dominates the average, capture it separately.

### Recipe 5: Set delay alignment between mains and subs

Use the delay finder to time-align a sub array to the main hangs.

1. Feed pink noise through both the mains and subs at matched level.
2. Open the Delay Finder and place the reference on the mains channel.
3. Read the suggested delay in milliseconds and apply it in the processor for the subs.
4. Re-measure the crossover region and confirm the combined response is smoother than either alone.

**Gotcha:** Delay finder results shift with mic position; align at the crossover point you actually care about, not at the console.

### Recipe 6: Export a measurement session for a colleague

Bundle your traces and settings so another engineer can review the show file.

1. Save the current session with File > Save As and choose a .smrt session file.
2. Confirm stored traces and calibration files are inside the save folder.
3. Copy the session file plus any referenced .wav impulse responses to a shared drive.
4. Open the session on the target machine and verify audio devices resolve without errors.

**Gotcha:** Device assignments are stored by name, so a session opened on a machine without the same interface will prompt for remapping.

## FAQ

### Can Smaart run without an audio interface?

Yes, you can use the built-in Windows audio devices via WDM, but latency and channel count are limited compared to an ASIO interface.

### How do I calibrate SPL readings in Smaart?

Use a calibrated measurement microphone and a sound level calibrator, then enter the offset in the SPL calibration dialog under Options.

### What file format does Smaart use for impulse responses?

Impulse responses are saved as standard .wav files, which can be loaded into the IR graph or shared with other analysis tools.

### Can I run multiple simultaneous measurements?

Yes, the multi-measurement view lets you run transfer function, spectrum, and impulse response measurements together, subject to your interface channel count.

## Notes

Smaart is a registered trademark of Rational Acoustics LLC. Windows is a trademark of Microsoft Corporation. Feature names and menu paths refer to current Smaart releases and may differ slightly between versions.

<!-- m:7d3c46080e -->

