# Publishing a Windows release

For the first release, use the current package version, `0.1.0`. For later releases, update the package version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, and commit both files with your changes.

Push the release commit to `main` and wait for **Windows build** to pass. From that same commit, run these commands with the matching version.

```powershell
git tag -a v0.1.0 -m "Segue v0.1.0"
git push origin v0.1.0
```

Pushing a `vMAJOR.MINOR.PATCH` tag starts [Publish Windows release](../.github/workflows/release.yml). It checks the version, runs tests, builds the optimized Windows x64 app, and publishes a GitHub Release with generated notes and an unsigned `Segue.exe`. Publication is automatic. Check the Actions tab for progress and the Releases page for the download.
