# EH3D-SUITE-LAUNCHER: status

## Current state

EH3D-SUITE-LAUNCHER is a working program on a computer: a library (`eh3d_suite_launcher`), a command line (`eh3d-launcher`) and a window (`eh3d-launcher-gui`, built with `--features gui`). It reads the manifests of the repositories, starts programs with a project and keeps the projects, and a seeded campaign of crashes checks that the restart policy holds. The suite of tests runs on Windows and Linux in the CI. The window has not been looked at on a screen, and no real workshop has used it.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 30 requirements: 22 implemented, 4 prototype, 4 planned and 0 validated. By progress: 22 done, 4 partial, 0 pending and 4 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* How the machines of the workshop should be discovered on the network and what the launcher shows about them.
* Whether the launcher should call the updater from its window.
* Whether the working file of a project should be the `.eh3d` archive itself instead of a list that is packed into one.

## What it needs from other repositories

* The `eh3d.project.json` manifest of every program of the suite, to know what exists.
* The updater of the suite, for the call from the window.
* A workshop with the programs built, for the only validation that counts.

## Known technical debt and omitted tests

* The window is written and its logic is tested, but it has not been looked at on a screen.
* The `.eh3dlist` is a JSON file that points at the files; `pack` makes the archive that contains them and `unpack` writes them out, and the programs of the suite do not start from the archive yet.
* Tests that need a workshop or a screen are not written: the register names each as `planned:` with the test that will show it.
