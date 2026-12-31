fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_default();
    for code in args.chain(std::iter::once(String::new())) {
        println!("{code} {:?}", disargency::wav(&path, &code));
    }
    Ok(())
}
