#!/bin/bash
# W6-E: ImageMagick bridge gate over the published conformance fixtures.
# Bridge argv (the W6-C shape): <rgba8.mnfx> <gray16.mnfx> <rgb16.mnfx>.
# Exact-sample legs (import -> export -> memcmp), a real thumbnail op,
# PNG export cross-checked at the PIL byte level against the PAM source,
# and the hostile leg (rc == 1, never a signal).
#
# W8-B4 consumer mode: MNFX_CONSUMER_ROOT=<extracted archive dir> links
# the bridge against the DOWNLOADED library only — no cargo, no engine
# tree, no build tree. In that mode fixtures come from W6E_FIXTURES
# (default /tmp/w6e/fixtures); the producer regenerates them.
set -e
cd "$(dirname "$0")/../.."
if [ -n "${MNFX_CONSUMER_ROOT:-}" ]; then
  [ -d "$MNFX_CONSUMER_ROOT/lib" ] || { echo "MNFX_CONSUMER_ROOT has no lib/"; exit 2; }
  D="${W6E_FIXTURES:-/tmp/w6e/fixtures}"
  INCL="$MNFX_CONSUMER_ROOT/include"
  LIBDIR="$MNFX_CONSUMER_ROOT/lib"
else
  command -v cargo >/dev/null 2>&1 || \
    export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
  D=/tmp/w6e/fixtures
  MNFX_WRITE_FIXTURES=$D cargo test -q -p manifold-frame --test w6e_conformance fixtures_write >/dev/null
  cargo build -q -p manifold-frame-capi --release
  INCL=capi/include
  LIBDIR="$PWD/target/release"
fi
mkdir -p /tmp/w6e   # consumer jobs have no producer fixture dump; the bridge output dir must exist
# W9-A1b diagnostics: make the magick include resolution loud — one
# line of pkg-config truth + the actual header locations on THIS host.
echo "B4.4 diag: pkg-config --exists MagickCore rc=$(pkg-config --exists MagickCore; echo $?)"
echo "B4.4 diag: cflags=[$(pkg-config --cflags MagickCore 2>&1)]"
echo "B4.4 diag: pcfile=$(pkg-config --variable=pcfiledir MagickCore 2>&1)"
echo "B4.4 diag: include scan:"
echo "B4.4 diag: dpkg magick pkgs: $(dpkg -l 2>/dev/null | awk '/magick/ {print $2, $3}' | tr '\n' ';')"
for pkg in libmagickcore-6-headers libmagickcore-6.q16-dev libmagickcore-dev; do
  echo "B4.4 diag: $pkg: $(dpkg -L "$pkg" 2>/dev/null | grep -c "\.h$") .h files; MagickCore.h paths: $(dpkg -L "$pkg" 2>/dev/null | grep "MagickCore.h$" | tr '\n' ' ')"
done
echo "B4.4 diag: include roots: $(ls -d /usr/include/ImageMagick* 2>&1)"
echo "B4.4 diag: cflags-only-I=[$(pkg-config --cflags-only-I MagickCore 2>&1)] rc=$?"
ls /usr/include/ImageMagick-6/MagickCore/MagickCore.h 2>&1 | head -1
pkg-config --cflags-only-I MagickCore 2>/dev/null | tr ' ' '\n' | grep '^-I' | sed 's/^-I//' | while read -r d; do
  echo "  $d: $(find "$d" -maxdepth 2 -name 'MagickCore.h' 2>/dev/null | head -2 | tr '\n' ' ')"
done
cc -Wall -Wextra -Werror -I "$INCL" integrations/magick/magickload_mnfx.c \
   $(pkg-config --cflags MagickCore) \
   -L "$LIBDIR" -lmanifold_frame_capi -Wl,-rpath,"$LIBDIR" \
   $(pkg-config --libs MagickCore) -o /tmp/w6e/magickload

# Hostile leg FIRST (the W6-C crash-polarity property, now on the
# fixture corpus: rc must be 1 = controlled, never a signal).
cp $D/rgba8.mnfx /tmp/w6e/corrupted.mnfx
python3 - <<'EOF'
b = bytearray(open("/tmp/w6e/corrupted.mnfx", "rb").read())
b[31] ^= 0xFF
open("/tmp/w6e/corrupted.mnfx", "wb").write(b)
EOF
set +e
/tmp/w6e/magickload /tmp/w6e/corrupted.mnfx $D/gray16.mnfx $D/rgb16.mnfx >/dev/null 2>&1
RC=$?
set -e
echo "hostile rc: $RC (want 1)"
[ "$RC" -eq 1 ] || { echo "FAIL: unexpected rc $RC"; exit 1; }

# The three exact-sample legs + thumbnail + exports.
/tmp/w6e/magickload $D/rgba8.mnfx $D/gray16.mnfx $D/rgb16.mnfx

# PIL-level cross-check: IM's exported RGB8-container pixels == the
# canonical .plane truth (frombytes; no image-format dependency).
python3 - "$D" <<'EOF'
import sys
from PIL import Image
src = Image.frombytes("RGBA", (8, 6), open(sys.argv[1] + "/rgba8.plane", "rb").read())
out = Image.open("/tmp/w6c_rgba8_out.png").convert("RGBA")
assert src.tobytes() == out.tobytes(), "PIL equality vs plane truth failed"
print("pillow: IM export == canonical plane (channels + alpha)", len(src.tobytes()), "B")
EOF
echo "magick gate: PASS"
