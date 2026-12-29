# Disc ripping

Pick **Rip DVD / Blu-ray** on the home menu to import titles from a disc. The daemon extracts each selected title to a staging directory, then analyzes it and waits for you to confirm its tracks. It can start ripping the next title while the previous one is waiting or encoding.

Besides a physical drive, a disc folder (`VIDEO_TS` / `BDMV`) or an `.iso` image can be opened. Titles shorter than 60 seconds are hidden, and output is named `<disc label>_t<NN>` plus the configured suffix.

## MakeMKV

Ripping needs **MakeMKV**, which is not bundled:

| Platform | What to install | Where `makemkvcon` ends up |
|---|---|---|
| macOS | The `.dmg` from [makemkv.com](https://www.makemkv.com/) | Inside the app bundle, at `/Applications/MakeMKV.app/Contents/MacOS/makemkvcon`. The GUI never has to be opened. |
| Linux | `makemkv-oss` + `makemkv-bin` from source, or a distro package (AUR `makemkv`, the Ubuntu PPA) | On `PATH`. The GUI is optional: `./configure --disable-gui` skips Qt entirely. Your user must be in the `cdrom` group. |
| Windows | The installer from makemkv.com | `C:\Program Files (x86)\MakeMKV\`, or `C:\Program Files\MakeMKV\` (both are searched) |

Set `makemkvcon_path` under `[disc]` if it lives somewhere else. A Flatpak install, for instance, needs a small wrapper script since it is run through `flatpak run`. The path must name a file called `makemkvcon` or `makemkvcon64` (with or without `.exe`), so name the wrapper `makemkvcon`.

DVD decryption is free permanently. Blu-ray needs a purchased MakeMKV licence or the free beta key, and **that key expires every couple of months**: refresh it in MakeMKV when the app reports it as expired. That expiry is MakeMKV's, not this tool's.

## Staging and output

- An existing output directory must be configured before a rip can start. A disc job cannot write next to its source (the staging directory), so disc jobs write there even when `same_directory` is on.
- Set `staging_directory` to a drive with room for all the titles you select. Several rips can accumulate if encoding is slower than extraction or titles are waiting for track confirmation. A single Blu-ray title can take 100 GB or more. If you use the same drive for output, allow space for the converted files too.
- The staging file is deleted once its encode succeeds. It is kept when the encode fails, scores under the VMAF threshold, or its VMAF check cannot run. With `vmaf_enabled = false` nothing judges the output, so a finished encode deletes the rip: leave verification on for a disc you cannot rip again.
- Disc titles are encoded to AV1 only. With [experimental H.266](usage.md#experimental-h266--vvc) or [AV2 (Experimental)](usage.md#av2-experimental) selected, rips are refused. Neither can be selected while a title is being ripped or waits to be encoded.
- Closing the TUI leaves active rips and queued titles with the daemon. The daemon checks for abandoned staging directories on startup and after each disc run. Only the folders AV1Converter created for a rip are removed; anything else in the staging directory is left alone.

## Cropping and deinterlacing

DVD titles are often interlaced or telecined, and films on disc often carry black bars. Turn on `crop`, `deinterlace` and `inverse_telecine` in the `[video]` settings to handle them. With `disc_rips_only` on, they apply only to ripped titles and not to files you add yourself. See [Cropping and deinterlacing](usage.md#cropping-and-deinterlacing).

A staged rip is not your source file, so it is deleted after a passing VMAF score whether or not the picture was cropped or deinterlaced or the title carries HDR10+. `delete_processed_source` and `delete_hdr10plus_source` apply only to files you added yourself.

## Known limitation: Dolby Vision profile 7 (UHD Blu-ray)

MakeMKV extracts profile 7 discs with the Dolby Vision enhancement layer as a *separate* MKV track, and FFmpeg will not recombine it. Those discs encode from the HDR10 base layer, and the EL/RPU track shows up as a stray stream on the track screen. This is a MakeMKV/FFmpeg limitation, not a bug in the conversion.
