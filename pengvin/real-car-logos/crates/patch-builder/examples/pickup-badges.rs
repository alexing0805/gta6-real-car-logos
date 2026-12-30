//! Rebuild just the custom pickup badges using the existing pack authoring code.
use anyhow::{ensure, Result};
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(
        args.len() == 3,
        "usage: pickup-badges GAME STOCK_PAK OUTPUT_PAK"
    );
    installer::build(
        Path::new(&args[0]),
        Path::new(&args[1]),
        Path::new(&args[2]),
    )
}

#[allow(dead_code, unexpected_cfgs, clippy::all)]
mod installer {
    include!(concat!(env!("OUT_DIR"), "/installer.rs"));
    const STOCK: &str = "606e2003f27deec8ec0f258cd822816c1b90a5c72e620a723f3cafd4339d86c4";
    const RESULT: &str = "b8401152e5d3198710ae848969f37585d6baa054fd6eab27668972c59da58c70";
    const FILES: [&str; 8] = [
        "caracara4x4.zft",
        "caracara4x4_hi.zft",
        "caracara4x4_mid.zft",
        "caracara4x4_pickup.zft",
        "caracara4x4_pickup_mid.zft",
        "caracara4x4_pickup_hi.zft",
        "bison3800_hi.zft",
        "bison3800_mid.zft",
    ];

    // Keep the vehicle buffers in memory. Deno only receives bytes over stdin.
    fn edit(name: &str, virt: usize, bytes: &[u8]) -> Result<Vec<u8>> {
        use std::process::{Command, Stdio};
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../badges/build.js");
        let mut child = Command::new("deno")
            .args(["run", "--no-config", "--no-prompt", "--no-remote"])
            .arg(script)
            .arg(name)
            .arg(virt.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("starting Deno")?;
        let written = child
            .stdin
            .take()
            .context("missing stdin")?
            .write_all(bytes);
        let out = child.wait_with_output()?;
        ensure!(out.status.success(), "badge generator failed for {name}");
        written?;
        ensure!(
            out.stdout.len() == bytes.len()
                && out.stdout != bytes
                && out.stdout.get(..virt) == Some(&bytes[..virt]),
            "unexpected output for {name}"
        );
        Ok(out.stdout)
    }

    pub fn build(game: &Path, source: &Path, output: &Path) -> Result<()> {
        ensure!(!output.exists(), "output already exists");
        ensure!(
            sha_file(source)? == STOCK,
            "expected the original v2.3 logos.pak"
        );
        let pack = open_pack(source)?;
        let exe = Exe::load(&game.join("game_scarlett_master.exe"))?;
        let mut header = pack.head.clone();
        let mut blob = Vec::new();
        let mut pending = std::collections::HashSet::from(FILES);
        for p in header["patches"]
            .as_array_mut()
            .context("missing patches")?
        {
            let archive = game.join(text(p, "archive")?.replace('\\', "/"));
            let pickup = if text(p, "out")? == "marques_pickup.carpatch" {
                Some(descend(
                    &exe,
                    Archive::open(&exe, &archive)?,
                    &nested_of(p),
                )?)
            } else {
                None
            };
            let mut items = Vec::new();
            for e in p["entries"].as_array_mut().context("missing entries")? {
                let payload = packed(&pack, e)?;
                let mut changed = None;
                if let Some(a) = &pickup {
                    let name = text(e, "name")?.to_owned();
                    let old = a.read(&exe, find(&exe, a, &name)?)?;
                    ensure!(sha(&old) == text(e, "old")?, "unexpected game file {name}");
                    let mut delta = Vec::new();
                    ZlibDecoder::new(payload).read_to_end(&mut delta)?;
                    let mut bytes = patch(&old, &delta)?;
                    ensure!(
                        sha(&bytes) == text(e, "new")?,
                        "unexpected v2.3 data for {name}"
                    );
                    let virt = e["virt"].as_u64();
                    if pending.remove(name.as_str()) {
                        let offset = virt.context("missing virtual size")? as usize;
                        ensure!(offset < bytes.len(), "invalid virtual size");
                        bytes = edit(&name, offset, &bytes)?;
                        let delta = diff(&old, &bytes);
                        ensure!(
                            patch(&old, &delta)? == bytes,
                            "failed round trip for {name}"
                        );
                        let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
                        z.write_all(&delta)?;
                        changed = Some(z.finish()?);
                        e["new"] = json!(sha(&bytes));
                        println!("Updated {name}");
                    }
                    items.push(Item { name, bytes, virt });
                }
                let data = changed.as_deref().unwrap_or(payload);
                e["at"] = json!(blob.len());
                e["len"] = json!(data.len());
                blob.extend_from_slice(data);
            }
            if let Some(a) = &pickup {
                let built = carpatch(&exe, &archive, a, items, p["join"] == true)?;
                p["bytes"] = json!(built.len());
                p["sha"] = json!(sha(&built));
            }
        }
        ensure!(pending.is_empty(), "missing vehicles: {pending:?}");
        let h = serde_json::to_vec(&header)?;
        let len = (h.len() as u64).to_le_bytes();
        let mut hash = Sha256::new();
        let parts: [&[u8]; 4] = [MAGIC, &len, &h, &blob];
        for part in parts {
            hash.update(part)
        }
        ensure!(
            format!("{:x}", hash.finalize()) == RESULT,
            "result differs from tested pack"
        );
        let mut file = std::fs::File::create_new(output)?;
        for part in parts {
            file.write_all(part)?;
        }
        file.sync_all()?;
        println!("Verified {RESULT}  {}", output.display());
        Ok(())
    }
}
