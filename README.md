# win10rebar

A tiny mod for the **Native** renderer of VODKA Continued that lets it use
Resizable BAR (D3D12 GPU upload heaps) on **Windows 10**.

Direct3D 12 only offers GPU upload heaps on Windows 11. Windows 10 has the same
feature behind an experimental switch. This mod flips that switch
(`D3D12EnableExperimentalFeatures` with `D3D12GPUUploadHeapsOnUnsupportedOS`)
when `larp.exe` starts, before the game creates its Direct3D 12 device.

The whole mod is one Rust file, [`win10rebar.rs`](win10rebar.rs), about 40 lines.
It contains no game code or data.

## Requirements

- Windows 10 (tested on 22H2, build 19045)
- **Resizable BAR enabled in the motherboard firmware.** Check with
  `nvidia-smi -q -d MEMORY`: BAR1 Total must be about your VRAM size, not 256 MiB.
- **Windows Developer Mode on** (Settings > Update & Security > For developers).
  Without it Windows refuses experimental features.
- VODKA Continued with Renderer = Native, and its Resizable BAR setting on.

## Install

1. Download `win10rebar.dll` from the [Releases](../../releases) page, or build it yourself.
2. Put it in the `mods` folder next to `vodka-continued.exe`.
3. Start the game. `launcher.log` should show `mod loaded mod_name=win10rebar`.

To remove it, delete the DLL or rename it to `win10rebar.dll.disabled`.

## Check that it worked

- The mod writes `%TEMP%\win10rebar.log`:
  `EnableExperimentalFeatures 0x00000000` means Windows accepted the request.
  `0xfffffffd` means Direct3D 12 was already loaded, so the mod did nothing;
  `0xffffffff` / `0xfffffffe` mean `d3d12.dll` or the function was not found.
  Any other value is the error code Windows returned.
- In `%APPDATA%\app.skuza.vodka\logs\launcher.log` look for
  `PC renderer: Resizable BAR is used can=true wanted=true`.

## Results so far

On Windows 10 22H2 (19045), RTX A4000 16 GB, driver 621.47, BAR1 16384 MiB,
the log shows `Resizable BAR is used can=true wanted=true` with the mod loaded.

Not measured yet: the same machine without the mod, and fps before and after.
Reports from other Windows 10 machines are welcome in the Issues.

## Build

With the Rust toolchain for `x86_64-pc-windows-msvc`:

```
rustc -O --edition 2021 -C strip=symbols -o win10rebar.dll win10rebar.rs
```

## Notes

- The mod only acts inside `larp.exe`; loaded by any other program it does nothing.
- It loads `d3d12.dll` from System32 only.
- This is an unofficial mod, not affiliated with VODKA, VODKA Continued,
  Rockstar Games or Take-Two Interactive.

## License

MIT, see [LICENSE](LICENSE).
