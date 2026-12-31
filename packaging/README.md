# LabCraft @VERSION@

Open `labcraft` (`labcraft.exe` on Windows). On the start page, choose **The examples** to open your own copy.
In **Project**, double-click [projectile](examples/projectile.lcf) and press **F5**. The ball travels about 82 m.

- On macOS, if a download is quarantined, check its source and follow [Apple's instructions](https://support.apple.com/en-us/102445) for each tool you trust.
- On Linux the window needs `libxkbcommon` and, under X11, `libxkbcommon-x11` (`libxkbcommon-x11-0` on Ubuntu).

## Try the command line

In a terminal in this folder (PowerShell on Windows), check the examples and read a [simulated multimeter](sim/dmm-230V.toml).

```sh
./labcraft-cli check examples
./labcraft-cli run --sim sim/dmm-230V.toml --arg resource=SIM::DMM0 examples check_voltage
```

Alongside the two programs are the examples in `examples/`, instruments in `sim/`, licences and [attributions](ATTRIBUTION.md).

[Run an example](https://github.com/corail-labs/labcraft/blob/@REF@/docs/help/1-install-and-run-an-example.md) ·
[Draw a program](https://github.com/corail-labs/labcraft/blob/@REF@/docs/help/2-draw-your-first-program.md) ·
[Give it a panel](https://github.com/corail-labs/labcraft/blob/@REF@/docs/help/3-give-it-a-panel.md) ·
[Documents](https://github.com/corail-labs/labcraft/tree/@REF@/docs) · [Report a bug](https://github.com/corail-labs/labcraft/issues/new?template=bug.yml)
