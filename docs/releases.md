# Publishing a Windows release

For the first release, use the current package version, `0.1.0`. For later releases, update the package version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, and commit both files with your changes.

Push the release commit to `main` and wait for **Windows build** to pass. From that same commit, run these commands with the matching version.

```powershell
git tag -a v0.1.0 -m "Segue v0.1.0"
git push origin v0.1.0
```

Each push starts one [Windows build](../.github/workflows/build.yml) run. Branches and other tags build and test in debug mode. For a `vMAJOR.MINOR.PATCH` tag, the build job checks the package version, builds the optimized Windows x64 app, and runs tests in release mode.

Once the build job passes, the release job publishes that same executable as an unsigned `Segue.exe` with generated release notes. Check the Actions tab for progress and the Releases page for the download.
