# LogViewer

Small desktop viewer for step-based simulator debug logs, written in Rust using
`eframe` and `egui_plot`.

## Run

```sh
cargo run --release
cargo run --release -- path/to/log.txt
cargo run --release -- examples/demo.log
```

Open a recording by entering its path or dragging a file into the application
window. On Windows, build with `cargo build --release` and run
`target/release/logview.exe`. No special terminal is needed. A graphics driver
supported by eframe's default renderer is required.

## Features

- In-memory parser for complete `BEGIN STEP` / `END STEP` blocks.
- Scalar and numeric vector signals discovered automatically from the recording.
- Dedicated five-channel servo chart with individually selectable channels.
- Searchable signal selection and multiple simultaneous charts.
- Shared step window with adjustable width and previous/next navigation.
- Linked horizontal plot cursor; Y scale fitted to the visible data.
- Real gaps for missing/non-finite values instead of artificial zero samples.
- Background file loading with errors shown in the GUI.

Navigation uses the shared timeline controls rather than independent mouse-wheel
zoom or panning on each chart. All charts therefore display the same steps.
Incomplete blocks are discarded; non-numeric diagnostic messages are ignored.
The parser assumes the supplied log prefix (`[: ]`) and servo record format
(`manual ... - left_servo: ..., ...`).

## Structure

- `data_types.rs` — recording, signals and typed servo values.
- `parser/` — isolated stream parser, no GUI dependencies.
- `app.rs` — document lifecycle, background file loading and panels.
- `ui/list.rs` — searchable multi-selection.
- `ui/timeline.rs` — shared step range and navigation.
- `ui/chart.rs` — shared plot rendering and missing-sample handling.
