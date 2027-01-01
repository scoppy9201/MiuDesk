//! Xuất các tiếng mèo ra tệp WAV để nghe thử:
//! `cargo run -p miu-audio --example export_wav -- preview`
use std::io::Write;

use miu_audio::{SAMPLE_RATE, Sound, purr_loop, synth};

fn write_wav(path: &str, samples: &[f32]) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data_len).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?; // PCM
    f.write_all(&1u16.to_le_bytes())?; // mono
    f.write_all(&SAMPLE_RATE.to_le_bytes())?;
    f.write_all(&(SAMPLE_RATE * 2).to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data_len.to_le_bytes())?;
    for s in samples {
        f.write_all(&((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes())?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    std::fs::create_dir_all(&dir)?;
    for sound in Sound::ALL {
        write_wav(
            &format!("{dir}/{sound:?}.wav").to_lowercase(),
            &synth(sound),
        )?;
    }
    let purr: Vec<f32> = purr_loop().repeat(3);
    write_wav(&format!("{dir}/purr.wav"), &purr)?;
    println!("Đã xuất tệp WAV vào {dir}/");
    Ok(())
}
