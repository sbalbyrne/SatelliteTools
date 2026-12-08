# Satellite Tools
For the RMIT Satellite Club predominantly.

Has functions to write a cluster of GMAT script files (which can be run individually or coordinated through Makefiles).

In development currently is a tool to write SPAD (Solar Pressure and Atmospheric Drag?) files that can be used by GMAT,
for better propagation (considering the satellite in question).

"Roadmap" for 0.2.0:
- [ ] Implement Raycast and Raytrace functions
    - [ ] For Solar Radiation Pressure
    - [ ] For Atmospheric Drag
- [ ] Modify to use REPL-style system

## Required Software
- GMAT
  - Required for running GMAT scripts
- Make (Makefile)
  - Optionally required for automating GMAT script execution

## Literature used
The theory behind this is relatively easy to understand on a surface level to just implement this.
- AAS 20-481
- NASA CR-193394
- LMSC-448514
- NASA SP-8058