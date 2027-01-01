# EH3D-SUITE-LAUNCHER: status

## Current state

EH3D-SUITE-LAUNCHER is a working program on a computer: a library (`eh3d_suite_launcher`), a command line (`eh3d-launcher`) and a window (`eh3d-launcher-gui`, built with `--features gui`). It reads the manifests of the repositories, starts programs with a project and keeps the projects (an archive `.eh3d` with its files, with a history and the recent ones), asks for the published versions when told to and installs them after checking the signed record of the release, prepares the manufacture of a `.eh3d` project with no server (branches, signed package by profile, signature and results), and a seeded campaign of crashes checks that the restart policy holds. The suite of tests runs on Windows and Linux in the CI. The window has not been looked at on a screen, and no real workshop has used it.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 42 requirements: 36 implemented, 3 prototype, 3 planned and 0 validated. By progress: 36 done, 3 partial, 0 pending and 3 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* How the machines of the workshop should be discovered on the network and what the launcher shows about them.
* Whether the programs of the suite work with a project archive with no folder beside it.

## What it needs from other repositories

* The `eh3d.project.json` manifest of every program of the suite, to know what exists.
* The updater of the suite installed on the computer, for the call from the window to be tried for real.
* A workshop with the programs built, for the only validation that counts.

## Known technical debt and omitted tests

* The window is written and its logic is tested, but it has not been looked at on a screen.
* The installation from the releases has been tried only against a server of the tests, never with a published release.
* An archive project is worked on in the folder beside it, and a change made there reaches the archive only with `save` (or through the window or `add-layer` and `remove-layer`). No other program of the suite has been tried with an archive written by the launcher.
* Tests that need a workshop or a screen are not written: the register names each as `planned:` with the test that will show it.
