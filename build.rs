use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=no-sleep.ico");
    let ico = include_bytes!("no-sleep.ico").as_slice();
    let (header, entries) = ico.split_at_checked(6).ok_or("missing ICO header")?;
    let [0, 0, 1, 0, lo, hi] = *header else {
        return Err("invalid ICO header".into());
    };
    let count = u16::from_le_bytes([lo, hi]);
    if count == 0 {
        return Err("empty ICO directory".into());
    }

    let mut res = Vec::new();
    record(&mut res, 0, 0, &[]);
    let mut group = header.to_vec();
    let mut directory = entries.as_chunks::<16>().0.iter();
    for id in 1..=count {
        let entry = directory.next().ok_or("incomplete ICO directory")?;
        let (metadata, offset) = entry.split_at_checked(12).ok_or("invalid ICO entry")?;
        let len = u32::from_le_bytes(metadata.get(8..).ok_or("missing ICO length")?.try_into()?) as usize;
        let start = u32::from_le_bytes(offset.try_into()?) as usize;
        let end = start.checked_add(len).ok_or("ICO length overflow")?;
        let image = ico.get(start..end).ok_or("ICO image outside file")?;
        record(&mut res, 3, id, image);
        group.extend(metadata);
        group.extend(id.to_le_bytes());
    }
    record(&mut res, 14, 1, &group);

    let path = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?).join("icon.res");
    fs::write(&path, res)?;
    println!("cargo::rustc-link-arg-bin=no-sleep={}", path.display());
    // Avoid a separate file-aligned section for the small x64 unwind table.
    println!("cargo::rustc-link-arg-bin=no-sleep=/MERGE:.pdata=.rdata");
    Ok(())
}
// Write Win32 .res records directly so builds need no resource compiler or crates.
fn record(out: &mut Vec<u8>, kind: u16, id: u16, bytes: &[u8]) {
    for word in [
        bytes.len() as u32,
        32,
        (kind as u32) << 16 | 0xffff,
        (id as u32) << 16 | 0xffff,
        0,
        0,
        0,
        0,
    ] {
        out.extend(word.to_le_bytes());
    }
    out.extend(bytes);
    out.resize(out.len().next_multiple_of(4), 0);
}
