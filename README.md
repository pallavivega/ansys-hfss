<h1 align="center">Ansys Hfss - 3D Electromagnetic Simulation Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Ansys Hfss - 3D EM simulation, S-parameter extraction, antenna modeling, full-wave analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ansys Hfss on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Open the Setup Guide</h2>

<p align="center">
  <a href="https://pallavivega.github.io/ansys-hfss/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ansys Hfss

Ansys HFSS is a 3D full-wave electromagnetic field simulator from Ansys, built for high-frequency component design such as antennas, RF boards, waveguides, and filters. It solves Maxwell's equations with the finite element method to produce S-parameters, radiation patterns, and field plots.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (1909+) | Windows 11 64-bit |
| CPU | Quad-core x86-64, SSE2 | 8+ cores, high clock speed |
| RAM | 16 GB | 64 GB or more for large meshes |
| GPU | DirectX 11 capable, 2 GB VRAM | 8 GB VRAM for 3D modeler rendering |
| Storage | 50 GB free SSD space | 500 GB NVMe SSD for project and solution data |
| Solver | 4 GB free RAM per core for direct solves | Distributed solve across nodes or MPI local |

## Recipes

### Recipe 1: Extract S-parameters from a microstrip filter

Set up a two-port sweep and read insertion and return loss.

1. Draw the filter geometry in Modeler, assign copper and substrate materials from the Materials library.
2. Add Wave Port excitations at both ends on the reference planes.
3. In Analysis, add a Setup with a frequency sweep from 1 to 6 GHz, then Add Frequency Sweep.
4. Right-click Results, create Modal S-Parameters, and plot S11 and S21 in dB.
​
**Gotcha:** Wave port size must cover the full field, not just the trace width, or higher-order modes truncate the port and distort S21.

### Recipe 2: Model a patch antenna and get its radiation pattern

Build a resonant patch and inspect gain and beam direction.

1. Create the patch, ground plane, and substrate with the Modeler primitives, set a finite ground size.
2. Assign a Radiation boundary box at least a quarter wavelength from all metal.
3. Add a lumped or wave port feed, set up a single frequency solve at the design frequency.
4. Insert a Far Fields setup with an infinite sphere, then plot the 3D gain pattern.

**Gotcha:** A Radiation boundary placed too close to radiating edges reflects energy back and lowers computed gain; keep spacing generous.

### Recipe 3: Run a parametric sweep over substrate thickness

See how resonant frequency shifts with material thickness.
​
1. Set the substrate height as a design variable in the project variables list.
2. Add an Optimetrics Parametric Sweep and step the variable across three or more values.
3. Enable "Clone mesh" or a mesh reuse setting to keep solve time manageable.
4. Review the output variables over the sweep and plot S11 minima per step.

**Gotcha:** If the sweep changes the geometry enough to invalidate the mesh, the solver remeshes; lock a mesh only when the geometry barely changes.

### Recipe 4: Diagnose a non-converging adaptive solve

Find out why an adaptive pass keeps refining without meeting the delta S.

1. Open the Solution Data dialog and check the Convergence tab for the delta S trend per pass.
2. Inspect the mesh near sharp corners, thin gaps, and port edges for oversized elements.
3. Add a Length-Based or Local Mesh Operation to refine the problem region.
4. Increase maximum passes or loosen the target delta S only after the mesh is validated.

**Gotcha:** A target delta S set to 0.001 with a small maximum pass count often halts early; converge the mesh before tightening the target.

### Recipe 5: Export a Touchstone file for circuit simulation

Hand off solved S-parameters to a circuit or system tool.

1. After the sweep completes, right-click Results and choose Solution Data.
2. Select the Matrix Data tab, then Export to a .s2p or .sNp file.
3. Confirm port order and reference impedance mapping before saving.
4. Import the Touchstone into your circuit simulator and verify against the HFSS plot.

**Gotcha:** Port numbering in the export list does not always match the port creation order, so check the S11 and S22 mapping before trusting the file.

### Recipe 6: Set up an HPC distributed solve on Windows

Use multiple cores or a cluster to shorten a long sweep.

1. Open Tools > Options > HPC and Analysis Options, choose the Solve tab.
2. Select the core count or Distributed solve mode and match the license pool limits.
3. Apply the setting to the design, then re-run the analysis from the Project Manager.
4. Check the Solve Log for the assigned task count and memory per task.
​
**Gotcha:** Distributed solve needs the right solver license count and matching MPI configuration, or jobs queue and time out silently.

## FAQ

### How do I move an HFSS project between machines?

Use File > Save As and copy the entire project folder including the .aedtresults directory. Copy the source .aedt file and all solution data together, then reopen on the new machine and re-link if paths differ.

### Why does my adaptive solve stall at an early pass?

Usually an over-coarse initial mesh on sharp features or a wave port too narrow for the mode. Add local mesh refinement near the problem region and confirm port dimensions before re-running.

### Can I run HFSS sweeps in batch without the GUI?

Yes. Use the command line runner with a saved project and a run script, or schedule solves through the Ansys job management tools. Ensure license variables are set in the environment before launching.

### How are design variables shared across designs?

Design variables live in the project variable list and can be referenced by multiple designs. To reuse them across projects, save a variable set and import it via the project variables dialog.
​
## Notes

Ansys and HFSS are trademarks of Ansys, Inc. This page is an independent reference for Windows users and is not affiliated with or endorsed by Ansys. Feature names, menus, and dialogs reflect recent releases and may vary by version.

<!-- m:7a23275fa8 -->

