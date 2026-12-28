# AV2 (Experimental) FFmpeg build

These two patches are for an isolated test build. They implement a small subset of the [AOMedia MP4 working draft](https://github.com/AOMediaCodec/av2-isobmff/tree/5e2d7a346571ab0474b4a8a72ceb4d7378e876a2). The build targets single-layer 8-bit 4:2:0 SDR from SVT-AV2 v0.1 with low delay, sequence ID 0, profile 0 and level indices 0, 4 or 6. Other streams can fail. The MP4 sample entry is `au02`. Future players may use different bindings. Keep the original and the matching tools. Use trusted test files.

## Build on Apple silicon

Start from the AV1Converter repository root with Git, CMake, a C/C++ toolchain, Make and pkg-config available. Use a fresh directory without spaces and retain it while using these binaries. The commands leave the system FFmpeg untouched.

```bash
set -e
patches="$PWD/packaging/av2"
prefix=$(mktemp -d /private/tmp/av2-build.XXXXXXXX)
cd "$prefix"
git clone --depth 1 --branch v0.1 https://github.com/AOMediaCodec/SVT-AV2.git svt
git clone --depth 1 --branch v1.0.0 https://github.com/AOMediaCodec/avm.git avm
git clone --depth 1 --branch n9.0 https://github.com/FFmpeg/FFmpeg.git ffmpeg
cmake -S svt -B svt-build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" \
  -DBUILD_SHARED_LIBS=ON -DBUILD_TESTING=OFF \
  -DCMAKE_INSTALL_RPATH="$prefix/lib" -DCMAKE_INSTALL_NAME_DIR="$prefix/lib"
cmake --build svt-build -j8
cmake --install svt-build
cmake -S avm -B avm-build -DCMAKE_BUILD_TYPE=Release -DCONFIG_AV2_ENCODER=0 \
  -DENABLE_TESTS=0 -DENABLE_DOCS=0 -DENABLE_TOOLS=0
cmake --build avm-build --target avmdec -j8
cd ffmpeg
for patch in "$prefix"/svt/ffmpeg_plugin/n9.0/*.patch; do git apply "$patch"; done
git apply "$patches/06a-avm.patch" "$patches/06b-mp4.patch"
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig:${PKG_CONFIG_PATH:-}"
./configure --prefix="$prefix" --disable-doc --disable-ffplay --enable-gpl \
  --enable-libsvtav2 --enable-libavm \
  --extra-cflags="-I$prefix/avm -I$prefix/avm-build" --extra-ldflags="-L$prefix/avm-build"
make -j8 ffmpeg ffprobe
export PATH="$prefix/ffmpeg:$PATH"
```

Add `--enable-libopus` to configure if pkg-config finds Opus and you want to convert audio. Add `--enable-libvmaf` if it finds libvmaf and you want VMAF scores. This minimal build omits other optional libraries, including SVT-AV1. Use a separate shell for this experiment. Temporary directories may be cleaned after a restart.

Return to the repository root in that shell. Run `cargo test av2_real_movie -- --nocapture` and check for a real encode. A skip means the build is unavailable. Restart the daemon from the same shell with `av1converter --restart` when no conversions are running. Confirm the MP4 row in **Settings → Dependencies**. Restore your regular PATH and restart the daemon when done.
