#[cfg(feature = "desktop")]
fn main() -> anyhow::Result<()> {
    println!(
        "{}",
        disargency::wav(&std::env::args().nth(1).unwrap_or_default(), "")?
    );
    Ok(())
}
#[cfg(not(feature = "desktop"))]
fn main() {}
