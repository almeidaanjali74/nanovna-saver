<h1 align="center">Nanovna Saver - NanoVNA Sweep Plotting and Antenna Analysis for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Nanovna Saver - antenna analyzer software, SWR plots, S11 S21 charts, NanoVNA serial tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nanovna Saver on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Click to Install</h2>

<p align="center">
  <a href="https://almeidaanjali74.github.io/nanovna-saver/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Nanovna Saver

Nanovna Saver is a desktop application for Windows that connects to a NanoVNA over a serial port and displays swept frequency measurements as live charts. It is developed as an open-source project by the NanoVNA community and is used for antenna and RF analysis.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | Any DirectX 11 capable adapter | Dedicated GPU for large sweep counts |
| Storage | 200 MB free | 1 GB free for saved sweep data |
| Connectivity | USB 2.0 port and NanoVNA serial driver | USB 3.0 port with a known-good data cable |

## Recipes

### Recipe 1: Connect a NanoVNA and capture a first sweep

Get a live trace on screen from a freshly plugged-in device.

1. Plug the NanoVNA into a USB port and confirm it appears under Ports in Device Manager.
2. Open Nanovna Saver, click the Serial port dropdown, and select the COM port assigned to the device.
3. Set Start and Stop frequency in the Sweep control and click Connect.
4. Wait for the progress bar to finish and confirm the trace appears in the main chart.

**Gotcha:** A charge-only USB cable will enumerate the port but return no sweep data, so swap cables before troubleshooting anything else.

### Recipe 2: Measure antenna SWR across a band

Plot VSWR over a ham band and find the resonant point.

1. Click the Display tab and enable the SWR trace.
2. Enter the band edges (for example 14.000 to 14.350 MHz) in Start and Stop.
3. Set Segments high enough for smooth resolution, then click Sweep once.
4. Read the minimum SWR marker position and note the frequency at the cursor.

**Gotcha:** Too few segments produce a jagged SWR curve that hides the true minimum, so raise the segment count before trusting the dip.

### Recipe 3: Save and reload a sweep as a Touchstone file

Keep a measurement on disk and reopen it later for comparison.

1. Run the sweep you want to archive.
2. Open File, then Save, and choose the .s1p or .s2p Touchstone format.
3. Name the file with the band and date and click Save.
4. To revisit it, use File, then Load, and pick the saved file.

**Gotcha:** Loading a file replaces the active trace rather than adding a reference, so capture the current plot as an image first if you need both.
​
### Recipe 4: Calibrate with a short, open, and load kit

Remove cable and connector error from the measurement.

1. Connect the calibration standards to the reference plane you will measure at.
2. Open the Calibration dialog and run the SHORT step, then OPEN, then LOAD, confirming each.
3. Attach the thru standard if you are calibrating a two-port setup and complete that step.
4. Click Apply or Save to store the calibration and re-run the sweep.

**Gotcha:** Moving the cable or adapter after calibration invalidates it, so recalibrate whenever the physical setup changes.

### Recipe 5: Export a chart image for a report

Produce a PNG of the current plot for documentation.

1. Arrange the visible traces and markers how you want them shown.
2. Open File, then Export, and select the image or screenshot option.
3. Choose PNG, set the destination folder, and confirm.
4. Open the saved image to verify axis labels and marker callouts are legible.

**Gotcha:** Markers and annotations only appear in the export if their display is enabled in the chart controls, so check trace visibility before exporting.

### Recipe 6: Log a continuous sweep to compare before and after tuning

Record repeated sweeps while adjusting an antenna.

1. Connect and set the frequency range for the band under test.
2. Enable continuous or repeated sweeping in the Sweep controls.
3. Adjust the antenna while watching the trace move on screen.
4. Save the final sweep to a Touchstone file and export a chart image for the record.

**Gotcha:** Continuous sweeping at high segment counts can saturate the serial link and stall the display, so lower segments while tuning and raise them for the final capture.

## FAQ

### Why does Nanovna Saver show "cannot open port" on connect?

Another program, such as a terminal or a second copy of Nanovna Saver, is usually holding the COM port. Close it, replug the device, and connect again.

### Can I overlay two sweeps from different sessions?

Yes, use File then Load to bring in a saved Touchstone file and display it alongside a live trace, which is how before-and-after comparisons are typically made.

### Which NanoVNA models and firmware work with the serial connection?

The application targets the NanoVNA family over its serial protocol. Confirm your firmware reports a compatible command set, since very old or heavily modified firmware can break the handshake.

### How do I change the frequency units shown on the axes?
​
Use the display or chart settings to switch between Hz, kHz, and MHz, and the axis labels update on the next sweep.

## Notes

Nanovna Saver is an open-source project maintained by the NanoVNA community and is not affiliated with the NanoVNA hardware vendors. NanoVNA is a product name of its respective manufacturers, and Windows is a trademark of Microsoft Corporation.

<!-- m:24550a2a54 -->

