// Phase 6: Extension loading via WebView2 AddBrowserExtension API.
//
// Supports:
//  - Local unpacked folders (dev extensions, sideloaded)
//  - CRX3 download from Chrome Web Store CDN, auto-unpacked to profile dir

use std::path::{Path, PathBuf};
use std::io::Read;

/// Download a CRX3 from the Chrome Web Store CDN and return the path to the
/// unpacked extension directory under `out_base`.  The directory is named after
/// the extension ID.
///
/// CRX3 format: magic (4) + version (4) + header_len (4) + header (N) + zip
pub fn download_and_unpack_crx(ext_id: &str, out_base: &Path) -> anyhow::Result<PathBuf> {
    // Build the CRX download URL (same URL Chrome uses).
    // prodversion must be a recent stable Chrome build; the CDN rejects very old versions.
    let version = "136.0.7103.113";
    let url = format!(
        "https://clients2.google.com/service/update2/crx\
         ?response=redirect&prodversion={}&acceptformat=crx3\
         &x=id%3D{}%26installsource%3Dondemand%26uc",
        version, ext_id
    );

    let client = reqwest::blocking::Client::builder()
        .user_agent(format!(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
             AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/{} Safari/537.36",
            version
        ))
        .redirect(reqwest::redirect::Policy::limited(10))
        .timeout(std::time::Duration::from_secs(30))
        .connect_timeout(std::time::Duration::from_secs(10))
        .build()?;

    let response = client.get(&url).send()?;
    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("CRX download failed: HTTP {}", status);
    }

    let bytes = response.bytes()?;

    if bytes.len() < 12 {
        anyhow::bail!(
            "CRX download returned only {} bytes (expected a CRX3 file)",
            bytes.len()
        );
    }

    // Validate the CRX3 magic before touching disk.
    if &bytes[0..4] != b"Cr24" {
        anyhow::bail!(
            "Downloaded data is not a CRX3 file (bad magic: {:?})",
            &bytes[0..4]
        );
    }

    let out_dir = out_base.join(ext_id);
    // If the extension was already unpacked (e.g., a previous install or a concurrent
    // download that won the race), skip re-extraction to avoid writing half-written files.
    if out_dir.join("manifest.json").exists() {
        return Ok(out_dir);
    }
    unpack_crx3(&bytes, &out_dir)?;
    Ok(out_dir)
}

/// Unpack CRX3 bytes into `out_dir`, creating it if necessary.
fn unpack_crx3(data: &[u8], out_dir: &Path) -> anyhow::Result<()> {
    if data.len() < 12 {
        anyhow::bail!("CRX data too short");
    }

    // Validate magic
    if &data[0..4] != b"Cr24" {
        anyhow::bail!("Not a CRX3 file (bad magic)");
    }

    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    if version != 3 {
        anyhow::bail!("Unsupported CRX version {}", version);
    }

    let header_len = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;
    let zip_offset = 12 + header_len;

    if data.len() <= zip_offset {
        anyhow::bail!("CRX data truncated");
    }

    let zip_bytes = &data[zip_offset..];

    // Extract zip to out_dir
    std::fs::create_dir_all(out_dir)?;
    let cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(cursor)?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let rel_path = match file.enclosed_name() {
            Some(p) => p.to_path_buf(),
            None => continue,
        };
        let dest = out_dir.join(&rel_path);
        if file.is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)?;
            std::fs::write(&dest, &buf)?;
        }
    }

    Ok(())
}
