#![cfg(feature = "cli")]
//! W9-A1a: six-format CLI decode-to-PNG parity, executed against the
//! real binary (CARGO_BIN_EXE_mnfx), the same spawned-binary shape as
//! tests/cli_audit.rs. Each container is built through the serializer
//! paths — raw planes, the split hi/lo planar16 layout, plus two zstd
//! arms — the spawned binary decodes it via the bounded borrowed path
//! to PNG, and the PNG is read back through the png crate: samples
//! must equal the source plane byte-for-byte AND the PNG metadata
//! (color type, bit depth, dims) must match the container format.

use manifold_frame::{ChunkType, Codec, ContainerHeader, PixelFormat};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The source plane for a format: byte-interleaved 8-bit for the four
/// 8-bit formats, big-endian interleaved 16-bit for the planar pair —
/// i.e. exactly what `decode_pixels` is contracted to produce.
fn source_plane(fmt: PixelFormat, w: u32, h: u32) -> Vec<u8> {
    let n = w as usize * h as usize * fmt.stride_mult();
    if fmt.is_planar16() {
        let mut v = Vec::with_capacity(n);
        for i in 0..n / 2 {
            let s = ((i * 977 + 12_345) % 65_536) as u16;
            v.extend_from_slice(&s.to_be_bytes());
        }
        v
    } else {
        (0..n).map(|i| ((i * 31 + 7) % 256) as u8).collect()
    }
}

fn chunk_payload(codec: Codec, data: &[u8]) -> Vec<u8> {
    match codec {
        Codec::Raw => data.to_vec(),
        Codec::Zstd => {
            zstd::bulk::compress(data, 3).unwrap_or_else(|e| panic!("zstd compress: {e}"))
        }
        other => panic!("parity cases use raw/zstd only, got {other:?}"),
    }
}

fn container(fmt: PixelFormat, w: u32, h: u32, plane: &[u8], codec: Codec) -> Vec<u8> {
    let hdr = ContainerHeader {
        pixel_format: fmt,
        orientation: 1,
        chunk_count: if fmt.is_planar16() { 2 } else { 1 },
        width: w,
        height: h,
    };
    let chunks: Vec<(ChunkType, Codec, Vec<u8>)> = if fmt.is_planar16() {
        let hi: Vec<u8> = plane.iter().step_by(2).copied().collect();
        let lo: Vec<u8> = plane.iter().skip(1).step_by(2).copied().collect();
        vec![
            (ChunkType::Pix16Hi, codec, chunk_payload(codec, &hi)),
            (ChunkType::Pix16Lo, codec, chunk_payload(codec, &lo)),
        ]
    } else {
        vec![(ChunkType::Pixel, codec, chunk_payload(codec, plane))]
    };
    let refs: Vec<(ChunkType, Codec, &[u8])> = chunks
        .iter()
        .map(|(t, c, b)| (*t, *c, b.as_slice()))
        .collect();
    manifold_frame::serialize(&hdr, &refs).unwrap_or_else(|e| panic!("serialize {fmt:?}: {e}"))
}

fn run_decode(bin: &str, src: &PathBuf, out: &PathBuf) {
    let o = Command::new(bin)
        .args([
            "decode".to_string(),
            src.to_str().unwrap().to_string(),
            "-o".to_string(),
            out.to_str().unwrap().to_string(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "decode {} failed: {}",
        src.display(),
        String::from_utf8_lossy(&o.stderr)
    );
}

/// The wire shape each format must land as in the output PNG.
fn expect_wire(fmt: PixelFormat) -> (png::ColorType, png::BitDepth) {
    match fmt {
        PixelFormat::Rgb8 => (png::ColorType::Rgb, png::BitDepth::Eight),
        PixelFormat::Rgba8 => (png::ColorType::Rgba, png::BitDepth::Eight),
        PixelFormat::Gray8 => (png::ColorType::Grayscale, png::BitDepth::Eight),
        PixelFormat::GrayA8 => (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight),
        PixelFormat::Rgb16 => (png::ColorType::Rgb, png::BitDepth::Sixteen),
        PixelFormat::Gray16 => (png::ColorType::Grayscale, png::BitDepth::Sixteen),
    }
}

/// Read the produced PNG back: dims, wire metadata, raw samples.
fn read_png(p: &PathBuf) -> (u32, u32, png::ColorType, png::BitDepth, Vec<u8>) {
    let f = std::fs::File::open(p).unwrap_or_else(|e| panic!("open {}: {e}", p.display()));
    let dec = png::Decoder::new(std::io::BufReader::new(f));
    let mut rd = dec
        .read_info()
        .unwrap_or_else(|e| panic!("png read {}: {e}", p.display()));
    let info = rd.info();
    let dims = (info.width, info.height);
    let wire = (info.color_type, info.bit_depth);
    let mut buf = vec![0u8; rd.output_buffer_size().expect("png output buffer size")];
    rd.next_frame(&mut buf)
        .unwrap_or_else(|e| panic!("png frame {}: {e}", p.display()));
    (dims.0, dims.1, wire.0, wire.1, buf)
}

#[test]
fn cli_decode_six_formats_across_raw_and_zstd() {
    let bin = env!("CARGO_BIN_EXE_mnfx");
    let dir = std::env::temp_dir().join("w9a1_cli_parity");
    std::fs::create_dir_all(&dir).unwrap();

    // Raw arms cover every format; zstd adds one byte-interleaved and
    // one split-plane arm (decompression flows through the CLI too).
    let formats = [
        (PixelFormat::Rgb8, false),
        (PixelFormat::Rgba8, false),
        (PixelFormat::Gray8, false),
        (PixelFormat::GrayA8, false),
        (PixelFormat::Rgb16, true),
        (PixelFormat::Gray16, true),
    ];
    let mut cases = 0usize;
    for (i, (fmt, split)) in formats.iter().enumerate() {
        for codec in [Codec::Raw, Codec::Zstd] {
            if codec == Codec::Zstd && !(matches!(fmt, PixelFormat::Rgba8 | PixelFormat::Rgb16)) {
                continue;
            }
            let (w, h) = (7u32, 5u32);
            let src_plane = source_plane(*fmt, w, h);
            let cont = container(*fmt, w, h, &src_plane, codec);
            let mname = format!("{fmt:?}_{codec:?}").to_lowercase();
            let in_path = dir.join(format!("in_{mname}.mnfx"));
            let out_path = dir.join(format!("out_{mname}.png"));
            std::fs::write(&in_path, &cont).unwrap();

            run_decode(bin, &in_path, &out_path);
            let (pw, ph, ct, bd, samples) = read_png(&out_path);
            let (ect, ebd) = expect_wire(*fmt);
            assert_eq!(
                (pw, ph, ct, bd),
                (w, h, ect, ebd),
                "[{i}: split={split} {codec:?}] PNG wire metadata mismatch"
            );
            assert_eq!(
                samples, src_plane,
                "[{i}: split={split} {codec:?}] decoded PNG samples differ from the source plane"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 8, "six raw arms + two zstd arms expected");
}
