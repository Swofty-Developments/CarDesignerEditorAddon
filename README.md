# Car Designer

An F1 25 addon for [Swofty Launcher](https://launcher.swofty.net) for designing your own car.

[Download the latest build](https://github.com/Swofty-Developments/CarDesignerEditorAddon/releases/latest/download/swofty.car-designer.swoftyaddon) and drop it on the launcher window.

| Path | What it is |
|---|---|
| `swofty.json` | The addon manifest. |
| `src/main.rs` | Answers the launcher's requests. |
| `src/designer.rs` | The Car Designer page. |
| `src/host.rs` | Talks to the launcher over stdin and stdout. |
| `.github/workflows/release.yml` | Builds and releases the addon. |

The protocol is in the [launcher plugin docs](https://launcher.swofty.net/reference/addons/launcher-api).

## Build

```sh
cargo build --release
mkdir -p bin
cp target/release/car-designer bin/
swofty addons install .
swofty addons enable swofty.car-designer
```

On Windows, copy `target/release/car-designer.exe`.

## Releases

Every push to `main` publishes a GitHub release with the `.swoftyaddon` attached. Pull requests build the addon without releasing it.

The version is the major and minor version in `swofty.json` followed by the build number.

If the addon ships more files, add them to the `Pack the addon` step.
